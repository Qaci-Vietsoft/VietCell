#![cfg(test)]
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
    io::autosave::{Clock, INTERVAL_SECONDS, Store},
};
use vietcell_model::Workbook;

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "vietcell-recovery-flow-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("workbooks")).unwrap();
        Self(root)
    }
    fn store(&self) -> Store {
        Store::at(self.0.join("recovery")).unwrap()
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let root = fs::canonicalize(&self.0).unwrap();
        let parent = fs::canonicalize(std::env::temp_dir()).unwrap();
        assert_eq!(root.parent(), Some(parent.as_path()));
        assert!(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("vietcell-recovery-flow-")
        );
        fs::remove_dir_all(root).unwrap();
    }
}
fn session(store: Store) -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap())
        .unwrap()
        .with_recovery_store(store);
    done(&mut s, "file.new", ParamValues::new());
    s
}
fn done(s: &mut Session, id: &str, p: ParamValues) {
    let outcome = s.execute(id, p);
    assert!(outcome.outcome.is_complete(), "{id}: {outcome:?}");
}
fn set(s: &mut Session, address: &str, text: &str) {
    done(
        s,
        "cell.set",
        ParamValues::new()
            .with(
                "cell",
                ParamValue::Cell(CellAddr::parse_a1(address).unwrap()),
            )
            .with("text", ParamValue::Text(text.to_owned())),
    );
}
fn value(s: &Session, address: &str) -> Value {
    let doc = s.active_document().unwrap();
    doc.content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheet_named(&doc.selection().sheet)
        .unwrap()
        .cells
        .get(CellAddr::parse_a1(address).unwrap())
        .cached_value()
        .clone()
}
fn params_id(id: &str) -> ParamValues {
    ParamValues::new().with("id", ParamValue::Text(id.to_owned()))
}
fn path_params(path: &Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(path.display().to_string()))
}
fn list(s: &mut Session) -> serde_json::Value {
    let result = s.execute("file.recoveryList", ParamValues::new());
    let cmd::Outcome::DoneWithText { text, .. } = result.outcome else {
        panic!("{result:?}")
    };
    serde_json::from_str(&text).unwrap()
}

