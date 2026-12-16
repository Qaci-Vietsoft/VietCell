//! One demonstration per binding: activate the control a person would use, and show the
//! document changed.
//!
//! `cargo xtask reachability` finds these by name. A test called `reaches_file_new` demonstrates
//! `file.new`; a binding with no such test is reported as bound but undemonstrated, which is a
//! different thing from unreachable and from deliberately absent. The convention exists so the
//! check needs no second table to keep in step with the first.
//!
//! "The document changed" is asserted through the session, not through the drawing: a control
//! that repainted something without executing its command would pass a visual check.

use crate::support::{
    active_cell, harness, shell_with_assist_connect_hook, shell_with_assist_hook, type_and_commit,
    type_and_request_draft, value_at,
};
use egui_kittest::kittest::Queryable;
use vietcell_core::value::Value;

#[test]
fn reaches_file_new() {
    let mut harness = harness();
    // Put the document in a state a new one would not be in.
    type_and_commit(&mut harness, "7,5");
    assert_eq!(value_at(harness.state(), "A1"), Value::Number(7.5));

    harness.get_by_label("Sổ tính mới").click();
    harness.run();

    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Blank,
        "the new workbook control must open a document, not leave the old one in place",
    );
}

#[test]
fn reaches_history_undo() {
    let mut harness = harness();
    type_and_commit(&mut harness, "7,5");
    harness.get_by_label("Hoàn tác").click();
    harness.run();
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Blank,
        "the undo control must undo",
    );
}

#[test]
fn reaches_history_redo() {
    let mut harness = harness();
    type_and_commit(&mut harness, "7,5");
    harness.get_by_label("Hoàn tác").click();
    harness.run();
    harness.get_by_label("Làm lại").click();
    harness.run();
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Number(7.5),
        "the redo control must reapply what undo took away",
    );
}

#[test]
fn reaches_document_close() {
    let mut harness = harness();
    assert!(
        harness.state().session().active_document().is_some(),
        "a document is open to begin with, or closing proves nothing",
    );

    harness.get_by_label("Đóng tài liệu").click();
    harness.run();

    assert!(
        harness.state().session().active_document().is_none(),
        "the close control must close the document when there is nothing unsaved to lose",
    );
    assert!(
        harness
            .state()
            .grid_state()
            .rendered_row_height(1)
            .is_none(),
        "closing releases the derived layout snapshot"
    );
}

#[test]
fn reaches_cell_set() {
    let mut harness = harness();
    // The editor is the control here: characters arrive, the surface takes them, Enter commits.
    type_and_commit(&mut harness, "7,5");
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Number(7.5),
        "the editing surface must reach the cell command",
    );
}

#[test]
fn reaches_selection_set() {
    let mut harness = harness();
    assert_eq!(active_cell(harness.state()).to_a1(), "A1");

    // The grid is the control: every cell is a node a person can click.
    harness.get_by_label("Ô C3").click();
    harness.run();

    assert_eq!(
        active_cell(harness.state()).to_a1(),
        "C3",
        "clicking a cell must reach the selection command",
    );
}

#[test]
fn the_toolbar_is_built_from_the_binding_table_and_not_alongside_it() {
    use egui::Role;
    use egui_kittest::kittest::NodeT;
    use vietcell_ui::commands::bindings::{BINDINGS, PathKind};

    let harness = harness();
    let buttons: Vec<String> = harness
        .query_all(egui_kittest::kittest::by())
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .filter_map(|node| node.accesskit_node().label())
        .collect();

    let toolbar: Vec<&str> = BINDINGS
        .iter()
        .filter(|binding| binding.kind == PathKind::Toolbar)
        .map(|binding| binding.label)
        .collect();

    assert!(
        !toolbar.is_empty(),
        "the table declares no toolbar control, so this test would compare two empty lists",
    );
    let cat = vietcell_i18n::Catalogue::vietnamese().unwrap();
    for label in toolbar {
        assert_eq!(
            buttons
                .iter()
                .filter(|name| name.as_str() == cat.translate(label))
                .count(),
            1,
            "each toolbar binding must draw exactly one translated control: {label}; drawn={buttons:?}"
        );
    }
}

