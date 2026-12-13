use crate::support::{harness_over, value_at};
use egui_kittest::kittest::Queryable;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
    io::autosave::Store,
};
use vietcell_i18n::Catalogue;
use vietcell_ui::Shell;
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-ui-recovery-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn session(&self) -> Session {
        let mut session = Session::new(cmd::workbook::registry().unwrap())
            .unwrap()
            .with_recovery_store(Store::at(self.0.join("recovery")).unwrap());
        done(&mut session, "file.new", ParamValues::new());
        session
    }
    fn seed(&self) -> Vec<u8> {
        let mut session = self.session();
        edit(&mut session, "Bản gốc");
        done(
            &mut session,
            "file.save",
            ParamValues::new().with(
                "path",
                ParamValue::Text(self.0.join("Bảng điểm.xlsx").display().to_string()),
            ),
        );
        let original = fs::read(self.0.join("Bảng điểm.xlsx")).unwrap();
        edit(&mut session, "Nguyễn Thị Hồng — đã khôi phục");
        done(&mut session, "file.recoveryRecord", ParamValues::new());
        original
    }
    fn shell(&self) -> Shell {
        Shell::from_session(self.session(), Catalogue::vietnamese().unwrap())
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let root = fs::canonicalize(&self.0).unwrap();
        assert_eq!(
            root.parent(),
            Some(fs::canonicalize(std::env::temp_dir()).unwrap().as_path())
        );
        assert!(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("vietcell-ui-recovery-")
        );
        fs::remove_dir_all(root).unwrap();
    }
}
fn done(s: &mut Session, id: &str, p: ParamValues) {
    let o = s.execute(id, p);
    assert!(o.outcome.is_complete(), "{o:?}");
}
fn edit(s: &mut Session, text: &str) {
    done(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(CellAddr::new(1, 1).unwrap()))
            .with("text", ParamValue::Text(text.to_owned())),
    );
}
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}

#[test]
fn reaches_file_recovery_record() {
    let root = Directory::new();
    let mut session = root.session();
    edit(&mut session, "Thay đổi chưa lưu");
    let mut h = harness_over(Shell::from_session(
        session,
        Catalogue::vietnamese().unwrap(),
    ));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Record recovery copy"))
        .scroll_to_me();
    h.run();
    h.get_by_label(&label("Record recovery copy")).click();
    h.run();
    assert!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .recovery_checkpoint()
            .is_some()
    );
    assert!(h.state().session().active_document().unwrap().is_modified());
    assert_eq!(value_at(h.state(), "A1"), Value::text("Thay đổi chưa lưu"));
}

#[test]
fn reaches_file_recovery_restore() {
    let root = Directory::new();
    let original = root.seed();
    let mut h = harness_over(root.shell());
    let name = label("Restore {name}").replace("{name}", "Bảng điểm.xlsx");
    h.get_by_role_and_label(egui::Role::Button, &name).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::text("Nguyễn Thị Hồng — đã khôi phục")
    );
    assert!(h.state().session().active_document().unwrap().is_modified());
    assert!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .file()
            .is_none()
    );
    assert_eq!(fs::read(root.0.join("Bảng điểm.xlsx")).unwrap(), original);
    let report = h
        .state()
        .last_outcome()
        .unwrap()
        .format(&Catalogue::vietnamese().unwrap());
    assert!(report.is_success);
    assert!(
        report
            .warnings
            .iter()
            .any(|message| message.contains("khôi phục"))
    );
}

#[test]
fn reaches_file_recovery_defer() {
    let root = Directory::new();
    root.seed();
    let mut h = harness_over(root.shell());
    h.get_by_label(&label("Keep all for later")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
    assert_eq!(
        h.state()
            .session()
            .recovery_store()
            .unwrap()
            .list()
            .unwrap()
            .records
            .len(),
        1
    );
    assert!(
        h.state()
            .last_outcome()
            .unwrap()
            .format(&Catalogue::vietnamese().unwrap())
            .text
            .contains("bảy ngày")
    );
}

#[test]
fn reaches_file_recovery_list() {
    let root = Directory::new();
    root.seed();
    let mut h = harness_over(root.shell());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label(&label("Keep all for later")).is_none());
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Recover unsaved work"))
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Recover unsaved work"))
        .click();
    h.run();
    assert!(h.query_by_label(&label("Keep all for later")).is_some());
    let record = h
        .state()
        .session()
        .recovery_store()
        .unwrap()
        .list()
        .unwrap()
        .records
        .into_iter()
        .next()
        .unwrap();
    assert!(h.query_by_label(&record.time_label(true)).is_some());
}
