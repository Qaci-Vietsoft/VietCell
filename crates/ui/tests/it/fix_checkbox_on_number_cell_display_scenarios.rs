//! Grid parts of the scenarios of `fix-checkbox-on-number-cell-display` (RT-EDIT-14), written by
//! the independent testing agent from the delta spec before the fix exists. The export parts are
//! in `crates/engine/tests/fix_checkbox_on_number_cell_display_scenarios.rs`.
//!
//! - "Ô chọn giữ TRUE/FALSE không đổi cách hiển thị" (grid and screen-reader part)
//! - "Lưới hiện số thay cho hộp kiểm trên ô chọn có số"
//!
//! What a screen reader is told is read from the accessibility tree. Whether the grid shows `10`
//! in A1 is read from the text shapes the frame drew inside A1's rectangle. How the check box
//! looks is not checked here; it is listed for a human reviewer.
use crate::support::harness_over;
use egui::accesskit::Toggled;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_ui::Shell;

fn run_ok(s: &mut Session, id: &str, pairs: &[(&str, &str)]) {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| panic!("command `{id}` must be registered"));
    let params = ParamValues::from_text(spec.params, pairs.iter().map(|(k, v)| (*k, *v)))
        .unwrap_or_else(|e| panic!("parameters for `{id}` must be accepted: {e}"));
    let r = s.execute(id, params);
    assert!(
        r.outcome.is_complete(),
        "{id} {pairs:?} must succeed: {r:?}"
    );
}

/// A harness over a workbook prepared through the command layer.
fn harness_after(prepare: impl FnOnce(&mut Session)) -> Harness<'static, Shell> {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run_ok(&mut s, "file.new", &[]);
    prepare(&mut s);
    // Move the selection away so the cells under test are drawn as ordinary, unselected cells.
    run_ok(&mut s, "selection.set", &[("cell", "E8"), ("range", "E8")]);
    let shell = Shell::from_session(s, Catalogue::vietnamese().unwrap());
    let mut h = harness_over(shell);
    h.run();
    h
}

fn checkbox(s: &mut Session, range: &str) {
    let first = range.split(':').next().unwrap();
    run_ok(s, "selection.set", &[("cell", first), ("range", range)]);
    run_ok(s, "insert.checkbox", &[]);
}

/// Every text the last frame drew, with the rectangle it occupies.
fn drawn_texts(h: &Harness<'static, Shell>) -> Vec<(String, egui::Rect)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(text) => {
                let rect = text.galley.rect.translate(text.pos.to_vec2());
                out.push((text.galley.text().to_owned(), rect));
            }
            egui::Shape::Vec(shapes) => {
                for inner in shapes {
                    walk(inner, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Whether any accessibility node of role check box names `cell`.
fn checkbox_nodes_naming(h: &Harness<'static, Shell>, cell: &str) -> Vec<String> {
    h.query_all(egui_kittest::kittest::by())
        .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::CheckBox)
        .filter_map(|node| node.accesskit_node().label())
        .filter(|label| {
            label
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|t| t == cell)
        })
        .collect()
}

/// Scenario: Ô chọn giữ TRUE/FALSE không đổi cách hiển thị (grid and screen-reader part)
///
/// Expected to pass before the fix as well: it guards that a TRUE checkbox stays a checked box.
#[test]
fn scenario_o_chon_giu_true_false_khong_doi_cach_hien_thi_tren_luoi() {
    let h = harness_after(|s| {
        checkbox(s, "C1");
        run_ok(s, "cell.toggleCheckbox", &[("cell", "C1")]);
    });
    let node = h.get_by_role_and_label(egui::Role::CheckBox, "Ô chọn C1");
    assert_eq!(
        node.accesskit_node().toggled(),
        Some(Toggled::True),
        "a screen reader is told C1 is checked"
    );
}

/// Scenario: Lưới hiện số thay cho hộp kiểm trên ô chọn có số
#[test]
fn scenario_luoi_hien_so_thay_cho_hop_kiem_tren_o_chon_co_so() {
    let h = harness_after(|s| {
        run_ok(s, "cell.set", &[("cell", "A1"), ("text", "10")]);
        checkbox(s, "A1");
    });

    let announced = checkbox_nodes_naming(&h, "A1");
    assert!(
        announced.is_empty(),
        "A1 holds 10, so it must not be announced as a checkbox: {announced:?}"
    );

    let cell = h
        .query_by_role_and_label(egui::Role::Cell, "Ô A1")
        .unwrap_or_else(|| panic!("A1 must be exposed as an ordinary cell, not a checkbox"));
    let rect = cell.rect();
    let inside: Vec<String> = drawn_texts(&h)
        .into_iter()
        .filter(|(_, r)| rect.contains(r.center()))
        .map(|(t, _)| t)
        .collect();
    assert!(
        inside.iter().any(|t| t == "10"),
        "the grid must draw `10` inside A1, drew {inside:?}"
    );
}