fn open_sheet_menu(h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>, label: &str) {
    h.get_by_label("Thao tác trang tính").click();
    h.run();
    h.get_by_label(label).click();
    h.run();
}
fn set_field(h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>, label: &str, value: &str) {
    h.get_by_role_and_label(egui::Role::TextInput, label)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, label)
        .type_text(value);
    h.run();
}
fn apply(h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>) {
    h.get_by_label("Áp dụng").click();
    h.run();
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
fn add_sheet(h: &mut egui_kittest::Harness<'static, vietcell_ui::Shell>) {
    open_sheet_menu(h, "Thêm trang tính");
    apply(h);
}
fn workbook<'a>(
    h: &'a egui_kittest::Harness<'static, vietcell_ui::Shell>,
) -> &'a vietcell_model::Workbook {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
        .unwrap()
}
#[test]
fn reaches_sheet_add() {
    let mut h = harness();
    add_sheet(&mut h);
    assert_eq!(workbook(&h).sheets().len(), 2);
    assert_eq!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .selection()
            .sheet,
        "Trang 2"
    );
}
#[test]
fn reaches_sheet_activate() {
    let mut h = harness();
    add_sheet(&mut h);
    h.get_by_label("Trang 1").click();
    h.run();
    assert_eq!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .selection()
            .sheet,
        "Trang 1"
    );
}
#[test]
fn reaches_sheet_rename() {
    let mut h = harness();
    open_sheet_menu(&mut h, "Đổi tên trang tính");
    set_field(&mut h, "Tên trang tính mới", "Ngân sách");
    apply(&mut h);
    assert!(workbook(&h).sheet_named("Ngân sách").is_some());
    type_and_commit(&mut h, "7,5");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(7.5));
}
#[test]
fn reaches_sheet_copy() {
    let mut h = harness();
    type_and_commit(&mut h, "7,5");
    open_sheet_menu(&mut h, "Sao chép trang tính");
    apply(&mut h);
    let copy = workbook(&h).sheet_named("Trang 2").unwrap();
    assert_eq!(
        copy.cells.get("A1".parse().unwrap()).cached_value(),
        &Value::Number(7.5)
    );
}
#[test]
fn reaches_sheet_move() {
    let mut h = harness();
    add_sheet(&mut h);
    open_sheet_menu(&mut h, "Di chuyển trang tính");
    set_field(&mut h, "Vị trí thẻ, đếm từ 1", "1");
    apply(&mut h);
    assert_eq!(workbook(&h).sheets()[0].name(), "Trang 2");
}
#[test]
fn reaches_sheet_delete() {
    let mut h = harness();
    add_sheet(&mut h);
    open_sheet_menu(&mut h, "Xoá trang tính");
    apply(&mut h);
    assert_eq!(workbook(&h).sheets().len(), 1);
    h.get_by_label("Hoàn tác").click();
    h.run();
    assert_eq!(workbook(&h).sheets().len(), 2);
}
#[test]
fn reaches_sheet_visibility() {
    let mut h = harness();
    add_sheet(&mut h);
    open_sheet_menu(&mut h, "Trạng thái hiển thị trang tính");
    apply(&mut h);
    assert_eq!(workbook(&h).unhide_list().count(), 1);
    assert_eq!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .selection()
            .sheet,
        "Trang 1"
    );
    open_sheet_menu(&mut h, "Trạng thái hiển thị trang tính");
    h.get_by_role_and_label(egui::Role::ComboBox, "Tên trang tính")
        .click();
    h.run();
    h.get_by_label("Trang 2").click();
    h.run();
    h.get_by_role_and_label(egui::Role::ComboBox, "Trạng thái hiển thị trang tính")
        .click();
    h.run();
    h.get_by_label("Hiện").click();
    h.run();
    apply(&mut h);
    assert_eq!(workbook(&h).unhide_list().count(), 0);
}

