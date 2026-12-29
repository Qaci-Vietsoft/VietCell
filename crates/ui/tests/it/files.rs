use crate::support::{harness_over, shell_with, type_and_commit, value_at};
use egui_kittest::kittest::{NodeT, Queryable};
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
struct RestorePermissions(PathBuf, std::fs::Permissions);
impl RestorePermissions {
    fn make_read_only(path: &std::path::Path) -> Self {
        let previous = std::fs::metadata(path).unwrap().permissions();
        let mut permissions = previous.clone();
        permissions.set_readonly(true);
        std::fs::set_permissions(path, permissions).unwrap();
        Self(path.to_path_buf(), previous)
    }
}
impl Drop for RestorePermissions {
    fn drop(&mut self) {
        std::fs::set_permissions(&self.0, self.1.clone()).unwrap();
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
fn choose_column_type(
    h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>,
    column: usize,
    choice: &str,
) {
    let name = label("Column {number} type").replace("{number}", &column.to_string());
    h.get_by_role_and_label(egui::Role::ComboBox, &name)
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::ComboBox, &name).click();
    h.run();
    h.get_by_label(&label(choice)).scroll_to_me();
    h.run();
    h.get_by_label(&label(choice)).click();
    h.run();
    assert_eq!(
        h.get_by_role_and_label(egui::Role::ComboBox, &name)
            .accesskit_node()
            .value(),
        Some(label(choice))
    );
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::text("cũ"),
        "choosing a type must not activate Import"
    );
}
#[test]
fn reaches_file_formats() {
    let mut h = harness_over(shell_with("A1", "Nội dung không đổi"));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Supported file formats")).click();
    h.run();
    let result = h
        .state()
        .last_outcome()
        .unwrap()
        .format(&Catalogue::vietnamese().unwrap());
    assert!(result.is_success);
    assert!(result.text.contains("xlsx, xls, xlsb, ods, csv, tsv"));
    assert!(result.text.contains("chỉ hỗ trợ nhập"));
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nội dung không đổi"));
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
fn case_only_save_confirmation_can_cancel_then_replace_on_a_folded_filesystem() {
    let dir = Directory::new();
    let original = dir.0.join("Report.xlsx");
    let requested = dir.0.join("report.xlsx");
    std::fs::write(&original, b"previous bytes").unwrap();
    let insensitive = requested.exists();
    let shell = shell_with("A1", "Báo cáo").with_file_picker(Picker(VecDeque::from([
        (Purpose::Save, Some(requested.clone())),
        (Purpose::Save, Some(requested.clone())),
    ])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Save workbook as")).click();
    h.run();
    if insensitive {
        h.get_by_label(&label("Replace existing file"));
        assert_eq!(std::fs::read(&original).unwrap(), b"previous bytes");
        h.get_by_label(&label("Cancel")).click();
        h.run();
        assert!(h.state().session().active_document().unwrap().is_modified());
        h.get_by_label(&label("Save workbook as")).click();
        h.run();
        h.get_by_label(&label("Replace existing file")).click();
        h.run();
        assert_ne!(std::fs::read(&original).unwrap(), b"previous bytes");
    } else {
        assert_eq!(std::fs::read(&original).unwrap(), b"previous bytes");
        assert!(requested.is_file());
    }
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
    assert!(!h.state().session().active_document().unwrap().is_modified());
    assert_eq!(value_at(h.state(), "A1"), Value::text("Báo cáo"));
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
fn csv_preview_reads_defaults_in_the_active_data_locale() {
    use vietcell_engine::{
        Session,
        cmd::{self, ParamValue, ParamValues},
    };
    let dir = Directory::new();
    let target = dir.0.join("English.csv");
    std::fs::write(&target, "8.75;03/04/2026;123").unwrap();
    let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    session.execute("file.new", ParamValues::new());
    session.execute(
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("en-US".into())),
    );
    let shell = vietcell_ui::Shell::from_session(session, Catalogue::vietnamese().unwrap())
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(target))])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label("8.75");
    h.get_by_label("03/04/2026");
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
    let Value::Number(n) = value_at(h.state(), "B1") else {
        panic!("date must be numeric");
    };
    assert_eq!(
        vietcell_core::serial::split(n, vietcell_core::serial::DateSystem::Y1900)
            .unwrap()
            .0
            .written(),
        "2026-03-04"
    );
}

