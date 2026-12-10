use crate::support::{harness_over, shell_with, type_and_commit, value_at};
use egui_kittest::kittest::Queryable;
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::value::Value;
use vietcell_i18n::Catalogue;
use vietcell_ui::files::{FilePicker, Purpose};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "vietcell-ui-files-{}-{}",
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
struct Picker(VecDeque<(Purpose, Option<PathBuf>)>);
impl FilePicker for Picker {
    fn choose(&mut self, p: Purpose, _: &Catalogue) -> Option<PathBuf> {
        let (expected, path) = self.0.pop_front().expect("unexpected file dialog");
        assert_eq!(p, expected);
        path
    }
}
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
#[test]
fn reaches_file_save_as() {
    let dir = Directory::new();
    let path = dir.0.join("Bảng điểm.xlsx");
    let shell = shell_with("A1", "Tiếng Việt").with_file_picker(Picker(VecDeque::from([(
        Purpose::Save,
        Some(path.clone()),
    )])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Save workbook as")).click();
    h.run();
    assert!(path.is_file());
    assert!(!h.state().session().active_document().unwrap().is_modified());
}
#[test]
fn reaches_file_save() {
    let dir = Directory::new();
    let path = dir.0.join("Sổ tính.xlsx");
    let shell = shell_with("A1", "3").with_file_picker(Picker(VecDeque::from([(
        Purpose::Save,
        Some(path.clone()),
    )])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Save file")).click();
    h.run();
    let first = std::fs::read(&path).unwrap();
    type_and_commit(&mut h, "8,75");
    h.get_by_label(&label("Save file")).click();
    h.run();
    assert_ne!(first, std::fs::read(path).unwrap());
    assert!(!h.state().session().active_document().unwrap().is_modified());
}
#[test]
fn reaches_file_open() {
    let dir = Directory::new();
    let path = dir.0.join("Danh sách.csv");
    std::fs::write(&path, "Nguyễn Vũ Huy;8,75\r\n").unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(path))])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nguyễn Vũ Huy"));
    assert_eq!(value_at(h.state(), "B1"), Value::Number(8.75));
}
#[test]
fn reaches_file_export_csv() {
    let dir = Directory::new();
    let path = dir.0.join("Xuất.tsv");
    let shell = shell_with("A1", "Báo cáo").with_file_picker(Picker(VecDeque::from([(
        Purpose::ExportText,
        Some(path.clone()),
    )])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).click();
    h.run();
    assert!(std::fs::read_to_string(path).unwrap().contains("Báo cáo"));
    assert!(h.state().session().active_document().unwrap().is_modified());
}
#[test]
fn reaches_file_export_ods() {
    let dir = Directory::new();
    let target = dir.0.join("Bảng điểm.ods");
    let xlsx = dir.0.join("Bảng điểm.xlsx");
    let shell = shell_with("A1", "Trần Thị Tú").with_file_picker(Picker(VecDeque::from([
        (Purpose::ExportOds, Some(target.with_extension(""))),
        (Purpose::Open, Some(target.clone())),
        (Purpose::Save, Some(xlsx.clone())),
        (Purpose::Open, Some(xlsx)),
    ])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1650.0, 900.0));
    h.run();
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Export active sheet as ODS")).click();
    h.run();
    let original = std::fs::read(&target).unwrap();
    assert!(h.state().session().active_document().unwrap().is_modified());
    h.get_by_label(&label("Open file")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Trần Thị Tú"));
    type_and_commit(&mut h, "Lớp 12");
    h.get_by_label(&label("Save file")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Lớp 12"));
    assert_eq!(std::fs::read(&target).unwrap(), original);
}
#[test]
fn reaches_data_set_locale() {
    let mut h = harness_over(shell_with("A1", "1250,25"));
    h.set_size(egui::vec2(1650.0, 900.0));
    h.run();
    h.get_by_label(&label("File")).click();
    h.run();
    let undo = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .history()
        .undo_len();
    for (key, tag) in [
        ("English (United States)", "en-US"),
        ("Vietnamese (Vietnam)", "vi-VN"),
    ] {
        h.get_by_label(&label("Spreadsheet settings")).click();
        h.run();
        h.get_by_label(&label(key)).click();
        h.run();
        h.get_by_label(&label("Apply")).click();
        h.run();
        let session = h.state().session();
        assert_eq!(session.locale().unwrap().tag(), tag);
        assert_eq!(
            session.active_document().unwrap().history().undo_len(),
            undo
        );
        assert_eq!(value_at(h.state(), "A1"), Value::Number(1250.25));
    }
}
#[test]
fn cancelling_native_path_selection_keeps_changes_and_creates_no_file() {
    let shell =
        shell_with("A1", "7,5").with_file_picker(Picker(VecDeque::from([(Purpose::Save, None)])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Save file")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Number(7.5));
    assert!(h.state().session().active_document().unwrap().is_modified());
}

#[test]
fn reaches_file_from_template() {
    let mut h = harness_over(shell_with("A1", "cũ"));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("New from template")).click();
    h.run();
    h.get_by_label(&label("Class list")).click();
    h.run();
    h.get_by_label(&label("Create from template")).click();
    h.run();
    assert_eq!(value_at(h.state(), "C1"), Value::text("Họ và tên"));
    assert_eq!(value_at(h.state(), "F1"), Value::text("Số điện thoại"));
}
#[test]
fn csv_preview_can_preserve_columns_as_text_and_cancel_without_opening_a_document() {
    let dir = Directory::new();
    let path = dir.0.join("Import.csv");
    std::fs::write(&path, "123;8,75\r\n").unwrap();
    let shell = shell_with("A1", "cũ").with_file_picker(Picker(VecDeque::from([
        (Purpose::Open, Some(path.clone())),
        (Purpose::Open, Some(path)),
    ])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Cancel")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("cũ"));
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Import every column as text"))
        .click();
    h.run();
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("123"));
    assert_eq!(value_at(h.state(), "B1"), Value::text("8,75"));
}
