use crate::support::{harness_over, value_at};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_ui::Shell;

fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn parameter(command: &str, field: &str) -> String {
    let registry = cmd::workbook::registry().unwrap();
    label(
        registry
            .find(command)
            .unwrap()
            .params
            .iter()
            .find(|p| p.name == field)
            .unwrap()
            .label,
    )
}
fn harness(cells: &[(&str, &str)]) -> Harness<'static, Shell> {
    let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        session
            .execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    for (cell, text) in cells {
        assert!(
            session
                .execute(
                    "cell.set",
                    ParamValues::new()
                        .with("cell", ParamValue::Cell(cell.parse().unwrap()))
                        .with("text", ParamValue::Text((*text).to_owned()))
                )
                .outcome
                .is_complete()
        );
    }
    let mut h = harness_over(Shell::from_session(
        session,
        Catalogue::vietnamese().unwrap(),
    ));
    h.set_size(egui::vec2(1440.0, 900.0));
    h.run();
    h
}
fn open(h: &mut Harness<'static, Shell>, key: &str) {
    // Several editing tools sit behind a menu button on the Excel-style ribbon.
    match key {
        "Find all" => return crate::support::choose(h, &label("Find"), "Tìm tất cả..."),
        "Replace" => return crate::support::choose(h, &label("Find"), "Thay thế..."),
        "Fill series" => return crate::support::choose(h, "Điền", "Điền chuỗi..."),
        "Sort rows" => {
            h.get_by_role_and_label(egui::Role::Tab, &label("Data"))
                .click();
            h.run();
            return crate::support::choose(h, &label("Sort"), "Tuỳ chỉnh...");
        }
        _ => {}
    }
    h.get_by_role_and_label(egui::Role::Button, &label(key))
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label(key))
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
}
fn field(h: &mut Harness<'static, Shell>, command: &str, name: &str, text: &str) {
    let label = parameter(command, name);
    h.get_by_role_and_label(egui::Role::TextInput, &label)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    // Backspace also clears a field when the replacement is deliberately empty.
    h.key_press(egui::Key::Backspace);
    h.run();
    if !text.is_empty() {
        h.get_by_role_and_label(egui::Role::TextInput, &label)
            .type_text(text);
        h.run();
    }
}
fn checkbox(h: &mut Harness<'static, Shell>, command: &str, name: &str) {
    h.get_by_role_and_label(egui::Role::CheckBox, &parameter(command, name))
        .click();
    h.run();
}
fn apply(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
}
fn undo(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Button, &label("Undo"))
        .click();
    h.run();
}

#[test]
fn reaches_edit_find_all() {
    let mut h = harness(&[("A1", "Hà Nội"), ("A2", "HA NOI"), ("A3", "Huế")]);
    let before = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .content_snapshot();
    open(&mut h, "Find all");
    field(&mut h, "edit.findAll", "query", "ha noi");
    apply(&mut h);
    let result = &h.state().last_outcome().unwrap().outcome;
    assert!(matches!(result, cmd::Outcome::DoneWithText { text, .. } if text == "1 A2"));
    assert!(before.same_content(h.state().session().active_document().unwrap().content()));
}

#[test]
fn find_all_formula_search_keeps_failed_parameters_and_retries_from_the_dialog() {
    let mut h = harness(&[("B1", "=SUM(1;2)")]);
    open(&mut h, "Find all");
    field(&mut h, "edit.findAll", "query", "SUM");
    apply(&mut h);
    assert!(!h.state().last_outcome().unwrap().outcome.is_complete());
    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, &parameter("edit.findAll", "query"))
            .is_some()
    );
    checkbox(&mut h, "edit.findAll", "searchFormulas");
    apply(&mut h);
    assert!(
        matches!(&h.state().last_outcome().unwrap().outcome, cmd::Outcome::DoneWithText { text, .. } if text == "1 B1")
    );
    assert_eq!(value_at(h.state(), "B1"), Value::Number(3.0));
}