#[test]
fn csv_column_type_pickers_keep_identifiers_override_dates_and_skip_values() {
    use vietcell_engine::{
        Session,
        cmd::{self, ParamValue, ParamValues},
    };
    let dir = Directory::new();
    let target = dir.0.join("Typed.csv");
    std::fs::write(
        &target,
        "0912345678;1234567890123456789;03/04/2026;bad;drop",
    )
    .unwrap();
    let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    session.execute("file.new", ParamValues::new());
    session.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("cũ".into())),
    );
    session.execute(
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("en-US".into())),
    );
    let shell = vietcell_ui::Shell::from_session(session, Catalogue::vietnamese().unwrap())
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(target))])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1400.0, 900.0));
    h.run();
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    for (column, choice) in [
        (1, "Text"),
        (2, "Text"),
        (3, "Date (day/month/year)"),
        (4, "Number"),
        (5, "Skip column"),
    ] {
        choose_column_type(&mut h, column, choice);
    }
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("0912345678"));
    assert_eq!(
        value_at(h.state(), "B1"),
        Value::text("1234567890123456789")
    );
    assert_eq!(value_at(h.state(), "D1"), Value::text("bad"));
    assert_eq!(value_at(h.state(), "E1"), Value::Blank);
    let Value::Number(n) = value_at(h.state(), "C1") else {
        panic!("expected a date");
    };
    assert_eq!(
        vietcell_core::serial::split(n, vietcell_core::serial::DateSystem::Y1900)
            .unwrap()
            .0
            .written(),
        "2026-04-03"
    );
    assert!(
        h.state()
            .last_outcome()
            .unwrap()
            .format(&Catalogue::vietnamese().unwrap())
            .warnings
            .iter()
            .any(|w| w.contains("Trang 1!D1"))
    );
}

#[test]
fn csv_preview_can_type_columns_beyond_the_first_window() {
    let dir = Directory::new();
    let target = dir.0.join("Wide.csv");
    let source = std::iter::repeat_n("1", 16)
        .chain(std::iter::once("42"))
        .collect::<Vec<_>>()
        .join(";");
    std::fs::write(&target, source).unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(target))])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1400.0, 900.0));
    h.run();
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("First preview column"))
        .focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_role_and_label(egui::Role::TextInput, &label("First preview column"))
        .type_text("17");
    h.run();
    h.get_by_label(&label("Show columns")).click();
    h.run();
    choose_column_type(&mut h, 17, "Skip column");
    choose_column_type(&mut h, 17, "Text");
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Number(1.0));
    assert_eq!(value_at(h.state(), "Q1"), Value::text("42"));
}

