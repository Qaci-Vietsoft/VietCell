//! Menu parts of the scenarios of `fix-vietnamese-function-names` (RT-CALC-08), written by the
//! independent testing agent from the delta spec before the fix exists. The command parts are in
//! `crates/engine/tests/fix_vietnamese_function_names_scenarios.rs`.
//!
//! - "Danh sách Hàm Việt Nam lấy từ danh mục hàm" (menu Công thức → Hàm Việt Nam)
//! - "Chọn một hàm trong menu Hàm Việt Nam chèn đúng hàm đó"
//!
//! The menu entries are found by what they say (their accessible names), not by a guessed exact
//! label. The Insert Function dialog is the dialog of `formula.insertFunction`, whose formula field
//! is named "Formula using the current locale" and confirmed with "Apply".
use crate::support::{harness, value_at};
use egui::Key;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_core::value::Value;
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent};
use vietcell_ui::Shell;

const VN: [&str; 4] = ["VN.WORDS", "VN.NAME", "VN.LUNAR", "VN.SOLAR"];
const RETIRED: [&str; 5] = ["DOCSO", "BODAU", "TACHTEN", "TACHHO", "THUETNCN"];

fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}

fn wide() -> Harness<'static, Shell> {
    let mut h = harness();
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}

fn open_vn_menu(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Formulas"))
        .click();
    h.run();
    h.get_by_label("Hàm Việt Nam").click();
    h.run();
}

fn labels(h: &Harness<'static, Shell>) -> Vec<String> {
    h.query_all(egui_kittest::kittest::by())
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

fn has_vietnamese_letter(text: &str) -> bool {
    const LETTERS: &str = "ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ";
    text.to_lowercase().chars().any(|c| LETTERS.contains(c))
}

fn formula_field() -> String {
    label("Formula using the current locale")
}

/// Scenario: Danh sách Hàm Việt Nam lấy từ danh mục hàm (menu part)
#[test]
fn scenario_danh_sach_ham_viet_nam_lay_tu_danh_muc_ham_trong_menu() {
    let mut h = wide();
    open_vn_menu(&mut h);
    let all = labels(&h);

    for name in VN {
        let entry = all.iter().find(|l| l.contains(name));
        let Some(entry) = entry else {
            panic!("the menu must list {name}; labels seen: {all:?}");
        };
        assert!(
            has_vietnamese_letter(&entry.replacen(name, "", 1)),
            "{name} must be listed with a Vietnamese description: {entry:?}"
        );
    }
    for retired in RETIRED {
        let offered: Vec<&String> = all
            .iter()
            .filter(|l| l.to_uppercase().contains(retired))
            .collect();
        assert!(
            offered.is_empty(),
            "the menu must not offer {retired}: {offered:?}"
        );
    }
}

/// Scenario: Chọn một hàm trong menu Hàm Việt Nam chèn đúng hàm đó
#[test]
fn scenario_chon_mot_ham_trong_menu_ham_viet_nam_chen_dung_ham_do() {
    let mut h = wide();
    assert_eq!(
        crate::support::active_cell(h.state()).to_a1(),
        "A1",
        "A1 is the current cell"
    );
    open_vn_menu(&mut h);

    let entry = h
        .query_all(egui_kittest::kittest::by())
        .find(|node| {
            let n = node.accesskit_node();
            matches!(n.role(), egui::Role::Button | egui::Role::MenuItem)
                && n.label().is_some_and(|l| l.contains("VN.WORDS"))
        })
        .unwrap_or_else(|| panic!("the menu must offer VN.WORDS; labels: {:?}", labels(&h)));
    entry.click();
    h.run();

    let field = formula_field();
    let prefilled = h
        .query_by_role_and_label(egui::Role::TextInput, &field)
        .unwrap_or_else(|| {
            panic!(
                "the Insert Function dialog must open; labels: {:?}",
                labels(&h)
            )
        })
        .value()
        .unwrap_or_default();
    assert_eq!(
        prefilled.trim().trim_start_matches('='),
        "VN.WORDS()",
        "the formula field starts with VN.WORDS()"
    );

    // The person edits VN.WORDS() into VN.WORDS(1250000).
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    h.key_press(Key::End);
    h.run();
    h.key_press(Key::Backspace);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text("1250000)");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();

    let source = {
        let document = h.state().session().active_document().unwrap();
        let book: &Workbook = document.content().as_any().downcast_ref().unwrap();
        match &book.sheets()[0].cells.get("A1".parse().unwrap()).content {
            CellContent::Formula { source, .. } => source.clone(),
            other => panic!("A1 must hold a formula, holds {other:?}"),
        }
    };
    assert_eq!(source.trim_start_matches('='), "VN.WORDS(1250000)");
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::Text("Một triệu hai trăm năm mươi nghìn".into())
    );

    h.get_by_label("Hoàn tác").click();
    h.run();
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::Blank,
        "one undo empties A1"
    );
    let document = h.state().session().active_document().unwrap();
    let book: &Workbook = document.content().as_any().downcast_ref().unwrap();
    assert!(
        !matches!(
            book.sheets()[0].cells.get("A1".parse().unwrap()).content,
            CellContent::Formula { .. }
        ),
        "one undo removes the formula"
    );
}
