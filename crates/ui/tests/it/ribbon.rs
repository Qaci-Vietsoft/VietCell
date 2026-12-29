use crate::support::{harness, type_and_commit, value_at};
use egui_kittest::kittest::{NodeT, Queryable};
use vietcell_core::value::Value;

#[test]
fn borrowed_ribbon_switches_tabs_and_reports_unavailable_controls_as_disabled() {
    let mut h = harness();
    h.set_size(egui::vec2(1440.0, 800.0));
    h.run();
    // Nothing has been done yet, so there is nothing to undo.
    assert!(h.get_by_label("Hoàn tác").accesskit_node().is_disabled());
    for label in [
        "Chèn",
        "Vẽ",
        "Bố cục trang",
        "Công thức",
        "Dữ liệu",
        "Kiểm tra",
        "Hiển thị",
        "Tự động hoá",
        "Trang chủ",
    ] {
        h.get_by_role_and_label(egui::Role::Tab, label).click();
        h.run();
        assert_eq!(
            h.get_by_role_and_label(egui::Role::Tab, label)
                .accesskit_node()
                .is_selected(),
            Some(true)
        );
    }
}

#[test]
fn borrowed_ribbon_dispatches_sheet_commands_and_can_collapse_for_editing() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Tab, "Hiển thị").click();
    h.run();
    // The tab colour opens a palette; "no colour" dispatches the sheet command at once.
    h.get_by_label("Màu thẻ trang").scroll_to_me();
    h.run();
    h.get_by_label("Màu thẻ trang").click();
    h.run();
    h.query_all_by_label("Không màu").last().unwrap().click();
    h.run();
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
    h.get_by_label("Thu thanh công cụ").click();
    h.run();
    assert!(h.query_by_label("Màu thẻ trang").is_none());
    type_and_commit(&mut h, "5");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(5.0));
    h.get_by_label("Mở thanh công cụ").click();
    h.run();
    assert!(h.query_by_label("Màu thẻ trang").is_some());
}

#[test]
fn ctrl_f1_returns_space_to_the_sheet_without_interrupting_editing() {
    let mut h = harness();
    let before = h.state().grid_state().visible_rows;
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F1);
    h.run();
    assert!(h.query_by_label("Đậm").is_none());
    assert!(h.state().grid_state().visible_rows > before + 2);
    type_and_commit(&mut h, "8,75");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F1);
    h.run();
    assert!(h.query_by_label("Đậm").is_some());
}

#[test]
fn compact_home_keeps_fourteen_readable_rows_and_named_controls_on_small_windows() {
    let mut h = harness();
    for width in [720.0, 1000.0, 1440.0] {
        h.set_size(egui::vec2(width, 700.0));
        h.run();
        assert!(h.state().grid_state().visible_rows >= 14, "width={width}");
        assert_eq!(
            h.get_by_label("Tên phông chữ").accesskit_node().role(),
            egui::Role::ComboBox
        );
        assert_eq!(
            h.get_by_label("Đậm").accesskit_node().is_selected(),
            Some(false)
        );
    }
    h.get_by_label("Đậm").click();
    h.run();
    assert_eq!(
        h.get_by_label("Đậm").accesskit_node().is_selected(),
        Some(true)
    );
}

#[test]
fn formula_bar_function_button_inserts_a_calculated_formula() {
    let mut h = harness();
    let cat = vietcell_i18n::Catalogue::vietnamese().unwrap();
    h.get_by_label(cat.translate("Insert function from formula bar"))
        .click();
    h.run();
    h.get_by_role_and_label(
        egui::Role::TextInput,
        cat.translate("Formula using the current locale"),
    )
    .click();
    h.run();
    h.get_by_role_and_label(
        egui::Role::TextInput,
        cat.translate("Formula using the current locale"),
    )
    .type_text("SUM(1,5;2,5)");
    h.run();
    h.get_by_label(cat.translate("Apply")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Number(4.0));
}

/// The AI formula assistant has its own visible affordance on the formula bar (not just the
/// File-tab command), so it is discoverable without already knowing the Tab-trigger exists.
#[test]
fn formula_bar_has_a_visible_ai_assistant_button_that_opens_the_connect_dialog() {
    let mut h = harness();
    let cat = vietcell_i18n::Catalogue::vietnamese().unwrap();
    h.get_by_label(cat.translate("Create a formula with AI: click to connect the assistant first"))
        .click();
    h.run();
    assert!(
        h.query_by_label(cat.translate("Connect the AI assistant"))
            .is_some(),
        "clicking the formula bar's AI button must open the connect dialog"
    );
}