#[test]
fn reaches_edit_replace() {
    let mut h = harness(&[("A1", "Hà Nội"), ("A2", "ha noi"), ("A3", "Huế")]);
    open(&mut h, "Replace");
    field(&mut h, "edit.replace", "query", "ha noi");
    field(&mut h, "edit.replace", "replacement", "HN");
    apply(&mut h);
    // Accents count by default: only the unaccented cell is replaced.
    assert_eq!(value_at(h.state(), "A1"), Value::text("Hà Nội"));
    assert_eq!(value_at(h.state(), "A2"), Value::text("HN"));
    assert_eq!(value_at(h.state(), "A3"), Value::text("Huế"));
    undo(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Hà Nội"));
    assert_eq!(value_at(h.state(), "A2"), Value::text("ha noi"));
}

#[test]
fn replace_shortcut_can_remove_text_and_escape_cancels_without_changing_the_sheet() {
    let mut h = harness(&[("A1", "HN-HN"), ("A2", "HN-HN")]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::H);
    h.run();
    field(&mut h, "edit.replace", "query", "HN");
    field(&mut h, "edit.replace", "range", "A1");
    apply(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("-"));
    assert_eq!(value_at(h.state(), "A2"), Value::text("HN-HN"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::H);
    h.run();
    field(&mut h, "edit.replace", "query", "HN");
    field(&mut h, "edit.replace", "replacement", "changed");
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(value_at(h.state(), "A2"), Value::text("HN-HN"));
}

#[test]
fn partial_replace_closes_after_a_real_edit_and_preserves_formula_cells_and_one_step_undo() {
    let mut h = harness(&[("A1", "Hà Nội"), ("B1", "=\"Hà Nội\"")]);
    open(&mut h, "Replace");
    // Replace matches accents exactly by default (RT-EDIT-04).
    field(&mut h, "edit.replace", "query", "Hà Nội");
    field(&mut h, "edit.replace", "replacement", "HN");
    apply(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("HN"));
    assert_eq!(value_at(h.state(), "B1"), Value::text("Hà Nội"));
    assert!(
        matches!(&h.state().last_outcome().unwrap().outcome, cmd::Outcome::Partial { done, not_done, .. } if done == "1" && not_done == "1")
    );
    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, &parameter("edit.replace", "query"))
            .is_none()
    );
    undo(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Hà Nội"));
}

#[test]
fn reaches_edit_fill() {
    let mut h = harness(&[("A1", "2"), ("A2", "4")]);
    open(&mut h, "Fill series");
    assert_eq!(value_at(h.state(), "A3"), Value::Blank);
    field(&mut h, "edit.fill", "range", "A1:A5");
    apply(&mut h);
    assert_eq!(value_at(h.state(), "A3"), Value::Number(6.0));
    assert_eq!(value_at(h.state(), "A5"), Value::Number(10.0));
    undo(&mut h);
    assert_eq!(value_at(h.state(), "A3"), Value::Blank);
    assert_eq!(value_at(h.state(), "A1"), Value::Number(2.0));
}

#[test]
fn reaches_data_sort() {
    let mut h = harness(&[
        ("A1", "Tên"),
        ("B1", "Mã"),
        ("A2", "Đinh"),
        ("B2", "2"),
        ("A3", "Dương"),
        ("B3", "3"),
        ("A4", "An"),
        ("B4", "4"),
    ]);
    // Custom sort opens on the region around the active cell, keyed on its column, with the
    // header row kept in place.
    open(&mut h, "Sort rows");
    run_sort_window(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Tên"));
    assert_eq!(value_at(h.state(), "A2"), Value::text("An"));
    assert_eq!(value_at(h.state(), "B2"), Value::Number(4.0));
    assert_eq!(value_at(h.state(), "A3"), Value::text("Dương"));
    assert_eq!(value_at(h.state(), "A4"), Value::text("Đinh"));
    undo(&mut h);
    assert_eq!(value_at(h.state(), "A2"), Value::text("Đinh"));
}

/// Presses the sort window's own Sort button (the ribbon's Sort menu shares its name).
fn run_sort_window(h: &mut Harness<'static, Shell>) {
    h.query_all_by_role_and_label(egui::Role::Button, "Sắp xếp")
        .last()
        .unwrap()
        .click();
    h.run();
}

#[test]
fn reaches_data_remove_duplicates() {
    let mut h = harness(&[
        ("A1", "Tên"),
        ("B1", "Mã"),
        ("A2", "hoa"),
        ("B2", "x"),
        ("A3", "HOA"),
        ("B3", "y"),
        ("A4", "hoà"),
        ("B4", "z"),
    ]);
    h.get_by_role_and_label(egui::Role::Tab, &label("Data"))
        .click();
    h.run();
    open(&mut h, "Remove duplicates");
    assert_eq!(value_at(h.state(), "A3"), Value::text("HOA"));
    field(&mut h, "data.removeDuplicates", "range", "A1:B4");
    field(&mut h, "data.removeDuplicates", "columns", "A");
    checkbox(&mut h, "data.removeDuplicates", "headerRow");
    apply(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Tên"));
    assert_eq!(value_at(h.state(), "A2"), Value::text("hoa"));
    assert_eq!(value_at(h.state(), "B2"), Value::text("x"));
    assert_eq!(value_at(h.state(), "A3"), Value::text("hoà"));
    assert_eq!(value_at(h.state(), "B3"), Value::text("z"));
    assert_eq!(value_at(h.state(), "A4"), Value::Blank);
    undo(&mut h);
    assert_eq!(value_at(h.state(), "A3"), Value::text("HOA"));
}

#[test]
fn sorting_a_narrow_column_waits_for_an_explicit_expansion_choice() {
    let mut h = harness(&[
        ("A1", "Đinh"),
        ("B1", "row 1"),
        ("A2", "An"),
        ("B2", "row 2"),
    ]);
    // Only A1:A2 selected while column B holds the rest of each row: sorting must not move the
    // names away from their rows on its own.
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open(&mut h, "Sort rows");
    h.get_by_label("Dữ liệu có hàng tiêu đề").click();
    h.run();
    run_sort_window(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Đinh"));
    assert_eq!(value_at(h.state(), "B1"), Value::text("row 1"));
    assert!(
        matches!(&h.state().last_outcome().unwrap().outcome, cmd::Outcome::Failed { reason } if reason.contains("expand"))
    );
    // Choosing the whole block explicitly sorts the rows together.
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    open(&mut h, "Sort rows");
    h.get_by_label("Dữ liệu có hàng tiêu đề").click();
    h.run();
    // The active cell moved to B2 while extending; sort on the names in column A.
    // The row's first drop-down is the column; the second, sharing its caption, the order.
    h.query_all_by_role_and_label(egui::Role::ComboBox, "Sắp xếp theo")
        .next()
        .unwrap()
        .click();
    h.run();
    // The grid's column header shares the caption; the open list is drawn last.
    h.query_all_by_label("Cột A").last().unwrap().click();
    h.run();
    run_sort_window(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::text("An"));
    assert_eq!(value_at(h.state(), "B1"), Value::text("row 2"));
}

#[test]
fn filling_right_continues_the_vietnamese_weekday_list_across_the_week_boundary() {
    let mut h = harness(&[("A1", "Thứ Bảy")]);
    open(&mut h, "Fill series");
    field(&mut h, "edit.fill", "range", "A1:D1");
    h.get_by_role_and_label(egui::Role::ComboBox, &parameter("edit.fill", "direction"))
        .click();
    h.run();
    // The ribbon also has a Fill right button; select the option exposing toggle state.
    h.query_all_by_label(&label("Fill right"))
        .find(|node| node.accesskit_node().toggled().is_some())
        .unwrap()
        .click();
    h.run();
    apply(&mut h);
    assert_eq!(value_at(h.state(), "B1"), Value::text("Chủ Nhật"));
    assert_eq!(value_at(h.state(), "C1"), Value::text("Thứ Hai"));
    assert_eq!(value_at(h.state(), "D1"), Value::text("Thứ Ba"));
}

fn selected_areas(h: &Harness<'static, Shell>) -> Vec<String> {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .selection()
        .areas
        .iter()
        .map(|a| a.to_a1())
        .collect()
}

#[test]
fn reaches_edit_go_to() {
    let mut h = harness(&[("A1", "Hà Nội")]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::G);
    h.run();
    field(&mut h, "edit.goTo", "reference", "C7");
    apply(&mut h);
    let selection = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .selection()
        .clone();
    assert_eq!(selection.active_cell.to_a1(), "C7");
    assert_eq!(value_at(h.state(), "A1"), Value::text("Hà Nội"));
}

#[test]
fn reaches_edit_go_to_special() {
    let mut h = harness(&[("A1", "Tên"), ("B2", "8")]);
    open(&mut h, "Go To Special...");
    apply(&mut h);
    let mut areas = selected_areas(&h);
    areas.sort();
    assert_eq!(areas, ["A2", "B1"]);
}

#[test]
fn reaches_edit_paste_special() {
    let mut h = harness(&[("A1", "=1+1")]);
    h.get_by_role_and_label(egui::Role::Cell, "Ô A1").click();
    h.run();
    open(&mut h, "Copy");
    h.get_by_role_and_label(egui::Role::Cell, "Ô B1").click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Paste options"))
        .click();
    h.run();
    open(&mut h, "Paste Special...");
    h.get_by_role_and_label(egui::Role::RadioButton, &label("Paste values"))
        .click();
    h.run();
    apply(&mut h);
    assert_eq!(value_at(h.state(), "B1"), Value::Number(2.0));
    undo(&mut h);
    assert_eq!(value_at(h.state(), "B1"), Value::Blank);
}