#[test]
fn csv_formula_checkbox_is_opt_in_and_imports_without_calculation() {
    use vietcell_model::{Workbook, cells::CellContent};
    let dir = Directory::new();
    let target = dir.0.join("Formula.tsv");
    let second = dir.0.join("Formula-opt-in.tsv");
    std::fs::write(&target, "=SUM(1;2)").unwrap();
    std::fs::write(&second, "=SUM(1;2)").unwrap();
    let shell = shell_with("A1", "cũ").with_file_picker(Picker(VecDeque::from([
        (Purpose::Open, Some(target.clone())),
        (Purpose::Open, Some(second)),
    ])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1400.0, 900.0));
    h.run();
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("=SUM(1;2)"));
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label(
        "Interpret formulas in automatic columns (without calculating)",
    ))
    .click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("=SUM(1;2)"));
    h.get_by_label(&label(
        "Formula interpretation was enabled; imported content was not evaluated",
    ));
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
    let book = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    assert!(matches!(
        book.sheets()
            .first()
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .content,
        CellContent::Formula { .. }
    ));
    assert!(
        h.state()
            .last_outcome()
            .unwrap()
            .format(&Catalogue::vietnamese().unwrap())
            .warnings
            .iter()
            .any(|w| w.contains("chưa được tính toán"))
    );
}
#[test]
fn reopening_csv_in_the_interface_keeps_edits_and_skips_a_second_import() {
    let dir = Directory::new();
    let target = dir.0.join("Đang mở.csv");
    std::fs::write(&target, "12").unwrap();
    let shell = shell_with("A1", "cũ").with_file_picker(Picker(VecDeque::from([
        (Purpose::Open, Some(target.clone())),
        (Purpose::Open, Some(target)),
    ])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Import")).click();
    h.run();
    type_and_commit(&mut h, "99");
    let id = h.state().session().active_id();
    let count = h.state().session().documents().count();
    h.get_by_label(&label("Open file")).click();
    h.run();
    assert!(h.query_by_label(&label("Import text preview")).is_none());
    assert_eq!(h.state().session().active_id(), id);
    assert_eq!(h.state().session().documents().count(), count);
    assert_eq!(value_at(h.state(), "A1"), Value::Number(99.0));
}
#[test]
fn read_only_open_can_cancel_then_import_and_save_to_a_different_file() {
    let dir = Directory::new();
    let target = dir.0.join("Chỉ đọc.csv");
    let copy = dir.0.join("Bản sao.xlsx");
    let original = "Nguyễn Thị Ánh;8,75";
    std::fs::write(&target, original).unwrap();
    let _restore = RestorePermissions::make_read_only(&target);
    let shell = shell_with("A1", "cũ").with_file_picker(Picker(VecDeque::from([
        (Purpose::Open, Some(target.clone())),
        (Purpose::Open, Some(target.clone())),
        (Purpose::Save, Some(copy.clone())),
    ])));
    let mut h = harness_over(shell);
    let id = h.state().session().active_id();
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Open a read-only copy"));
    h.get_by_label(&label("Cancel")).click();
    h.run();
    assert_eq!(h.state().session().active_id(), id);
    assert_eq!(value_at(h.state(), "A1"), Value::text("cũ"));
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Open a read-only copy")).click();
    h.run();
    h.get_by_label(&label("Import")).click();
    h.run();
    assert!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .file()
            .unwrap()
            .read_only
    );
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nguyễn Thị Ánh"));
    type_and_commit(&mut h, "Sửa bản sao");
    h.get_by_label(&label("Save file")).click();
    h.run();
    assert!(copy.is_file());
    assert!(
        !h.state()
            .session()
            .active_document()
            .unwrap()
            .file()
            .unwrap()
            .read_only
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), original);
}

