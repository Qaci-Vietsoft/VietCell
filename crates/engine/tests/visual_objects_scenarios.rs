#![cfg(test)]
//! Independent QA scenario tests for `add-pictures-shapes-and-textboxes`.
//!
//! Covers `model/visual-objects` and the command-layer portions of `ui/grid-view`
//! via `Session::execute`.

use std::sync::atomic::{AtomicU64, Ordering};
use vietcell_core::{addr::CellAddr, serial::DateSystem};
use vietcell_engine::cmd::visual_objects::{VisualObject, objects_for_sheet};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Minimal valid 1x1 transparent PNG.
const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    }
}

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(r) => r,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    let open = s.execute("file.new", ParamValues::new());
    assert!(
        open.outcome.is_complete(),
        "file.new must succeed: {open:?}"
    );
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let o = s.execute(id, params);
    assert!(
        o.outcome.is_complete(),
        "{id} must succeed: {}",
        o.format(&vi_catalogue()).text
    );
    o
}

fn select(s: &mut Session, address: &str) {
    run_ok(
        s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(address))),
    );
}

fn put(s: &mut Session, address: &str, text: &str) {
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

fn snapshot(s: &Session) -> std::sync::Arc<dyn vietcell_engine::session::content::Content> {
    match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    }
}

fn chips(s: &Session) -> Vec<VisualObject> {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    };
    let sheet_name = match book.sheets().first() {
        Some(sheet) => sheet.name().to_owned(),
        None => unreachable!("workbook must have at least one sheet"),
    };
    objects_for_sheet(book, &sheet_name)
        .into_iter()
        .filter(|o| o.kind == "smartChip")
        .collect()
}

fn write_temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "vietcell-vis-{}-{}-{name}",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    if let Err(e) = std::fs::write(&path, bytes) {
        unreachable!("must write temp fixture {}: {e}", path.display());
    }
    path
}

/// Scenario: Insert a PNG at a cell
#[test]
fn scenario_insert_a_png_at_a_cell() {
    let mut s = session();
    select(&mut s, "B2");
    let logo_path = write_temp_file("logo.png", TINY_PNG);

    let before = snapshot(&s);
    let undo_before = undo_len(&s);

    let out = run_ok(
        &mut s,
        "object.insertImage",
        ParamValues::new().with("path", ParamValue::Text(logo_path.display().to_string())),
    );
    let _ = std::fs::remove_file(&logo_path);
    assert!(out.outcome.is_complete());
    assert_eq!(undo_len(&s), undo_before + 1);
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!before.same_content(current));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(after_undo));
}

/// Scenario: File with image extension but wrong content is rejected
#[test]
fn scenario_file_with_image_extension_but_wrong_content_is_rejected() {
    let mut s = session();
    select(&mut s, "B2");
    let fake_path = write_temp_file("anh.png", b"Day la van ban thuan, khong phai anh");
    let before = snapshot(&s);

    let out = s.execute(
        "object.insertImage",
        ParamValues::new().with("path", ParamValue::Text(fake_path.display().to_string())),
    );
    let _ = std::fs::remove_file(&fake_path);
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "object.insertImage must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Tệp không phải ảnh hợp lệ (PNG, JPEG hoặc GIF)"),
        "unexpected error text: {}",
        formatted.text
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Oversized image exceeds the declared limit
#[test]
fn scenario_oversized_image_exceeds_the_declared_limit() {
    let mut s = session();
    select(&mut s, "B2");
    let mut oversized = Vec::with_capacity(25 * 1024 * 1024);
    oversized.extend_from_slice(TINY_PNG);
    oversized.resize(25 * 1024 * 1024, 0);
    let big_path = write_temp_file("huge.png", &oversized);
    let before = snapshot(&s);

    let out = s.execute(
        "object.insertImage",
        ParamValues::new().with("path", ParamValue::Text(big_path.display().to_string())),
    );
    let _ = std::fs::remove_file(&big_path);
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "oversized image must fail with limit error, not diagnostic: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        !formatted.text.trim().is_empty(),
        "expected Vietnamese size-limit error"
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Insert a text box with Vietnamese text
#[test]
fn scenario_insert_a_text_box_with_vietnamese_text() {
    let mut s = session();
    select(&mut s, "D4");
    let before = snapshot(&s);

    run_ok(
        &mut s,
        "object.insertTextBox",
        ParamValues::new().with("text", ParamValue::Text("Ghi chú quan trọng".into())),
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!before.same_content(current));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(after_undo));
}

