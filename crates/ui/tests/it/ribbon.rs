use crate::support::{harness, type_and_commit, value_at};
use egui_kittest::kittest::{NodeT, Queryable};
use vietcell_core::value::Value;

#[test]
fn borrowed_ribbon_switches_tabs_and_reports_unavailable_controls_as_disabled() {
    let mut h = harness();
    h.set_size(egui::vec2(1440.0, 800.0));
    h.run();
    assert!(h.get_by_label("Gộp ô").accesskit_node().is_disabled());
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
    h.get_by_label("Màu thẻ trang").click();
    h.run();
    h.get_by_label(
        vietcell_i18n::Catalogue::vietnamese()
            .unwrap()
            .translate("Cancel"),
    )
    .click();
    h.run();
    h.get_by_label("Thu thanh công cụ").click();
    h.run();
    assert!(h.query_by_label("Màu thẻ trang").is_none());
    type_and_commit(&mut h, "5");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(5.0));
    h.get_by_label("Mở thanh công cụ").click();
    h.run();
    assert!(h.query_by_label("Màu thẻ trang").is_some());
}