#[test]
fn csv_separator_preview_reports_warnings_and_rechecks_an_override_before_commit() {
    let dir = Directory::new();
    let path = dir.0.join("Dấu phân cách.csv");
    std::fs::write(
        &path,
        "\"Nguyễn Du\",\"một;hai;ba\"\r\n\"Trần An\",\"bốn;năm;sáu\"\n",
    )
    .unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(path))])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    let warning = format!(
        "{}: Trang 1!B2",
        label("Mixed line endings were accepted in this text file")
    );
    h.get_by_label(&warning);
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Column separator"))
        .click();
    h.run();
    h.get_by_label(&label("Tab")).click();
    h.run();
    assert!(
        h.get_by_label(&label("Import"))
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(value_at(h.state(), "A1"), Value::text("cũ"));
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Column separator"))
        .click();
    h.run();
    h.get_by_label(&label("Automatic")).click();
    h.run();
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nguyễn Du"));
    assert_eq!(value_at(h.state(), "B2"), Value::text("bốn;năm;sáu"));
    let result = h
        .state()
        .last_outcome()
        .unwrap()
        .format(&Catalogue::vietnamese().unwrap());
    assert!(result.warnings.iter().any(|w| w == &warning));
}
#[test]
fn data_ribbon_import_uses_the_same_legacy_preview_and_command() {
    let dir = Directory::new();
    let path = dir.0.join("Danh sách VNI.csv");
    std::fs::write(&path, b"Nguye\xe3n Va\xean Minh;00123;8,75\r\n").unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(path))])));
    let mut h = harness_over(shell);
    h.get_by_role_and_label(egui::Role::Tab, &label("Data"))
        .click();
    h.run();
    h.get_by_label(&label("Import CSV")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("cũ"));
    h.get_by_role_and_label(egui::Role::Button, &label("Import"))
        .click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nguyễn Văn Minh"));
    assert_eq!(value_at(h.state(), "B1"), Value::text("00123"));
    assert_eq!(value_at(h.state(), "C1"), Value::Number(8.75));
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
    h.get_by_label(&label("Export CSV or TSV")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).click();
    h.run();
    assert!(!path.exists());
    h.get_by_label(&label("Export text file")).click();
    h.run();
    assert!(std::fs::read_to_string(path).unwrap().contains("Báo cáo"));
    assert!(h.state().session().active_document().unwrap().is_modified());
}
fn choose_export_encoding(
    h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>,
    encoding: &str,
) {
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Text encoding"))
        .click();
    h.run();
    h.get_by_label(encoding).click();
    h.run();
}
#[test]
fn csv_export_options_write_chosen_unicode_encoding_bom_and_separator() {
    let dir = Directory::new();
    let path = dir.0.join("Unicode.csv");
    let shell = shell_with("A1", "Nguyễn Thị Ánh").with_file_picker(Picker(VecDeque::from([(
        Purpose::ExportText,
        Some(path.clone()),
    )])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).click();
    h.run();
    choose_export_encoding(&mut h, "UTF-16BE");
    h.get_by_label(&label("Include a byte-order mark")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Column separator"))
        .click();
    h.run();
    h.get_by_label(&label("Comma")).click();
    h.run();
    assert!(!path.exists());
    h.get_by_label(&label("Export text file")).click();
    h.run();
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.starts_with(&[0xfe, 0xff]));
    let preview =
        vietcell_engine::cmd::file::preview_text(&vietcell_engine::cmd::ParamValues::new().with(
            "path",
            vietcell_engine::cmd::ParamValue::Text(path.display().to_string()),
        ))
        .unwrap();
    assert_eq!(
        preview.rows.first().unwrap().first().unwrap(),
        "Nguyễn Thị Ánh"
    );
    let report = h
        .state()
        .last_outcome()
        .unwrap()
        .format(&Catalogue::vietnamese().unwrap());
    assert!(report.is_success);
    assert!(report.text.contains("utf16be"));
    assert!(report.text.contains("U+FEFF"));
    assert!(report.text.contains(","));
    assert!(h.state().session().active_document().unwrap().is_modified());
}
#[test]
fn csv_export_legacy_failure_preserves_file_and_can_retry_with_utf8() {
    let dir = Directory::new();
    let path = dir.0.join("Retry.csv");
    std::fs::write(&path, b"old export").unwrap();
    let shell = shell_with("A1", "Tiếng Việt Ł").with_file_picker(Picker(VecDeque::from([(
        Purpose::ExportText,
        Some(path.clone()),
    )])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).click();
    h.run();
    choose_export_encoding(&mut h, "Windows-1258");
    assert!(
        h.get_by_label(&label("Include a byte-order mark"))
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label(&label("Export text file")).click();
    h.run();
    let report = h
        .state()
        .last_outcome()
        .unwrap()
        .format(&Catalogue::vietnamese().unwrap());
    assert!(!report.is_success);
    assert!(report.text.contains("A1"));
    assert_eq!(std::fs::read(&path).unwrap(), b"old export");
    assert!(h.query_by_label(&label("Text export options")).is_some());
    choose_export_encoding(&mut h, "UTF-8");
    h.get_by_label(&label("Export text file")).click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("Tiếng Việt Ł")
    );
    assert_eq!(value_at(h.state(), "A1"), Value::text("Tiếng Việt Ł"));
}
#[test]
fn csv_export_options_cancel_without_writing_or_moving_the_selection() {
    let dir = Directory::new();
    let path = dir.0.join("Cancel.csv");
    let shell = shell_with("A1", "Giữ nguyên").with_file_picker(Picker(VecDeque::from([(
        Purpose::ExportText,
        Some(path.clone()),
    )])));
    let mut h = harness_over(shell);
    let selection = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .selection()
        .clone();
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Export CSV or TSV")).click();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(
        h.state().session().active_document().unwrap().selection(),
        &selection
    );
    h.get_by_label(&label("Cancel")).click();
    h.run();
    assert!(!path.exists());
    assert_eq!(value_at(h.state(), "A1"), Value::text("Giữ nguyên"));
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

#[test]
fn file_preview_uses_content_for_mislabelled_csv_and_xlsx() {
    let dir = Directory::new();
    let text = dir.0.join("text.xlsx");
    std::fs::write(&text, "Nguyễn Thị Ánh;8,75\r\n").unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(text))])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("cũ"));
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nguyễn Thị Ánh"));
    assert_eq!(value_at(h.state(), "B1"), Value::Number(8.75));

    let workbook = dir.0.join("book.csv");
    use vietcell_engine::{
        Session,
        cmd::{self, ParamValue, ParamValues},
    };
    let mut source = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    source.execute("file.new", ParamValues::new());
    source.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("Trần Văn Minh".into())),
    );
    let original = workbook.with_extension("xlsx");
    assert!(
        source
            .execute(
                "file.saveAs",
                ParamValues::new().with("path", ParamValue::Text(original.display().to_string()))
            )
            .outcome
            .is_complete()
    );
    std::fs::rename(original, &workbook).unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(workbook))])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Trần Văn Minh"));
}