#[derive(Debug)]
struct Time(AtomicU64);
impl Clock for Time {
    fn now(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

#[test]
fn records_are_periodic_do_not_add_history_and_normal_save_clears_them() {
    let root = Directory::new();
    let time = Arc::new(Time(AtomicU64::new(1_800_000_000)));
    let mut s = session(Store::with_clock(root.0.join("recovery"), time.clone()).unwrap());
    let source = root.0.join("workbooks/Bảng điểm.xlsx");
    set(&mut s, "A1", "Bản gốc");
    done(&mut s, "file.save", path_params(&source));
    let original = fs::read(&source).unwrap();
    set(&mut s, "A1", "Nguyễn Thị Hồng");
    let commands = s.recorded_commands().len();
    done(&mut s, "file.recoveryRecord", ParamValues::new());
    let first = s
        .active_document()
        .unwrap()
        .recovery_checkpoint()
        .unwrap()
        .info
        .clone();
    assert_eq!(s.recorded_commands().len(), commands);
    assert!(s.active_document().unwrap().is_modified());
    assert_eq!(fs::read(&source).unwrap(), original);
    assert_eq!(fs::read_dir(source.parent().unwrap()).unwrap().count(), 1);
    time.0.store(first.recorded_at + 1, Ordering::Relaxed);
    set(&mut s, "A2", "8,75");
    done(
        &mut s,
        "file.recoveryRecord",
        ParamValues::new().with("force", ParamValue::Logical(false)),
    );
    assert_eq!(
        s.active_document()
            .unwrap()
            .recovery_checkpoint()
            .unwrap()
            .info
            .recorded_at,
        first.recorded_at
    );
    time.0
        .store(first.recorded_at + INTERVAL_SECONDS, Ordering::Relaxed);
    done(
        &mut s,
        "file.recoveryRecord",
        ParamValues::new().with("force", ParamValue::Logical(false)),
    );
    assert_eq!(
        s.active_document()
            .unwrap()
            .recovery_checkpoint()
            .unwrap()
            .info
            .recorded_at,
        time.now()
    );
    time.0.fetch_add(INTERVAL_SECONDS, Ordering::Relaxed);
    done(&mut s, "file.recoveryRecord", ParamValues::new());
    assert_eq!(
        s.active_document()
            .unwrap()
            .recovery_checkpoint()
            .unwrap()
            .info
            .recorded_at,
        first.recorded_at + INTERVAL_SECONDS
    );
    fs::remove_file(root.0.join("recovery").join(format!("{}.vcr", first.id))).unwrap();
    done(&mut s, "file.recoveryRecord", ParamValues::new());
    assert!(
        root.0
            .join("recovery")
            .join(format!("{}.vcr", first.id))
            .exists()
    );
    done(&mut s, "file.save", ParamValues::new());
    assert!(!s.active_document().unwrap().is_modified());
    assert!(s.active_document().unwrap().recovery_checkpoint().is_none());
    drop(s);
    let mut reader = session(root.store());
    assert_eq!(list(&mut reader), serde_json::json!([]));
}

#[test]
fn crash_writer_child() {
    let Some(root) = std::env::var_os("VIETCELL_TEST_RECOVERY_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let mut s = session(Store::at(root.join("recovery")).unwrap());
    set(&mut s, "A1", "Bản gốc");
    done(
        &mut s,
        "file.save",
        path_params(&root.join("workbooks/Bảng điểm.xlsx")),
    );
    set(&mut s, "A1", "Đã khôi phục tiếng Việt");
    set(&mut s, "B1", "=RAND()");
    done(&mut s, "file.recoveryRecord", ParamValues::new());
    // A real process exits without dropping its session, releasing only the OS-held lease.
    std::process::exit(0);
}

#[test]
fn abnormal_exit_offers_records_and_restoring_creates_an_unsaved_copy() {
    let root = Directory::new();
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--exact")
        .arg("crash_writer_child")
        .arg("--nocapture")
        .env("VIETCELL_TEST_RECOVERY_ROOT", &root.0)
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
    let original_path = root.0.join("workbooks/Bảng điểm.xlsx");
    let original = fs::read(&original_path).unwrap();
    let mut reader = session(root.store());
    let records = list(&mut reader);
    let record = records.as_array().unwrap().first().unwrap();
    let id = record.get("id").unwrap().as_str().unwrap();
    assert!(record.get("recorded_at").unwrap().as_u64().unwrap() > 0);
    assert_eq!(record.get("title").unwrap(), "Bảng điểm.xlsx");
    done(&mut reader, "file.recoveryDefer", params_id(id));
    drop(reader);
    let mut reader = session(root.store());
    assert_eq!(list(&mut reader).as_array().unwrap().len(), 1);
    done(&mut reader, "file.recoveryRestore", params_id(id));
    assert_eq!(value(&reader, "A1"), Value::text("Đã khôi phục tiếng Việt"));
    assert!(matches!(value(&reader, "B1"), Value::Number(_)));
    assert!(reader.active_document().unwrap().is_modified());
    assert!(reader.active_document().unwrap().file().is_none());
    assert!(!reader.active_document().unwrap().history().can_undo());
    assert_eq!(fs::read(&original_path).unwrap(), original);
    let copy = root.0.join("workbooks/Khôi phục.xlsx");
    done(&mut reader, "file.save", path_params(&copy));
    assert!(!reader.active_document().unwrap().is_modified());
    assert_eq!(fs::read(original_path).unwrap(), original);
    assert_eq!(fs::read_dir(root.0.join("workbooks")).unwrap().count(), 2);
    assert_eq!(list(&mut reader), serde_json::json!([]));
}

#[test]
fn failed_restore_and_live_other_instances_leave_the_current_document_untouched() {
    let root = Directory::new();
    let mut writer = session(root.store());
    set(&mut writer, "A1", "Có thể khôi phục");
    done(&mut writer, "file.recoveryRecord", ParamValues::new());
    let id = writer
        .active_document()
        .unwrap()
        .recovery_checkpoint()
        .unwrap()
        .info
        .id
        .clone();
    let mut reader = session(root.store());
    set(&mut reader, "A1", "Giữ nguyên tài liệu đang mở");
    let active = reader.active_id();
    assert_eq!(list(&mut reader), serde_json::json!([]));
    assert!(
        !reader
            .execute("file.recoveryRestore", params_id(&id))
            .outcome
            .is_complete()
    );
    drop(writer);
    done(&mut reader, "file.recoveryRecord", ParamValues::new());
    let own = &reader
        .active_document()
        .unwrap()
        .recovery_checkpoint()
        .unwrap()
        .info
        .id;
    let (owner, _) = own.rsplit_once('-').unwrap();
    // A real destination failure after decoding must roll back the newly opened document.
    fs::create_dir(root.0.join("recovery").join(format!("{owner}-2.vcr"))).unwrap();
    assert!(
        !reader
            .execute("file.recoveryRestore", params_id(&id))
            .outcome
            .is_complete()
    );
    assert_eq!(reader.active_id(), active);
    assert_eq!(reader.documents().count(), 1);
    assert_eq!(
        value(&reader, "A1"),
        Value::text("Giữ nguyên tài liệu đang mở")
    );
    assert_eq!(list(&mut reader).as_array().unwrap().len(), 1);
    fs::write(
        root.0.join("recovery").join(format!("{id}.vcr")),
        b"truncated",
    )
    .unwrap();
    assert!(
        !reader
            .execute("file.recoveryRestore", params_id(&id))
            .outcome
            .is_complete()
    );
    assert_eq!(reader.active_id(), active);
    assert_eq!(
        value(&reader, "A1"),
        Value::text("Giữ nguyên tài liệu đang mở")
    );
}

#[test]
fn full_recovery_storage_still_allows_restoration_without_a_spare_record() {
    let root = Directory::new();
    let mut writer = session(root.store());
    for index in 0..vietcell_engine::io::autosave::MAX_RECORDS {
        if index > 0 {
            done(&mut writer, "file.new", ParamValues::new());
        }
        set(&mut writer, "A1", &format!("record {index}"));
        done(&mut writer, "file.recoveryRecord", ParamValues::new());
    }
    done(&mut writer, "file.new", ParamValues::new());
    set(&mut writer, "A1", "over quota");
    assert!(
        !writer
            .execute("file.recoveryRecord", ParamValues::new())
            .outcome
            .is_complete()
    );
    drop(writer);
    let mut reader = session(root.store());
    let records = list(&mut reader);
    assert_eq!(
        records.as_array().unwrap().len(),
        vietcell_engine::io::autosave::MAX_RECORDS
    );
    let id = records[0]["id"].as_str().unwrap();
    let before = fs::read(root.0.join("recovery").join(format!("{id}.vcr"))).unwrap();
    done(&mut reader, "file.recoveryRestore", params_id(id));
    let checkpoint = &reader
        .active_document()
        .unwrap()
        .recovery_checkpoint()
        .unwrap()
        .info;
    assert_eq!(
        fs::read(
            root.0
                .join("recovery")
                .join(format!("{}.vcr", checkpoint.id))
        )
        .unwrap(),
        before
    );
    assert!(!root.0.join("recovery").join(format!("{id}.vcr")).exists());
    assert_eq!(
        list(&mut reader).as_array().unwrap().len(),
        vietcell_engine::io::autosave::MAX_RECORDS - 1
    );
}

#[test]
fn unchanged_unsaved_content_is_refreshed_before_retention_expires() {
    let root = Directory::new();
    let time = Arc::new(Time(AtomicU64::new(1_800_000_000)));
    let mut writer = session(Store::with_clock(root.0.join("recovery"), time.clone()).unwrap());
    set(&mut writer, "A1", "long-running unsaved workbook");
    done(&mut writer, "file.recoveryRecord", ParamValues::new());
    let expiry = writer
        .active_document()
        .unwrap()
        .recovery_checkpoint()
        .unwrap()
        .info
        .expires_at;
    time.0.store(expiry - 30, Ordering::Relaxed);
    done(
        &mut writer,
        "file.recoveryRecord",
        ParamValues::new().with("force", ParamValue::Logical(false)),
    );
    assert_eq!(
        writer
            .active_document()
            .unwrap()
            .recovery_checkpoint()
            .unwrap()
            .info
            .recorded_at,
        time.now()
    );
    drop(writer);
    time.0.store(expiry + 1, Ordering::Relaxed);
    let mut reader = session(Store::with_clock(root.0.join("recovery"), time).unwrap());
    let records = list(&mut reader);
    assert_eq!(records.as_array().unwrap().len(), 1);
    done(
        &mut reader,
        "file.recoveryRestore",
        params_id(records[0]["id"].as_str().unwrap()),
    );
    assert_eq!(
        value(&reader, "A1"),
        Value::text("long-running unsaved workbook")
    );
}
