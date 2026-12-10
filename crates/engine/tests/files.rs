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
#[test]
fn renamed_ods_with_a_long_tab_name_opens_and_saves_as_a_real_xlsx() {
    let dir = Directory::new();
    let imported = dir.0.join("incoming.data");
    let target = dir.0.join("converted.xlsx");
    let mut session = session();
    set(&mut session, "001 học sinh");
    let book = session
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let mut file = cmd::file::export_book(book, Default::default());
    let sheet = file.sheets.first_mut().unwrap();
    sheet.name = "Bảng điểm khối mười hai học kỳ một năm 2026".into();
    let bytes = vietcell_io::ods::write_values(sheet).unwrap();
    std::fs::write(&imported, &bytes).unwrap();
    let opened = session.execute("file.open", path(&imported)).outcome;
    assert!(opened.is_complete());
    assert!(
        opened
            .warnings()
            .iter()
            .any(|w| w.message == "Sheet name changed to fit XLSX naming rules")
    );
    assert!(
        opened
            .warnings()
            .iter()
            .any(|w| w.message == "The file content differs from its extension")
    );
    assert_eq!(value(&session), Value::text("001 học sinh"));
    assert!(
        session
            .execute("file.saveAs", path(&target))
            .outcome
            .is_complete()
    );
    assert_eq!(std::fs::read(imported).unwrap(), bytes);
    assert_eq!(
        vietcell_io::spreadsheet::read(&std::fs::read(target).unwrap())
            .unwrap()
            .workbook
            .sheets[0]
            .name,
        "Trang 1"
    );
}

#[test]
fn preview_and_commit_share_column_types_and_identifier_preservation() {
    let dir = Directory::new();
    let path = dir.0.join("Mã.csv");
    std::fs::write(&path, "123;8,75;0123456789;1234567890123456789").unwrap();
    let values = ParamValues::new()
        .with("path", ParamValue::Text(path.display().to_string()))
        .with("textColumns", ParamValue::Text("1".to_owned()));
    let preview = cmd::file::preview_text(&values).unwrap();
    assert_eq!(preview.encoding, "UTF-8");
    assert_eq!(preview.separator, b';');
    assert_eq!(preview.columns, 4);
    assert_eq!(preview.rows.first().unwrap().first().unwrap(), "123");
    let mut s = session();
    assert!(s.execute("file.open", values).outcome.is_complete());
    let b = s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let cells = &b.sheets().first().unwrap().cells;
    for (a, text) in [
        ("A1", "123"),
        ("C1", "0123456789"),
        ("D1", "1234567890123456789"),
    ] {
        assert_eq!(
            cells.get(a.parse().unwrap()).cached_value(),
            &Value::text(text)
        );
    }
    assert_eq!(
        cells.get("B1".parse().unwrap()).cached_value(),
        &Value::Number(8.75)
    );
}
#[test]
fn classroom_templates_have_real_styles_and_survive_exchange() {
    for kind in ["gradebook", "classList"] {
        let mut s = session();
        assert!(
            s.execute(
                "file.fromTemplate",
                ParamValues::new().with("template", ParamValue::Choice(kind.to_owned()))
            )
            .outcome
            .is_complete()
        );
        let doc = s.active_document().unwrap();
        let b = doc.content().as_any().downcast_ref::<Workbook>().unwrap();
        assert!(
            b.styles
                .get(
                    b.sheets()
                        .first()
                        .unwrap()
                        .cells
                        .get("A1".parse().unwrap())
                        .style
                )
                .font
                .bold
        );
        let file = cmd::file::export_book(b, doc.date_system());
        let data = vietcell_io::spreadsheet::write(&file).unwrap();
        let read = vietcell_io::spreadsheet::read(&data).unwrap();
        assert_eq!(
            read.workbook.sheets.first().unwrap().name,
            b.sheets().first().unwrap().name()
        );
    }
}