#[test]
fn sheet_dialog_escape_cancels_without_changing_the_workbook() {
    let mut h = harness();
    open_sheet_menu(&mut h, "Thêm trang tính");
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(workbook(&h).sheets().len(), 1);
    assert!(h.query_by_label("Áp dụng").is_none());
    type_and_commit(&mut h, "5");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(5.0));
}
#[test]
fn reaches_assist_formula_draft() {
    use vietcell_engine::assist_hook::{DraftError, DraftRequest, FormulaDraftHook};

    #[derive(Debug)]
    struct Fixed;
    impl FormulaDraftHook for Fixed {
        fn draft(&self, _request: &DraftRequest) -> Result<String, DraftError> {
            Ok("=SUM(A1:A2)".to_owned())
        }
    }

    let shell = shell_with_assist_hook(std::sync::Arc::new(Fixed));
    let mut harness = crate::support::harness_over(shell);

    // Typing a description after `=` sends nothing by itself -- only Tab does.
    harness.event(egui::Event::Text("=tổng A1 và A2".to_owned()));
    harness.run();
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Blank,
        "typing alone must not reach the assistant or the cell",
    );

    type_and_request_draft(&mut harness, "tổng A1 và A2");

    assert!(
        harness.query_by_label("Chấp nhận").is_some(),
        "a valid draft must be shown as a popup the user can accept",
    );
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Blank,
        "a draft must change nothing before it is accepted",
    );

    harness.get_by_label("Chấp nhận").click();
    harness.run();

    match &harness
        .state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<vietcell_model::Workbook>()
        .unwrap()
        .sheets()[0]
        .cells
        .get(vietcell_core::addr::CellAddr::new(1, 1).unwrap())
        .content
    {
        vietcell_model::cells::CellContent::Formula { source, .. } => {
            assert!(source.contains("SUM"), "{source}");
        }
        other => unreachable!("accepting the draft must write a formula, got {other:?}"),
    }
}

#[test]
fn reaches_assist_connect() {
    use vietcell_engine::assist_hook::{AssistConnectHook, ConnectError, ConnectRequest};

    #[derive(Debug)]
    struct Fixed;
    impl AssistConnectHook for Fixed {
        fn connect(&self, request: &ConnectRequest) -> Result<(), ConnectError> {
            assert_eq!(request.provider, "anthropic");
            assert_eq!(request.api_key, "sk-example-not-a-real-key");
            Ok(())
        }
    }

    let shell = shell_with_assist_connect_hook(std::sync::Arc::new(Fixed));
    let mut h = crate::support::harness_over(shell);
    // The File tab's buttons sit in a horizontal `ScrollArea`; wide enough that every entry,
    // including the last one, is visible without scrolling.
    h.set_size(egui::vec2(3200.0, 900.0));
    h.run();

    h.get_by_label("Tệp").click();
    h.run();
    h.get_by_label("Kết nối trợ lý AI").click();
    h.run();

    h.get_by_label("Anthropic (Claude)").click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Dán API key của bạn")
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Dán API key của bạn")
        .type_text("sk-example-not-a-real-key");
    h.run();
    h.get_by_label("Kết nối").click();
    // Connecting takes two frames on purpose: the first draws "checking the key", the second
    // sends the validating request -- more than `run`'s default step budget allows for.
    h.run_steps(8);

    assert!(
        h.query_by_label("Đang kiểm tra API key…").is_none(),
        "the checking state must clear once the request has run",
    );
    assert!(
        h.query_by_label("Đã kết nối. Trợ lý AI hiện đã được bật.")
            .is_some(),
        "a successful connection must be reported in the panel",
    );
}

#[test]
fn reaches_sheet_tab_colour() {
    let mut h = harness();
    open_sheet_menu(&mut h, "Màu thẻ");
    set_field(&mut h, "Màu thẻ", "08774D");
    apply(&mut h);
    assert_eq!(workbook(&h).sheets()[0].tab_colour, Some([8, 119, 77]));
}

/// The same Tab trigger, but from the formula bar rather than the in-cell editor -- the surface
/// the formula bar's own hint text tells people to use ("gõ = kèm mô tả rồi nhấn Tab").
#[test]
fn reaches_assist_formula_draft_from_the_formula_bar() {
    use vietcell_engine::assist_hook::{DraftError, DraftRequest, FormulaDraftHook};

    #[derive(Debug)]
    struct Fixed;
    impl FormulaDraftHook for Fixed {
        fn draft(&self, _request: &DraftRequest) -> Result<String, DraftError> {
            Ok("=SUM(A1:A2)".to_owned())
        }
    }

    let shell = shell_with_assist_hook(std::sync::Arc::new(Fixed));
    let mut h = crate::support::harness_over(shell);

    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung ô")
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung ô")
        .type_text("=tổng A1 và A2");
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();

    assert!(
        h.query_by_label("Gửi").is_some(),
        "Tab in the formula bar must reach the assistant, the same as Tab in a cell",
    );
}