/// Scenario: Unknown shape kind is refused
#[test]
fn scenario_unknown_shape_kind_is_refused() {
    let mut s = session();
    select(&mut s, "B2");
    let before = snapshot(&s);

    let out = s.execute(
        "object.insertShape",
        ParamValues::new().with("kind", ParamValue::Text("ngôi sao 99 cánh".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "object.insertShape must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(!formatted.text.trim().is_empty());
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Move and resize then undo (plus delete and undo)
#[test]
fn scenario_move_and_resize_then_undo() {
    let mut s = session();
    select(&mut s, "B2");
    run_ok(
        &mut s,
        "object.insertShape",
        ParamValues::new()
            .with("kind", ParamValue::Text("rectangle".into()))
            .with("width", ParamValue::Number(100.0))
            .with("height", ParamValue::Number(50.0)),
    );
    let after_insert = snapshot(&s);

    run_ok(
        &mut s,
        "object.update",
        ParamValues::new()
            .with("id", ParamValue::Text("shape1".into()))
            .with("width", ParamValue::Number(200.0))
            .with("height", ParamValue::Number(80.0)),
    );
    let after_resize = snapshot(&s);
    assert!(!after_insert.same_content(after_resize.as_ref()));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        after_insert.same_content(after_undo),
        "undo after object.update must restore 100x50 geometry"
    );

    run_ok(
        &mut s,
        "object.delete",
        ParamValues::new().with("id", ParamValue::Text("shape1".into())),
    );
    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_delete_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(after_insert.same_content(after_delete_undo));
}

/// Scenario: Update a missing object
#[test]
fn scenario_update_a_missing_object() {
    let mut s = session();
    let undo_before = undo_len(&s);

    let out = s.execute(
        "object.update",
        ParamValues::new()
            .with("id", ParamValue::Text("obj9".into()))
            .with("width", ParamValue::Number(120.0)),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "object.update must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Không tìm thấy đối tượng"),
        "unexpected error text: {}",
        formatted.text
    );
    assert_eq!(undo_len(&s), undo_before);
}

/// Scenario: Footer with page number field
#[test]
fn scenario_footer_with_page_number_field() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.rename",
        ParamValues::new()
            .with("sheet", ParamValue::Text("Trang 1".into()))
            .with("name", ParamValue::Text("Báo cáo".into())),
    );
    for row in 1..=250 {
        put(&mut s, &format!("A{row}"), &format!("Dòng {row}"));
    }

    let before_hf = snapshot(&s);
    run_ok(
        &mut s,
        "page.setHeaderFooter",
        ParamValues::new().with(
            "footerCenter",
            ParamValue::Text("Trang &[Trang]/&[Tổng]".into()),
        ),
    );

    let doc = match s.active_document() {
        Some(d) => d,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(b) => b,
        None => unreachable!("workbook"),
    };
    let sheet = match book.sheet_named("Báo cáo") {
        Some(sh) => sh,
        None => unreachable!("sheet Báo cáo must exist"),
    };
    let locale = match s.locale() {
        Some(l) => &l.locale,
        None => unreachable!("locale must exist"),
    };
    let pagination =
        match vietcell_engine::printing::paginate(book, sheet, locale, DateSystem::Y1900) {
            Ok(p) => p,
            Err(e) => unreachable!("paginate must succeed: {e}"),
        };
    assert!(
        pagination.pages.len() >= 2,
        "fixture must span multiple pages"
    );

    let temp_path = std::env::temp_dir().join(format!(
        "vietcell-hf-roundtrip-{}-{}.xlsx",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    run_ok(
        &mut s,
        "file.saveAs",
        ParamValues::new().with("path", ParamValue::Text(temp_path.display().to_string())),
    );

    let mut reopened = session();
    run_ok(
        &mut reopened,
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(temp_path.display().to_string())),
    );
    let _ = std::fs::remove_file(&temp_path);

    let reopened_content = match reopened.active_document() {
        Some(d) => d.content(),
        None => unreachable!("reopened document must exist"),
    };
    assert!(
        !before_hf.same_content(reopened_content),
        "header/footer configuration must survive XLSX round-trip"
    );
}

/// Scenario: Unknown field code is rejected
#[test]
fn scenario_unknown_header_footer_field_code_is_rejected() {
    let mut s = session();
    run_ok(
        &mut s,
        "page.setHeaderFooter",
        ParamValues::new().with("headerLeft", ParamValue::Text("&[Tên trang]".into())),
    );
    let before = snapshot(&s);

    let out = s.execute(
        "page.setHeaderFooter",
        ParamValues::new().with("headerCenter", ParamValue::Text("&[Khong co]".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "page.setHeaderFooter must reject unknown field code cleanly: {:?}",
        out.diagnostic
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Insert a linear equation
#[test]
fn scenario_insert_a_linear_equation() {
    let mut s = session();
    select(&mut s, "F2");
    let before = snapshot(&s);

    run_ok(
        &mut s,
        "insert.equation",
        ParamValues::new().with("text", ParamValue::Text("x = (-b ± √(b²-4ac)) / 2a".into())),
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!before.same_content(current));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(after_undo));
}

/// Scenario: Empty equation is rejected
#[test]
fn scenario_empty_equation_is_rejected() {
    let mut s = session();
    select(&mut s, "F2");
    let before = snapshot(&s);

    let out = s.execute(
        "insert.equation",
        ParamValues::new().with("text", ParamValue::Text(String::new())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "insert.equation must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Phương trình không được để trống"),
        "unexpected error text: {}",
        formatted.text
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Dragging an image updates its anchor (engine `object.update` anchor & alt text contract)
#[test]
fn scenario_object_update_anchor_and_alt_text_undoable() {
    let mut s = session();
    select(&mut s, "B2");
    let logo_path = write_temp_file("drag.png", TINY_PNG);
    run_ok(
        &mut s,
        "object.insertImage",
        ParamValues::new().with("path", ParamValue::Text(logo_path.display().to_string())),
    );
    let _ = std::fs::remove_file(&logo_path);
    let at_b2 = snapshot(&s);

    run_ok(
        &mut s,
        "object.update",
        ParamValues::new()
            .with("id", ParamValue::Text("img1".into()))
            .with("anchor", ParamValue::Cell(cell("E5")))
            .with("altText", ParamValue::Text("Logo công ty".into())),
    );
    let at_e5 = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!at_b2.same_content(at_e5));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(at_b2.same_content(after_undo));
}

/// Scenario: A smart chip of each supported kind can be inserted
#[test]
fn scenario_insert_smart_chip_of_each_supported_kind() {
    for kind in ["person", "file", "date", "place", "stock", "currency"] {
        let mut s = session();
        select(&mut s, "B2");
        let label = format!("Nhãn {kind}");
        run_ok(
            &mut s,
            "object.insertSmartChip",
            ParamValues::new()
                .with("kind", ParamValue::Text(kind.into()))
                .with("label", ParamValue::Text(label.clone())),
        );
        let found = chips(&s);
        assert_eq!(found.len(), 1, "exactly one chip must be stored for {kind}");
        let chip = &found[0];
        assert_eq!(chip.subtype, kind, "chip must carry its requested kind");
        assert_eq!(chip.text, label, "chip must carry its requested label");
    }
}

/// Scenario: An unsupported chip kind is rejected
#[test]
fn scenario_unsupported_chip_kind_is_rejected() {
    let mut s = session();
    select(&mut s, "B2");
    let out = s.execute(
        "object.insertSmartChip",
        ParamValues::new()
            .with("kind", ParamValue::Text("planet".into()))
            .with("label", ParamValue::Text("Sao Hỏa".into())),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("không được hỗ trợ"),
        "unexpected error text: {}",
        formatted.text
    );
    assert!(chips(&s).is_empty(), "no chip must be added");
}

/// Scenario: An empty label is rejected
#[test]
fn scenario_empty_chip_label_is_rejected() {
    let mut s = session();
    select(&mut s, "B2");
    let out = s.execute(
        "object.insertSmartChip",
        ParamValues::new()
            .with("kind", ParamValue::Text("person".into()))
            .with("label", ParamValue::Text("   ".into())),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("không được để trống"),
        "unexpected error text: {}",
        formatted.text
    );
    assert!(chips(&s).is_empty(), "no chip must be added");
}
