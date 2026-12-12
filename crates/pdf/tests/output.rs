#![cfg(test)]
use vietcell_pdf::{Document, Error, Face, Page, Rect, measure};
fn sample(text: &str) -> Vec<u8> {
    let mut page = Page::new(595.28, 841.89).unwrap();
    page.fill_rect(
        Rect {
            x: 20.0,
            y: 20.0,
            width: 550.0,
            height: 60.0,
        },
        [240, 250, 245],
    )
    .unwrap();
    page.text([30.0, 55.0], 16.0, Face::Regular, text, [0, 0, 0], None)
        .unwrap();
    page.line([20.0, 80.0], [570.0, 80.0], 0.7, [0, 100, 70])
        .unwrap();
    let mut doc = Document::default();
    doc.add_page(page).unwrap();
    doc.write().unwrap()
}
#[test]
fn vietnamese_subsets_render_independently_without_host_fonts_and_are_deterministic() {
    let source = "Nguyễn Văn Minh: Trường Việt Ấ Ở ệ ỹ";
    let bytes = sample(source);
    assert_eq!(bytes, sample(source));
    assert!(
        bytes.len() < 150_000,
        "a small glyph subset must not embed both full font files"
    );
    let pdf = hayro::hayro_syntax::Pdf::new(bytes.clone()).unwrap();
    assert_eq!(pdf.pages().len(), 1);
    let bitmap = hayro::render(
        &pdf.pages()[0],
        &hayro::RenderCache::new(),
        &Default::default(),
        &Default::default(),
    );
    let pixels = bitmap.data_as_u8_slice();
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] < 100 && p[1] < 100 && p[2] < 100 && p[3] > 0)
            .count()
            > 400
    );
    // A bare renderer receives only the subset Type3 outlines: no installed-font lookup.
    let content = String::from_utf8_lossy(&bytes);
    assert!(content.contains("/Subtype /Type3"));
    assert!(content.contains("/ToUnicode"));
    let actual_text = source
        .encode_utf16()
        .map(|u| format!("{u:04X}"))
        .collect::<String>();
    assert!(content.contains(&format!("/ActualText <FEFF{actual_text}>")));
    if let Ok(path) = std::env::var("VIETCELL_PDF_FIXTURE") {
        std::fs::write(path, &bytes).unwrap();
    }
}
#[test]
fn combining_marks_use_shaping_and_metrics_include_their_rendered_height() {
    let plain = measure("Nguyen", 16.0, Face::Regular).unwrap();
    let marked = measure("Nguye\u{0302}\u{0303}n", 16.0, Face::Regular).unwrap();
    assert!(marked.ascent > plain.ascent);
    let bytes = sample("Nguye\u{0302}\u{0303}n");
    let pdf = hayro::hayro_syntax::Pdf::new(bytes).unwrap();
    assert_eq!(pdf.pages().len(), 1);
}
#[test]
fn malformed_geometry_missing_glyphs_and_budgets_fail_without_partial_bytes() {
    assert!(Page::new(f32::NAN, 100.0).is_err());
    let mut page = Page::new(100.0, 100.0).unwrap();
    assert_eq!(
        page.text(
            [0.0, 20.0],
            12.0,
            Face::Regular,
            "\u{10ffff}",
            [0, 0, 0],
            None
        ),
        Err(Error::MissingGlyph('\u{10ffff}'))
    );
    assert!(
        page.text(
            [0.0, 20.0],
            f32::INFINITY,
            Face::Regular,
            "a",
            [0, 0, 0],
            None
        )
        .is_err()
    );
    assert!(Document::default().write().is_err());
    let mut doc = Document::default();
    for _ in 0..vietcell_pdf::limits::MAX_PAGES {
        doc.add_page(page.clone()).unwrap();
    }
    assert_eq!(doc.add_page(page), Err(Error::Limit("1000 pages")));
}

#[test]
fn documented_pdf_limits_match_exporter_budgets() {
    use vietcell_pdf::limits::*;
    let docs = include_str!("../../../docs/pdf-export.md");
    for (name, value) in [
        ("MAX_PAGES", MAX_PAGES),
        ("MAX_OUTPUT_BYTES", MAX_OUTPUT_BYTES),
        ("MAX_TEXT_BYTES", MAX_TEXT_BYTES),
        ("MAX_OUTLINE_BYTES", MAX_OUTLINE_BYTES),
        ("MAX_SUBSET_BYTES", MAX_SUBSET_BYTES),
        ("MAX_SUBSET_GLYPHS", MAX_SUBSET_GLYPHS),
        ("MAX_PAGE_OPERATIONS", MAX_PAGE_OPERATIONS),
    ] {
        assert!(
            docs.contains(&format!("| {name} | {value} |")),
            "{name} documentation is stale"
        );
    }
}