/// Tab still navigates away from the formula bar when the draft is a plain value, not a
/// formula -- the assistant only claims the key while there is a description to send.
#[test]
fn tab_still_leaves_the_formula_bar_when_the_draft_is_not_a_formula() {
    let mut h = harness();
    h.get_by_role(egui::Role::TextInput).click();
    h.run();
    h.get_by_role(egui::Role::TextInput).type_text("123");
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();
    assert!(
        h.query_by_label("Gửi").is_none(),
        "a plain value has no description to draft from, so Tab must not reach the assistant",
    );
}

/// A drafting hook that records what it was asked for and answers with a fixed formula.
#[derive(Debug, Default)]
struct Recording {
    asked: std::sync::Mutex<Vec<String>>,
}
impl vietcell_engine::assist_hook::FormulaDraftHook for Recording {
    fn draft(
        &self,
        request: &vietcell_engine::assist_hook::DraftRequest,
    ) -> Result<String, vietcell_engine::assist_hook::DraftError> {
        self.asked
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(request.description.clone());
        Ok("=SUM(B1:B2)".to_owned())
    }
}

/// The AI button opens a description field where plain Vietnamese is typed with no `=` at all;
/// typing sends nothing, Enter asks once, and accepting writes the formula into the active cell.
#[test]
fn reaches_assist_formula_draft_in_description_mode_without_an_equals_sign() {
    let hook = std::sync::Arc::new(Recording::default());
    let shell = shell_with_assist_hook(hook.clone());
    let mut h = crate::support::harness_over(shell);

    h.get_by_label("Tạo công thức bằng AI từ mô tả bằng lời")
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Mô tả công thức bạn cần")
        .type_text("tổng B1 và B2");
    h.run();
    assert!(
        hook.asked.lock().unwrap().is_empty(),
        "typing a description alone must send nothing",
    );
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::Blank,
        "typing in the description field must not start editing the cell behind it",
    );

    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("Gửi").click();
    h.run_steps(8);

    assert_eq!(
        hook.asked.lock().unwrap().as_slice(),
        ["tổng B1 và B2".to_owned()],
        "Enter asks exactly once, with the description as typed -- no `=` needed",
    );
    assert!(
        h.query_by_label("Cho ô A1").is_some(),
        "the draft names the cell it will go into"
    );
    h.get_by_label("Chấp nhận").click();
    h.run();

    let book = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<vietcell_model::Workbook>()
        .unwrap()
        .clone();
    match &book.sheets()[0]
        .cells
        .get(vietcell_core::addr::CellAddr::new(1, 1).unwrap())
        .content
    {
        vietcell_model::cells::CellContent::Formula { source, .. } => {
            assert_eq!(source, "SUM(B1:B2)")
        }
        other => panic!("A1 should hold the accepted formula, found {other:?}"),
    }
    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, "Mô tả công thức bạn cần")
            .is_none(),
        "accepting closes the description field",
    );
}

/// Escape closes the description field without asking for anything.
#[test]
fn escape_closes_the_description_field_without_sending() {
    let hook = std::sync::Arc::new(Recording::default());
    let shell = shell_with_assist_hook(hook.clone());
    let mut h = crate::support::harness_over(shell);

    h.get_by_label("Tạo công thức bằng AI từ mô tả bằng lời")
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Mô tả công thức bạn cần")
        .type_text("trung bình cột B");
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();

    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, "Mô tả công thức bạn cần")
            .is_none(),
        "Escape closes the description field",
    );
    assert!(hook.asked.lock().unwrap().is_empty(), "nothing was sent");
}

/// Enter in the formula bar enters what was typed there. A single-line field gives up focus
/// itself on Enter, so a check for "focused and Enter pressed" never fired and the bar could not
/// commit anything -- only the in-cell editor could.
#[test]
fn enter_in_the_formula_bar_commits_the_formula() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung ô")
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung ô")
        .type_text("=1+2");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Number(3.0));
}

/// Typing the start of a function name after `=` offers matching functions, and accepting one
/// inserts the name with its opening parenthesis -- all locally, with nothing sent anywhere.
#[test]
fn function_names_complete_while_a_formula_is_typed() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung ô")
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung ô")
        .type_text("=su");
    h.run();
    assert!(
        h.query_all_by_label_contains("SUMIF").next().is_some(),
        "matching functions are offered while the name is typed",
    );

    // The first suggestion is the most common match, SUM; Enter takes it rather than committing.
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::Blank,
        "accepting a suggestion must not enter the half-typed formula",
    );
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung ô")
        .type_text("1;2)");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Number(3.0));
}
