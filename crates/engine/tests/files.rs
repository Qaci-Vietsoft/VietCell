#![cfg(test)]
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "vietcell-files-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    s
}
fn path(path: &std::path::Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(path.display().to_string()))
}
fn set(s: &mut Session, text: &str) {
    assert!(
        s.execute(
            "cell.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell("A1".parse().unwrap()))
                .with("text", ParamValue::Text(text.to_owned()))
        )
        .outcome
        .is_complete()
    );
}
fn value(s: &Session) -> Value {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheets()
        .first()
        .unwrap()
        .cells
        .get("A1".parse().unwrap())
        .cached_value()
        .clone()
}
#[test]
fn open_edit_save_undo_and_conversion_keep_original_bytes_until_explicitly_converted() {
    let dir = Directory::new();
    let target = dir.0.join("Báo cáo học kỳ.xlsx");
    let mut s = session();
    set(&mut s, "Nguyễn Vũ Huy");
    assert!(
        s.execute("file.saveAs", path(&target))
            .outcome
            .is_complete()
    );
    assert!(!s.active_document().unwrap().is_modified());
    let bytes = std::fs::read(&target).unwrap();
    assert!(
        s.execute("file.save", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(bytes, std::fs::read(&target).unwrap());
    assert!(s.execute("file.open", path(&target)).outcome.is_complete());
    assert_eq!(value(&s), Value::text("Nguyễn Vũ Huy"));
    set(&mut s, "8,75");
    assert!(
        !s.execute("file.save", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(bytes, std::fs::read(&target).unwrap());
    assert!(s.active_document().unwrap().is_modified());
    assert!(
        s.execute(
            "file.save",
            ParamValues::new().with("allowConversion", ParamValue::Logical(true))
        )
        .outcome
        .is_complete()
    );
    assert!(!s.active_document().unwrap().is_modified());
    assert!(
        s.execute("history.undo", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s), Value::text("Nguyễn Vũ Huy"));
    assert!(s.active_document().unwrap().is_modified());
    assert!(s.execute("file.open", path(&target)).outcome.is_complete());
    assert_eq!(value(&s), Value::Number(8.75));
}
#[test]
fn failed_save_and_corrupt_open_leave_document_and_existing_file_intact() {
    let dir = Directory::new();
    let target = dir.0.join("existing.xlsx");
    std::fs::write(&target, b"PK\x03\x04broken").unwrap();
    let mut s = session();
    set(&mut s, "42");
    let missing = dir.0.join("missing").join("file.xlsx");
    assert!(
        !s.execute("file.saveAs", path(&missing))
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s), Value::Number(42.0));
    assert!(s.active_document().unwrap().is_modified());
    let count = s.documents().count();
    assert!(!s.execute("file.open", path(&target)).outcome.is_complete());
    assert_eq!(count, s.documents().count());
    assert_eq!(std::fs::read(&target).unwrap(), b"PK\x03\x04broken");
    assert!(dir.0.read_dir().unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp")
    }));
}
#[test]
fn csv_import_does_not_overwrite_source_when_saved_as_xlsx() {
    let dir = Directory::new();
    let csv = dir.0.join("Danh sách.csv");
    let xlsx = dir.0.join("Danh sách.xlsx");
    let text = "Nguyễn Vũ Huy;8,75\r\n";
    std::fs::write(&csv, text).unwrap();
    let mut s = session();
    assert!(s.execute("file.open", path(&csv)).outcome.is_complete());
    assert_eq!(value(&s), Value::text("Nguyễn Vũ Huy"));
    assert!(
        !s.execute("file.save", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert!(s.execute("file.saveAs", path(&xlsx)).outcome.is_complete());
    assert_eq!(std::fs::read_to_string(&csv).unwrap(), text);
    let export = dir.0.join("Xuất.tsv");
    assert!(
        s.execute("file.exportCsv", path(&export))
            .outcome
            .is_complete()
    );
    assert!(
        std::fs::read_to_string(export)
            .unwrap()
            .contains("Nguyễn Vũ Huy\t8,75")
    );
}