#[test]
fn legacy_encoding_override_redecodes_the_preview_before_import() {
    let dir = Directory::new();
    let target = dir.0.join("Danh sách VNI.csv");
    std::fs::write(&target, b"Nguye\xe3n Va\xean Minh;8,75\r\n").unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(target))])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Text encoding"))
        .click();
    h.run();
    h.get_by_label("UTF-8").click();
    h.run();
    assert!(
        !h.get_by_label(&label("Import"))
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(value_at(h.state(), "A1"), Value::text("cũ"));
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Text encoding"))
        .click();
    h.run();
    h.get_by_label("VNI Windows").scroll_to_me();
    h.run();
    h.get_by_label("VNI Windows").click();
    h.run();
    assert_eq!(
        h.get_by_role_and_label(egui::Role::ComboBox, &label("Text encoding"))
            .accesskit_node()
            .value(),
        Some("VNI Windows".to_owned())
    );
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::text("cũ"),
        "a popup choice must not also activate Import"
    );
    assert!(
        !h.get_by_label(&label("Import"))
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nguyễn Văn Minh"));
    assert_eq!(value_at(h.state(), "B1"), Value::Number(8.75));
}

#[test]
fn many_decoding_warnings_keep_the_import_action_reachable() {
    let dir = Directory::new();
    let target = dir.0.join("Recover.csv");
    let mut bytes = vec![0xef, 0xbb, 0xbf];
    for _ in 0..1000 {
        bytes.extend([0xff, b';']);
    }
    std::fs::write(&target, bytes).unwrap();
    let shell = shell_with("A1", "cũ")
        .with_file_picker(Picker(VecDeque::from([(Purpose::Open, Some(target))])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Open file")).click();
    h.run();
    h.get_by_label(&label("Import")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("\u{fffd}"));
    assert!(h.state().last_outcome().unwrap().outcome.warnings().len() >= 1000);
}
#[test]
fn reaches_file_export_pdf() {
    let dir = Directory::new();
    let target = dir.0.join("Báo cáo.pdf");
    let shell = shell_with("A1", "Trường Nguyễn Du").with_file_picker(Picker(VecDeque::from([(
        Purpose::ExportPdf,
        Some(target.clone()),
    )])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1650.0, 900.0));
    h.run();
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Export PDF")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Export PDF")).click();
    h.run();
    assert!(std::fs::read(&target).unwrap().starts_with(b"%PDF-1.7"));
    assert_eq!(value_at(h.state(), "A1"), Value::text("Trường Nguyễn Du"));
}
#[test]
fn reaches_print_preview() {
    let mut h = harness_over(shell_with("A1", "Nguyễn Văn Minh"));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Print preview")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Print preview")).click();
    h.run();
    h.get_by_label(&label("Close preview")).click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
    assert_eq!(value_at(h.state(), "A1"), Value::text("Nguyễn Văn Minh"));
}
#[test]
fn reaches_page_setup() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.get_by_role_and_label(egui::Role::Tab, &label("Page layout"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Page setup"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Print scale percent"))
        .focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_role_and_label(egui::Role::TextInput, &label("Print scale percent"))
        .type_text("75");
    h.run();
    h.get_by_label(&label("Apply")).click();
    h.run();
    let book = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<vietcell_model::Workbook>()
        .unwrap();
    assert_eq!(book.sheets()[0].print.scale_percent, 75);
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
}
#[test]
fn vietnamese_header_preset_opens_a_validated_pdf_date_dialog() {
    let dir = Directory::new();
    let target = dir.0.join("Ngày in.pdf");
    let shell = shell_with("A1", "Trường Nguyễn Du").with_file_picker(Picker(VecDeque::from([(
        Purpose::ExportPdf,
        Some(target.clone()),
    )])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1650.0, 900.0));
    h.run();
    h.get_by_role_and_label(egui::Role::Tab, &label("Page layout"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Page setup"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Header and footer preset"))
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Header and footer preset"))
        .click();
    h.run();
    h.get_by_label(&label("Sheet name and date")).click();
    h.run();
    h.get_by_label(&label("Apply")).click();
    h.run();
    let book = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<vietcell_model::Workbook>()
        .unwrap();
    assert_eq!(book.sheets()[0].print.header[0], "&A");
    assert_eq!(book.sheets()[0].print.footer[2], "&D");
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Export PDF")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Export PDF")).click();
    h.run();
    assert!(
        h.get_by_role_and_label(egui::Role::Button, &label("Create PDF"))
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_role_and_label(egui::Role::TextInput, &label("Print date/time"))
        .type_text("31/02/2026 19:30");
    h.run();
    assert!(
        h.get_by_role_and_label(egui::Role::Button, &label("Create PDF"))
            .accesskit_node()
            .is_disabled()
    );
    assert!(!target.exists());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_role_and_label(egui::Role::TextInput, &label("Print date/time"))
        .type_text("31/12/2026 19:30");
    h.run();
    h.get_by_label(&label("Create PDF")).click();
    h.run();
    assert!(std::fs::read(target).unwrap().starts_with(b"%PDF-1.7"));
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
}

