use crate::support::{harness_over, shell_with, value_at};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::{style::*, value::Value};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;
fn harness() -> Harness<'static, Shell> {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
}
fn style(h: &Harness<'static, Shell>) -> Style {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.styles
        .get(
            b.sheets()
                .first()
                .unwrap()
                .cells
                .get("A1".parse().unwrap())
                .style,
        )
        .clone()
}
fn field(h: &mut Harness<'static, Shell>, key: &str, text: &str) {
    let label = label(key);
    h.get_by_role_and_label(egui::Role::TextInput, &label)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label)
        .type_text(text);
    h.run();
    click(h, "Apply");
}
#[test]
fn reaches_home_bold() {
    let mut h = harness();
    click(&mut h, "Bold");
    assert!(style(&h).font.bold);
    click(&mut h, "Undo");
    assert!(!style(&h).font.bold);
}
#[test]
fn reaches_home_italic() {
    let mut h = harness();
    click(&mut h, "Italic");
    assert!(style(&h).font.italic);
}
#[test]
fn reaches_home_underline() {
    let mut h = harness();
    click(&mut h, "Underline");
    assert_eq!(style(&h).font.underline, Underline::Single);
}
#[test]
fn reaches_home_align_left() {
    let mut h = harness();
    click(&mut h, "Align left");
    assert_eq!(style(&h).align.h, HAlign::Left);
}
#[test]
fn reaches_home_align_center() {
    let mut h = harness();
    click(&mut h, "Align centre");
    assert_eq!(style(&h).align.h, HAlign::Center);
}
#[test]
fn reaches_home_align_right() {
    let mut h = harness();
    click(&mut h, "Align right");
    assert_eq!(style(&h).align.h, HAlign::Right);
}
#[test]
fn reaches_home_wrap_text() {
    let mut h = harness();
    click(&mut h, "Wrap text");
    assert!(style(&h).align.wrap);
}
#[test]
fn reaches_home_fill_color() {
    let mut h = harness();
    // The split button's main part applies the last fill, light yellow until one is chosen.
    click(&mut h, "Fill colour");
    assert_eq!(style(&h).fill.fg, Color::Rgb(0xfff2cc));
}
#[test]
fn reaches_home_font_color() {
    let mut h = harness();
    // The split button's main part applies the last font colour, dark red until one is chosen.
    click(&mut h, "Font colour");
    assert_eq!(style(&h).font.color, Color::Rgb(0xc00000));
}
#[test]
fn reaches_home_font_name() {
    let mut h = harness();
    crate::support::choose(&mut h, &label("Font name"), "Arial");
    assert_eq!(style(&h).font.name, "Arial");
}
#[test]
fn reaches_home_font_size() {
    let mut h = harness();
    crate::support::choose(&mut h, &label("Font size"), "18");
    assert_eq!(style(&h).font.size, 18.0);
}
#[test]
fn reaches_home_borders() {
    let mut h = harness();
    click(&mut h, "Borders");
    assert_eq!(style(&h).borders.bottom.style, BorderStyle::Thin);
}
#[test]
fn reaches_home_currency() {
    let mut h = harness();
    click(&mut h, "Currency");
    assert_eq!(style(&h).num_fmt.as_str(), "#,##0\" ₫\"");
}
#[test]
fn reaches_home_percent() {
    let mut h = harness();
    click(&mut h, "Percent");
    assert_eq!(style(&h).num_fmt.as_str(), "0.00%");
}
#[test]
fn reaches_home_number_format() {
    let mut h = harness();
    crate::support::choose(&mut h, &label("Custom format"), "Tuỳ chỉnh...");
    field(&mut h, "Number format code", "0.000");
    assert_eq!(style(&h).num_fmt.as_str(), "0.000");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
    click(&mut h, "Undo");
    assert_ne!(style(&h).num_fmt.as_str(), "0.000");
}
#[test]
fn reaches_edit_format_painter() {
    let mut h = harness();
    click(&mut h, "Bold");
    h.key_press(egui::Key::ArrowRight);
    h.run();
    click(&mut h, "Copy formatting");
    field(&mut h, "Source cell", "A1");
    let doc = h.state().session().active_document().unwrap();
    let b = doc.content().as_any().downcast_ref::<Workbook>().unwrap();
    assert!(
        b.styles
            .get(b.sheets()[0].cells.get("B1".parse().unwrap()).style)
            .font
            .bold
    );
    assert_eq!(value_at(h.state(), "B1"), Value::Blank);
}
#[test]
fn reaches_home_clear_format() {
    let mut h = harness();
    click(&mut h, "Bold");
    crate::support::choose(&mut h, &label("Clear contents"), "Xoá định dạng");
    assert_eq!(style(&h), Style::default());
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
    click(&mut h, "Undo");
    assert!(style(&h).font.bold);
}
#[test]
fn reaches_home_fill_right() {
    let mut h = harness();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    crate::support::choose(&mut h, "Điền", "Điền sang phải (Ctrl+R)");
    assert_eq!(value_at(h.state(), "B1"), Value::Number(8.75));
    click(&mut h, "Undo");
    assert_eq!(value_at(h.state(), "B1"), Value::Blank);
}
#[test]
fn reaches_edit_find() {
    let mut h = crate::support::harness_over(crate::support::shell_with("B2", "Nguyễn Thị Tú"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run();
    field(&mut h, "Search text", "nguyễn");
    assert_eq!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .selection()
            .active_cell,
        "B2".parse().unwrap()
    );
    assert_eq!(value_at(h.state(), "B2"), Value::text("Nguyễn Thị Tú"));
}
#[test]
fn reaches_home_auto_sum() {
    let mut h = harness();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    click(&mut h, "Auto sum");
    assert_eq!(value_at(h.state(), "A2"), Value::Number(8.75));
    click(&mut h, "Undo");
    assert_eq!(value_at(h.state(), "A2"), Value::Blank);
}
#[test]
fn reaches_formula_insert_function() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Tab, &label("Formulas"))
        .click();
    h.run();
    click(&mut h, "Insert function");
    click(&mut h, "Function library");
    h.get_by_role_and_label(egui::Role::TextInput, &label("Search functions"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Search functions"))
        .type_text("SUM");
    h.run();
    click(&mut h, "SUM");
    field(&mut h, "Formula using the current locale", "SUM(1,5;2,5)");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(4.0));
}
#[test]
fn reaches_formula_recalculate() {
    let mut h = harness();
    crate::support::type_and_commit(&mut h, "=SUM(1;2)");
    h.get_by_role_and_label(egui::Role::Tab, &label("Formulas"))
        .click();
    h.run();
    click(&mut h, "Recalculate workbook");
    assert_eq!(value_at(h.state(), "A1"), Value::Number(3.0));
}
#[test]
fn reaches_formula_calculation_mode() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Tab, &label("Formulas"))
        .click();
    h.run();
    click(&mut h, "Calculation mode");
    h.get_by_role_and_label(egui::Role::ComboBox, &label("Calculation mode"))
        .click();
    h.run();
    click(&mut h, "Manual calculation");
    click(&mut h, "Apply");
    let doc = h.state().session().active_document().unwrap();
    assert!(
        doc.content()
            .as_any()
            .downcast_ref::<Workbook>()
            .unwrap()
            .manual_calculation
    );
}
#[test]
fn reaches_formula_define_name() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Tab, &label("Formulas"))
        .click();
    h.run();
    click(&mut h, "Defined names");
    field(&mut h, "Defined name", "DiemToan");
    let d = h.state().session().active_document().unwrap();
    assert_eq!(
        d.content()
            .as_any()
            .downcast_ref::<Workbook>()
            .unwrap()
            .names[0]
            .name,
        "DiemToan"
    );
    click(&mut h, "Defined names");
    click(&mut h, "DiemToan");
    field(&mut h, "Definition, blank for selected cells", "20");
    let d = h.state().session().active_document().unwrap();
    assert_eq!(
        d.content()
            .as_any()
            .downcast_ref::<Workbook>()
            .unwrap()
            .names[0]
            .formula,
        "20"
    );
}
#[test]
fn reaches_formula_delete_name() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Tab, &label("Formulas"))
        .click();
    h.run();
    click(&mut h, "Defined names");
    field(&mut h, "Defined name", "DiemToan");
    click(&mut h, "Delete defined name");
    click(&mut h, "DiemToan");
    click(&mut h, "Apply");
    let d = h.state().session().active_document().unwrap();
    assert!(
        d.content()
            .as_any()
            .downcast_ref::<Workbook>()
            .unwrap()
            .names
            .is_empty()
    );
    click(&mut h, "Undo");
    let d = h.state().session().active_document().unwrap();
    assert_eq!(
        d.content()
            .as_any()
            .downcast_ref::<Workbook>()
            .unwrap()
            .names
            .len(),
        1
    );
}
#[test]
fn reaches_home_decimal_increase() {
    let mut h = harness();
    click(&mut h, "More decimals");
    assert_eq!(style(&h).num_fmt.as_str(), "0.0");
}
#[test]
fn reaches_home_decimal_decrease() {
    let mut h = harness();
    click(&mut h, "More decimals");
    click(&mut h, "Fewer decimals");
    assert_eq!(style(&h).num_fmt.as_str(), "0");
}
#[test]
fn reaches_home_clear() {
    let mut h = harness();
    crate::support::choose(&mut h, &label("Clear contents"), "Xoá tất cả");
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
}
#[test]
fn reaches_home_fill_down() {
    let mut h = harness();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    crate::support::choose(&mut h, "Điền", "Điền xuống (Ctrl+D)");
    assert_eq!(value_at(h.state(), "A3"), Value::Number(8.75));
}
fn merged(h: &Harness<'static, Shell>, addr: &str) -> bool {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0]
        .merges
        .containing(addr.parse().unwrap())
        .is_some()
}
fn select_a1_b2(h: &mut Harness<'static, Shell>) {
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
}
#[test]
fn reaches_home_align_top() {
    let mut h = harness();
    click(&mut h, "Căn trên");
    assert_eq!(style(&h).align.v, VAlign::Top);
}
#[test]
fn reaches_home_align_middle() {
    let mut h = harness();
    click(&mut h, "Căn giữa dọc");
    assert_eq!(style(&h).align.v, VAlign::Center);
}
#[test]
fn reaches_home_align_bottom() {
    let mut h = harness();
    click(&mut h, "Căn dưới");
    assert_eq!(style(&h).align.v, VAlign::Bottom);
}
#[test]
fn reaches_home_merge_cells() {
    let mut h = harness();
    select_a1_b2(&mut h);
    h.get_by_label(&format!("{} options", label("Merge cells")))
        .click();
    h.run();
    // The popup item and the split-button's main area share the translated label "Gộp ô";
    // the popup item is the one drawn last.
    h.get_all_by_label("Gộp ô").last().unwrap().click();
    h.run();
    assert!(merged(&h, "A1"));
}
#[test]
fn reaches_home_merge_across() {
    let mut h = harness();
    select_a1_b2(&mut h);
    h.get_by_label(&format!("{} options", label("Merge cells")))
        .click();
    h.run();
    h.get_by_label("Gộp theo hàng").click();
    h.run();
    // Merge across merges each selected row into its own strip, so A1 and A2 are each
    // merged, but as two separate one-row areas rather than one block.
    assert!(merged(&h, "A1"));
    assert!(merged(&h, "A2"));
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    let sheet = &b.sheets()[0];
    assert_ne!(
        sheet.merges.containing("A1".parse().unwrap()),
        sheet.merges.containing("A2".parse().unwrap())
    );
}
#[test]
fn reaches_home_merge_center() {
    let mut h = harness();
    select_a1_b2(&mut h);
    click(&mut h, "Merge cells");
    assert!(merged(&h, "A1"));
    assert_eq!(style(&h).align.h, HAlign::Center);
}
#[test]
fn reaches_home_unmerge_cells() {
    let mut h = harness();
    select_a1_b2(&mut h);
    click(&mut h, "Merge cells");
    assert!(merged(&h, "A1"));
    h.get_by_label(&format!("{} options", label("Merge cells")))
        .click();
    h.run();
    h.get_by_label("Bỏ gộp ô").click();
    h.run();
    assert!(!merged(&h, "A1"));
}
#[test]
fn reaches_home_orientation() {
    let mut h = harness();
    h.get_by_label("Xoay chữ").click();
    h.run();
    h.get_by_label("Dọc lên (90°)").click();
    h.run();
    assert_eq!(style(&h).align.rotation, 90);
}
#[test]
fn reaches_home_conditional_format() {
    let mut h = harness();
    click(&mut h, "Conditional formatting");
    h.get_by_label("Thanh dữ liệu (Data Bar)").click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
}
#[test]
fn reaches_home_clear_rules() {
    let mut h = harness();
    click(&mut h, "Conditional formatting");
    h.get_by_label("Xoá quy tắc vùng chọn").click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
}
#[test]
fn reaches_home_format_as_table() {
    let mut h = harness();
    select_a1_b2(&mut h);
    click(&mut h, "Format table");
    h.get_by_label("Xanh dương (Medium 2)").click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
}
#[test]
fn reaches_home_cell_style() {
    let mut h = harness();
    h.get_by_label("Kiểu ô").click();
    h.run();
    h.get_by_label("Tốt (Good)").click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
}
#[test]
fn reaches_home_increase_font_size() {
    let mut h = harness();
    let before = style(&h).font.size;
    h.get_by_label("Tăng cỡ chữ").click();
    h.run();
    assert!(style(&h).font.size > before);
}
#[test]
fn reaches_home_decrease_font_size() {
    let mut h = harness();
    h.get_by_label("Tăng cỡ chữ").click();
    h.run();
    let bigger = style(&h).font.size;
    h.get_by_label("Giảm cỡ chữ").click();
    h.run();
    assert!(style(&h).font.size < bigger);
}
#[test]
fn reaches_home_strikethrough() {
    let mut h = harness();
    h.get_by_label("Gạch ngang").click();
    h.run();
    assert!(style(&h).font.strike);
}
#[test]
fn reaches_row_insert() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Button, "Chèn").click();
    h.run();
    h.get_by_label("Chèn hàng").click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
    assert_eq!(value_at(h.state(), "A2"), Value::Number(8.75));
}
#[test]
fn reaches_row_delete() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Button, "Xoá").click();
    h.run();
    h.get_by_label("Xoá hàng").click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
}
#[test]
fn reaches_column_insert() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Button, "Chèn").click();
    h.run();
    h.get_by_label("Chèn cột").click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
    assert_eq!(value_at(h.state(), "B1"), Value::Number(8.75));
}
#[test]
fn reaches_column_delete() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Button, "Xoá").click();
    h.run();
    h.get_by_label("Xoá cột").click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
}
fn ok(h: &Harness<'static, Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
#[test]
fn reaches_home_increase_indent() {
    let mut h = harness();
    let before = style(&h).align.indent;
    h.get_by_label(&label("Increase indent")).click();
    h.run();
    assert!(style(&h).align.indent > before);
}
#[test]
fn reaches_home_decrease_indent() {
    let mut h = harness();
    h.get_by_label(&label("Increase indent")).click();
    h.run();
    let before = style(&h).align.indent;
    h.get_by_label(&label("Decrease indent")).click();
    h.run();
    assert!(style(&h).align.indent < before);
}
#[test]
fn reaches_home_double_underline() {
    let mut h = harness();
    h.get_by_label(&label("Double underline")).click();
    h.run();
    assert_eq!(style(&h).font.underline, Underline::Double);
}
#[test]
fn reaches_home_shrink_to_fit() {
    let mut h = harness();
    assert!(!style(&h).align.shrink);
    h.get_by_label(&label("Shrink to fit")).click();
    h.run();
    assert!(style(&h).align.shrink);
}
#[test]
fn reaches_home_manage_rules() {
    let mut h = harness();
    // The rules window acts on a rule, so there has to be one to manage first.
    crate::support::choose(&mut h, &label("Conditional formatting"), "Trên trung bình");
    crate::support::choose(
        &mut h,
        &label("Conditional formatting"),
        &label("Manage rules"),
    );
    h.get_by_label("Quản lý quy tắc định dạng có điều kiện")
        .get_by_role_and_label(egui::Role::Button, "Xoá")
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_home_new_cell_style() {
    let mut h = harness();
    h.get_by_label("Kiểu ô").click();
    h.run();
    h.get_by_label(&label("New cell style")).click();
    h.run();
    let name_field = label("Cell style name");
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .type_text("Điểm cao");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