#[test]
fn preview_exports_the_same_explicit_date_and_header_fields() {
    use vietcell_engine::{
        Session,
        cmd::{self, ParamValues},
    };
    let dir = Directory::new();
    let expected = dir.0.join("expected.pdf");
    let target = dir.0.join("preview.pdf");
    let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    for (id, values) in [
        ("file.new", vec![]),
        (
            "cell.set",
            vec![("cell", "A1"), ("text", "Nguyễn Văn Minh")],
        ),
        (
            "page.setup",
            vec![
                ("preset", "date"),
                ("notes", "end"),
                ("headings", "true"),
                ("footerLeft", "&T"),
                ("footerCenter", "&P / &N"),
            ],
        ),
        (
            "insert.note",
            vec![
                ("text", "Nhận xét: tiếng Việt đầy đủ"),
                ("author", "Giáo viên"),
            ],
        ),
        (
            "file.exportPdf",
            vec![
                ("path", expected.to_str().unwrap()),
                ("timestamp", "2026-12-31T19:30:00"),
            ],
        ),
    ] {
        let params =
            ParamValues::from_text(session.registry().find(id).unwrap().params, values).unwrap();
        assert!(session.execute(id, params).outcome.is_complete());
    }
    let shell = vietcell_ui::Shell::from_session(session, Catalogue::vietnamese().unwrap())
        .with_file_picker(Picker(VecDeque::from([(
            Purpose::ExportPdf,
            Some(target.clone()),
        )])));
    let mut h = harness_over(shell);
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Print preview")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Print preview")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Print date/time"))
        .focus();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Print date/time"))
        .type_text("31/12/2026 19:30");
    h.run();
    h.get_by_label(&label("Export this preview as PDF")).click();
    h.run();
    assert_eq!(
        std::fs::read(expected).unwrap(),
        std::fs::read(target).unwrap()
    );
}
#[test]
fn reaches_page_print_area() {
    let mut h = harness_over(shell_with("B2", "Điểm"));
    h.key_press(egui::Key::ArrowRight);
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    h.get_by_role_and_label(egui::Role::Tab, &label("Page layout"))
        .click();
    h.run();
    h.get_by_label(&label("Print area")).click();
    h.run();
    let book = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<vietcell_model::Workbook>()
        .unwrap();
    assert_eq!(book.sheets()[0].print.areas, vec!["B2".parse().unwrap()]);
}
#[derive(Debug, Default)]
struct TestPrinter(std::sync::Mutex<Vec<(Vec<u8>, vietcell_engine::print_hook::PrintJob)>>);
impl vietcell_engine::print_hook::PrintService for TestPrinter {
    fn printers(&self) -> Result<Vec<vietcell_engine::print_hook::Printer>, String> {
        Ok(vec![vietcell_engine::print_hook::Printer {
            name: "Máy in thử".to_owned(),
            is_default: true,
        }])
    }
    fn submit(
        &self,
        pdf: &[u8],
        job: &vietcell_engine::print_hook::PrintJob,
    ) -> Result<String, String> {
        self.0.lock().unwrap().push((pdf.to_vec(), job.clone()));
        Ok("test-job-ui".to_owned())
    }
}
fn shell_with_printer(printer: std::sync::Arc<TestPrinter>) -> vietcell_ui::Shell {
    let mut session =
        vietcell_engine::Session::new(vietcell_engine::cmd::workbook::registry().unwrap())
            .unwrap()
            .with_print_service(printer);
    session.execute("file.new", Default::default());
    session.execute(
        "cell.set",
        vietcell_engine::cmd::ParamValues::new()
            .with(
                "cell",
                vietcell_engine::cmd::ParamValue::Cell("A1".parse().unwrap()),
            )
            .with(
                "text",
                vietcell_engine::cmd::ParamValue::Text("Tiếng Việt".to_owned()),
            ),
    );
    vietcell_ui::Shell::from_session(session, Catalogue::vietnamese().unwrap())
}
#[test]
fn reaches_print_printers() {
    let printer = std::sync::Arc::new(TestPrinter::default());
    let mut h = harness_over(shell_with_printer(printer.clone()));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("List system printers"))
        .scroll_to_me();
    h.run();
    h.get_by_label(&label("List system printers")).click();
    h.run();
    let status = h
        .state()
        .last_outcome()
        .unwrap()
        .format(&Catalogue::vietnamese().unwrap());
    assert!(status.text.contains("Máy in thử"));
    assert!(status.is_success);
    assert!(printer.0.lock().unwrap().is_empty());
}
#[test]
fn reaches_print_submit() {
    let printer = std::sync::Arc::new(TestPrinter::default());
    let mut h = harness_over(shell_with_printer(printer.clone()));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Print"))
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Print"))
        .click();
    h.run();
    h.get_by_label(&label("Apply")).click();
    h.run();
    let jobs = printer.0.lock().unwrap();
    assert_eq!(jobs.len(), 1);
    assert!(jobs[0].0.starts_with(b"%PDF-1.7"));
    assert_eq!(jobs[0].1.printer, None);
    assert_eq!(jobs[0].1.copies, 1);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Tiếng Việt"));
}
fn ok(h: &egui_kittest::Harness<'static, vietcell_ui::Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
#[test]
fn reaches_workbook_settings() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Workbook settings")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Workbook settings")).click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_history_version_save() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Save version")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Save version")).click();
    h.run();
    // Saving asks for the version's name first; the default is accepted here.
    h.get_by_label(&label("Apply")).click();
    h.run();
    ok(&h);
}
fn save_version(h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>) {
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Save version")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Save version")).click();
    h.run();
    h.get_by_label(&label("Apply")).click();
    h.run();
}
fn open_version_history(h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>) {
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Version history")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Version history")).click();
    h.run();
}
#[test]
fn reaches_history_version_list() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    save_version(&mut h);
    open_version_history(&mut h);
    // The list opens in its own window, one row per saved version.
    assert!(
        h.query_by_role_and_label(egui::Role::Window, &label("Version history"))
            .is_some()
    );
    assert!(h.query_by_label("#1").is_some());
}
#[test]
fn reaches_history_version_restore() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    save_version(&mut h);
    crate::support::type_and_commit(&mut h, "1");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(1.0));
    open_version_history(&mut h);
    h.get_by_role_and_label(egui::Role::Button, &label("Restore version"))
        .click();
    h.run();
    ok(&h);
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
}
#[test]
fn reaches_collab_share() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Share")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Share")).click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_collab_lock_range() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Lock range")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Lock range")).click();
    h.run();
    let field = label("Range to lock");
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    // The field may already have focus with its prefilled text; select it so
    // typing replaces the text wherever the click put the caret.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text("A1:A1");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
