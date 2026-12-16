#![cfg(test)]
use vietcell_core::{addr::CellAddr, serial::DateSystem, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::{Catalogue, Locale};
use vietcell_model::{
    Workbook,
    print::{Orientation, PageOrder},
};
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run(&mut s, "data.setLocale", &[("locale", "vi-VN")]);
    run(&mut s, "file.new", &[]);
    s
}
fn run(s: &mut Session, id: &str, values: &[(&str, &str)]) {
    let spec = s.registry().find(id).unwrap().params;
    let params = ParamValues::from_text(spec, values.iter().copied()).unwrap();
    let outcome = s.execute(id, params);
    assert!(
        outcome.outcome.is_complete(),
        "{id}: {}",
        outcome.format(&Catalogue::vietnamese().unwrap()).text
    );
}
fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
        .unwrap()
}
fn put(s: &mut Session, at: &str, text: &str) {
    run(s, "cell.set", &[("cell", at), ("text", text)]);
}
fn layout(s: &Session) -> vietcell_engine::printing::Pagination {
    let b = book(s);
    let sh = b
        .sheet_named(&s.active_document().unwrap().selection().sheet)
        .unwrap();
    vietcell_engine::printing::paginate(b, sh, &s.locale().unwrap().locale, DateSystem::Y1900)
        .unwrap()
}
#[test]
fn locale_paper_defaults_per_sheet_settings_and_undo_are_real_commands() {
    let mut s = session();
    assert_eq!(book(&s).sheets()[0].print.paper, "A4");
    run(
        &mut s,
        "page.setup",
        &[("orientation", "landscape"), ("scale", "75")],
    );
    assert_eq!(
        book(&s).sheets()[0].print.orientation,
        Orientation::Landscape
    );
    run(&mut s, "sheet.add", &[("name", "Trang hai")]);
    assert_eq!(
        book(&s).sheets()[1].print.orientation,
        Orientation::Portrait
    );
    run(&mut s, "history.undo", &[]);
    run(&mut s, "history.undo", &[]);
    assert_eq!(book(&s).sheets()[0].print.scale_percent, 100);
    run(&mut s, "data.setLocale", &[("locale", "en-US")]);
    run(&mut s, "file.new", &[]);
    assert_eq!(book(&s).sheets()[0].print.paper, "Letter");
}
#[test]
fn titles_manual_breaks_multiple_areas_and_empty_areas_have_deterministic_ranges() {
    let mut s = session();
    for row in 1..=6 {
        put(&mut s, &format!("A{row}"), &format!("Học sinh {row}"));
    }
    run(
        &mut s,
        "page.setup",
        &[("titleRows", "1;1"), ("rowBreaks", "3;5")],
    );
    let a = layout(&s);
    let b = layout(&s);
    assert_eq!(a.pages, b.pages);
    assert_eq!(a.pages.len(), 3);
    for p in &a.pages {
        assert_eq!(p.rows.iter().filter(|l| l.index == 1).count(), 1);
    }
    run(&mut s, "page.setup", &[("scale", "50")]);
    assert_eq!(book(&s).sheets()[0].print.row_breaks, vec![3, 5]);
    assert!(layout(&s).pages.iter().all(|p| p.scale == 0.5));
    put(&mut s, "C1", "Nguyễn Du");
    run(
        &mut s,
        "page.setup",
        &[
            ("titleRows", ""),
            ("rowBreaks", ""),
            ("areas", "A1:A2;C1:C2"),
        ],
    );
    let p = layout(&s);
    assert_eq!(p.pages.len(), 2);
    assert_eq!(
        p.pages.iter().map(|p| p.area).collect::<Vec<_>>(),
        vec![0, 1]
    );
    run(&mut s, "page.setup", &[("areas", "Z9:Z10")]);
    assert!(layout(&s).pages.is_empty());
    assert!(
        !s.execute("print.preview", ParamValues::new())
            .outcome
            .is_complete()
    );
}
#[test]
fn fit_scale_is_reported_and_clamped_without_splitting_columns() {
    let mut s = session();
    put(&mut s, "A1", "Đầu");
    put(&mut s, "O1", "Cuối");
    run(&mut s, "page.setup", &[("fit", "1;0")]);
    let p = layout(&s);
    assert_eq!(p.pages.len(), 1);
    assert!(p.effective_scale < 100.0);
    put(&mut s, "XFD1", "Rộng");
    let p = layout(&s);
    assert!((p.effective_scale - 10.0).abs() < 0.001);
    assert!(!p.warnings.is_empty());
    assert!(
        p.pages
            .windows(2)
            .all(|w| w[0].columns.last().unwrap().index < w[1].columns.first().unwrap().index)
    );
}
#[test]
fn hidden_axes_and_wrapped_vietnamese_use_the_shared_rendered_measurements() {
    let mut s = session();
    put(&mut s, "A1", "Nguyễn Văn Minh Trường Việt Nam");
    put(&mut s, "A2", "Ẩn");
    put(&mut s, "B1", "Ẩn cột");
    run(&mut s, "home.wrapText", &[]);
    let mut b = book(&s).clone();
    let id = b.sheets()[0].id();
    let sh = b.sheet_mut(id).unwrap();
    sh.lines.rows.hide(2, vietcell_model::lines::Hidden::ByHand);
    sh.lines.cols.hide(2, vietcell_model::lines::Hidden::ByHand);
    let p = vietcell_engine::printing::paginate(
        &b,
        &b.sheets()[0],
        &Locale::vietnamese().unwrap(),
        DateSystem::Y1900,
    )
    .unwrap();
    assert!(
        p.pages
            .iter()
            .all(|p| p.rows.iter().all(|l| l.index != 2) && p.columns.iter().all(|l| l.index != 2))
    );
    assert!(p.pages[0].rows[0].size > 20.0);
}
#[test]
fn page_order_changes_sequence_and_export_preserves_workbook_and_existing_file_on_failure() {
    let mut s = session();
    put(&mut s, "A1", "Trường Nguyễn Du");
    put(&mut s, "C4", "8,75");
    run(
        &mut s,
        "page.setup",
        &[
            ("rowBreaks", "3"),
            ("columnBreaks", "2"),
            ("headerCenter", "&A"),
            ("footerRight", "Trang &P / &N"),
            ("firstPage", "5"),
        ],
    );
    let down = layout(&s);
    run(&mut s, "page.setup", &[("pageOrder", "across")]);
    let across = layout(&s);
    assert_eq!(
        book(&s).sheets()[0].print.page_order,
        PageOrder::OverThenDown
    );
    assert_ne!(down.pages[1].range, across.pages[1].range);
    let folder = std::env::temp_dir().join(format!("vietcell-print-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let target = folder.join("Báo cáo.pdf");
    let target_text = target.display().to_string();
    let before = book(&s).clone();
    run(&mut s, "file.exportPdf", &[("path", &target_text)]);
    let bytes = std::fs::read(&target).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.7"));
    assert_eq!(book(&s), &before);
    run(&mut s, "file.exportPdf", &[("path", &target_text)]);
    assert_eq!(bytes, std::fs::read(&target).unwrap());
    put(&mut s, "A1", "\u{10ffff}");
    let failed = s.execute(
        "file.exportPdf",
        ParamValues::new().with("path", ParamValue::Text(target_text.clone())),
    );
    assert!(!failed.outcome.is_complete());
    assert!(
        failed
            .format(&Catalogue::vietnamese().unwrap())
            .text
            .contains("A1")
    );
    assert_eq!(bytes, std::fs::read(&target).unwrap());
    let absent = folder.join("absent").join("bad.pdf");
    let failed = s.execute(
        "file.exportPdf",
        ParamValues::new().with("path", ParamValue::Text(absent.display().to_string())),
    );
    assert!(!failed.outcome.is_complete());
    assert!(
        !failed
            .format(&Catalogue::vietnamese().unwrap())
            .text
            .contains("10FFFF")
    );
    assert!(!std::fs::read_dir(&folder).unwrap().any(|e| {
        e.unwrap()
            .path()
            .extension()
            .is_some_and(|e| e == "probe" || e == "tmp")
    }));
    std::fs::remove_dir_all(folder).unwrap();
}
#[test]
fn invalid_page_settings_never_change_the_document() {
    let mut s = session();
    let before = book(&s).clone();
    for (key, value) in [
        ("scale", "0"),
        ("fit", "0;0"),
        ("margins", "NaN;1;1;1;1;1"),
        ("titleRows", "1;1000000"),
        ("paper", "Unknown"),
    ] {
        let spec = s.registry().find("page.setup").unwrap().params;
        let params = ParamValues::from_text(spec, [(key, value)]).unwrap();
        assert!(!s.execute("page.setup", params).outcome.is_complete());
        assert_eq!(book(&s), &before);
    }
    assert_eq!(
        book(&s).sheets()[0]
            .cells
            .get(CellAddr::parse_a1("A1").unwrap())
            .cached_value(),
        &Value::Blank
    );
}
#[derive(Debug, Default)]
struct Spooler {
    calls: std::sync::Mutex<Vec<(Vec<u8>, vietcell_engine::print_hook::PrintJob)>>,
    fail: bool,
}
impl vietcell_engine::print_hook::PrintService for Spooler {
    fn printers(&self) -> Result<Vec<vietcell_engine::print_hook::Printer>, String> {
        Ok(vec![vietcell_engine::print_hook::Printer {
            name: "Máy in ảo Việt".to_owned(),
            is_default: true,
        }])
    }
    fn submit(
        &self,
        pdf: &[u8],
        job: &vietcell_engine::print_hook::PrintJob,
    ) -> Result<String, String> {
        self.calls.lock().unwrap().push((pdf.to_vec(), job.clone()));
        if self.fail {
            Err("Máy in ngoại tuyến".to_owned())
        } else {
            Ok("test-job-1".to_owned())
        }
    }
}
#[test]
fn printer_commands_submit_the_identical_pdf_and_options_without_changing_the_workbook() {
    let spooler = std::sync::Arc::new(Spooler::default());
    let mut s = session().with_print_service(spooler.clone());
    put(&mut s, "A1", "Trường Nguyễn Du");
    run(
        &mut s,
        "page.setup",
        &[
            ("headerCenter", "&A"),
            ("footerRight", "&D - &P / &N"),
            ("firstPage", "5"),
        ],
    );
    run(&mut s, "print.printers", &[]);
    let dir = std::env::temp_dir().join(format!("vietcell-printer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("Báo cáo.pdf");
    let path = target.display().to_string();
    run(
        &mut s,
        "file.exportPdf",
        &[("path", &path), ("timestamp", "2026-12-12T19:30:00")],
    );
    let before = book(&s).clone();
    run(
        &mut s,
        "print.submit",
        &[
            ("printer", "Máy in ảo Việt"),
            ("copies", "2"),
            ("duplex", "long"),
            ("timestamp", "12/12/2026 19:30"),
        ],
    );
    let calls = spooler.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    let (pdf, job) = &calls[0];
    assert_eq!(pdf, &std::fs::read(target).unwrap());
    assert_eq!(job.printer.as_deref(), Some("Máy in ảo Việt"));
    assert_eq!(job.copies, 2);
    assert_eq!(job.duplex, vietcell_engine::print_hook::Duplex::LongEdge);
    assert_eq!(book(&s), &before);
    drop(calls);
    for copies in ["0", "1000", "NaN"] {
        let spec = s.registry().find("print.submit").unwrap().params;
        let p = ParamValues::from_text(spec, [("printer", ""), ("copies", copies)]).unwrap();
        assert!(!s.execute("print.submit", p).outcome.is_complete());
    }
    assert_eq!(spooler.calls.lock().unwrap().len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn missing_and_failed_printer_services_are_honest_non_success_outcomes() {
    let mut s = session();
    put(&mut s, "A1", "Nội dung giữ nguyên");
    let p = ParamValues::new().with("printer", ParamValue::Text(String::new()));
    assert!(!s.execute("print.submit", p.clone()).outcome.is_complete());
    let mut s = s.with_print_service(std::sync::Arc::new(Spooler {
        fail: true,
        ..Default::default()
    }));
    let before = book(&s).clone();
    let result = s.execute("print.submit", p);
    let text = result.format(&Catalogue::vietnamese().unwrap());
    assert!(!text.is_success);
    assert!(text.text.contains("Máy in ngoại tuyến"));
    assert_eq!(book(&s), &before);
}

#[test]
fn translated_presets_and_fields_honour_locale_page_numbers_and_explicit_time() {
    use vietcell_engine::printing::{Fields, header_sections, needs_timestamp, parse_timestamp};
    let mut s = session();
    put(&mut s, "A1", "Nguyễn Văn Minh");
    put(&mut s, "A3", "Trường Việt");
    run(
        &mut s,
        "page.setup",
        &[("preset", "date"), ("rowBreaks", "3"), ("firstPage", "5")],
    );
    let settings = &book(&s).sheets()[0].print;
    assert!(needs_timestamp(settings));
    assert_eq!(settings.header[0], "&A");
    assert_eq!(settings.footer[2], "&D");
    assert_ne!(
        Catalogue::vietnamese()
            .unwrap()
            .translate("Sheet name and date"),
        "Sheet name and date"
    );
    run(
        &mut s,
        "page.setup",
        &[
            ("headerLeft", "&d &t"),
            ("headerCenter", "&P / &N"),
            ("headerRight", "&F"),
            ("footerLeft", "&&D"),
        ],
    );
    let pages = layout(&s);
    let vi = Locale::vietnamese().unwrap();
    let en = Locale::english().unwrap();
    let date = parse_timestamp("31/12/2026 19:30", &vi).unwrap();
    assert_eq!(date, parse_timestamp("12/31/2026 19:30", &en).unwrap());
    assert_eq!(date, parse_timestamp("2026-12-31T19:30:00", &vi).unwrap());
    assert!(parse_timestamp("31/02/2026 19:30", &vi).is_err());
    let fields = Fields {
        timestamp: date,
        file_name: "Báo cáo.xlsx".to_owned(),
        path: String::new(),
    };
    for (index, page) in pages.pages.iter().enumerate() {
        let sections =
            header_sections(page, pages.pages.len(), &book(&s).sheets()[0], &vi, &fields).unwrap();
        assert!(sections.iter().any(|h| h.text == "31/12/2026 19:30"));
        assert!(
            sections
                .iter()
                .any(|h| h.text == format!("{} / 2", index + 5))
        );
        assert!(sections.iter().any(|h| h.text == "Báo cáo.xlsx"));
        assert!(sections.iter().any(|h| h.text == "&D"));
    }
    let english = header_sections(&pages.pages[0], 2, &book(&s).sheets()[0], &en, &fields).unwrap();
    assert!(english.iter().any(|h| h.text == "12/31/2026 07:30 PM"));
    run(
        &mut s,
        "page.setup",
        &[("preset", "none"), ("headerLeft", "&&D")],
    );
    assert!(!needs_timestamp(&book(&s).sheets()[0].print));
}

#[test]
fn long_vietnamese_header_sections_elide_inside_independent_slots() {
    use vietcell_engine::printing::{Fields, header_sections};
    let mut s = session();
    put(&mut s, "A1", "Điểm");
    let long = "Trường Nguyễn Du Việt Nam ".repeat(3);
    run(
        &mut s,
        "page.setup",
        &[
            ("headerLeft", &long),
            ("headerCenter", &long),
            ("headerRight", &long),
        ],
    );
    let pages = layout(&s);
    let page = &pages.pages[0];
    let sheet = &book(&s).sheets()[0];
    let sections = header_sections(
        page,
        1,
        sheet,
        &s.locale().unwrap().locale,
        &Fields::default(),
    )
    .unwrap();
    assert_eq!(sections.len(), 3);
    let left = sheet.print.margins[0] * 72.0;
    let right = sheet.print.margins[1] * 72.0;
    let slot = (page.width - left - right) / 3.0;
    for (index, h) in sections.iter().enumerate() {
        assert!(h.text.ends_with('…'));
        assert!(h.width <= slot - 6.0);
        assert!(h.x >= left + index as f32 * slot - 0.001);
        assert!(h.x + h.width <= left + (index + 1) as f32 * slot + 0.001);
    }
}

#[test]
fn printed_extras_keep_values_and_append_notes_with_references_after_content() {
    use vietcell_engine::printing::{self, Fields};
    let mut s = session();
    put(&mut s, "A1", "=1/0");
    assert!(!book(&s).sheets()[0].print.gridlines);
    let before = book(&s).sheets()[0]
        .cells
        .get("A1".parse().unwrap())
        .content
        .clone();
    run(
        &mut s,
        "insert.note",
        &[("text", "Nguyễn Văn Minh"), ("author", "Giáo viên")],
    );
    run(
        &mut s,
        "page.setup",
        &[
            ("notes", "end"),
            ("errors", "blank"),
            ("footerCenter", "&P / &N"),
            ("firstPage", "5"),
        ],
    );
    let p = layout(&s);
    assert_eq!(p.pages.len(), 2);
    assert!(!p.pages[0].notes_only);
    assert!(p.pages[1].notes_only);
    assert_eq!(p.pages[1].number, 6);
    assert_eq!(
        p.pages[1].notes[0].lines,
        vec!["A1: Giáo viên", "Nguyễn Văn Minh"]
    );
    assert_eq!(p.cells[&"A1".parse().unwrap()].lines, vec![""]);
    assert_eq!(
        book(&s).sheets()[0]
            .cells
            .get("A1".parse().unwrap())
            .content,
        before
    );
    let b = book(&s);
    let pdf = printing::render(
        &b.sheets()[0],
        b,
        &p,
        &s.locale().unwrap().locale,
        &Fields::default(),
    )
    .unwrap();
    assert_eq!(pdf.page_count(), p.pages.len());
    let bytes = pdf.write().unwrap();
    let content = String::from_utf8_lossy(&bytes);
    for text in ["A1: Giáo viên", "Nguyễn Văn Minh", "5 / 2", "6 / 2"] {
        let encoded = text
            .encode_utf16()
            .map(|v| format!("{v:04X}"))
            .collect::<String>();
        assert!(content.contains(&format!("/ActualText <FEFF{encoded}>")));
    }
    assert!(!content.contains("#DIV/0!"));
}

#[test]
fn note_only_sheets_and_long_notes_paginate_without_losing_text_or_references() {
    let mut s = session();
    let text = (1..=200)
        .map(|i| format!("Dòng {i}: Trường Việt"))
        .collect::<Vec<_>>()
        .join("\n");
    run(&mut s, "insert.note", &[("text", &text)]);
    run(&mut s, "page.setup", &[("notes", "end")]);
    let p = layout(&s);
    assert!(p.pages.len() >= 4);
    assert!(
        p.pages
            .iter()
            .all(|page| page.notes_only && page.notes[0].lines[0] == "A1")
    );
    let body = p
        .pages
        .iter()
        .flat_map(|page| &page.notes)
        .flat_map(|n| &n.lines)
        .filter(|line| line.starts_with("Dòng "))
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(body, text);
    run(&mut s, "page.setup", &[("areas", "B1:B2")]);
    assert!(layout(&s).pages.is_empty());
}

#[test]
fn shown_notes_respect_visibility_geometry_hidden_axes_and_report_clipping() {
    let mut s = session();
    put(&mut s, "A1", "Giá trị");
    run(
        &mut s,
        "insert.note",
        &[
            ("text", "Nội dung tiếng Việt ".repeat(50).as_str()),
            ("visible", "false"),
        ],
    );
    run(&mut s, "page.setup", &[("notes", "shown")]);
    assert!(layout(&s).pages[0].notes.is_empty());
    run(
        &mut s,
        "insert.note",
        &[
            ("text", "Nội dung tiếng Việt ".repeat(50).as_str()),
            ("visible", "true"),
            ("width", "128"),
            ("height", "80"),
        ],
    );
    let p = layout(&s);
    assert_eq!(p.pages[0].notes.len(), 1);
    assert!(p.pages[0].notes[0].frame);
    assert!(!p.warnings.is_empty());
    let mut b = book(&s).clone();
    let id = b.sheets()[0].id();
    b.sheet_mut(id)
        .unwrap()
        .lines
        .rows
        .hide(1, vietcell_model::lines::Hidden::ByHand);
    let p = vietcell_engine::printing::paginate(
        &b,
        &b.sheets()[0],
        &s.locale().unwrap().locale,
        DateSystem::Y1900,
    )
    .unwrap();
    assert!(p.pages.is_empty());
    let sh = b.sheet_mut(id).unwrap();
    sh.lines.rows = Default::default();
    sh.notes
        .get_mut(&"A1".parse().unwrap())
        .unwrap()
        .box_geometry
        .from
        .col = i32::MAX;
    assert!(
        vietcell_engine::printing::paginate(
            &b,
            &b.sheets()[0],
            &s.locale().unwrap().locale,
            DateSystem::Y1900
        )
        .is_err()
    );
}

#[test]
fn printing_documentation_agrees_with_minimum_scale_and_note_limits() {
    let docs = include_str!("../../../docs/printing.md");
    assert!(docs.contains(&format!(
        "minimum of **{} percent**",
        vietcell_core::print::MIN_PRINT_SCALE
    )));
    assert!(docs.replace(',', "").contains(&format!(
        "Limits are {} printed notes",
        vietcell_engine::printing::extras::MAX_PRINT_NOTES
    )));
    assert!(docs.contains(&format!(
        "{} MiB of note text",
        vietcell_engine::printing::extras::MAX_PRINT_NOTE_BYTES / (1024 * 1024)
    )));
}
#[test]
fn background_image_never_reaches_pagination_or_pdf_output() {
    let mut s = session();
    put(&mut s, "A1", "Trường Nguyễn Du");
    let layout_before = layout(&s);
    let dir = std::env::temp_dir().join(format!("vietcell-printbg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let img_path = dir.join("bg.png");
    std::fs::write(&img_path, [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]).unwrap();
    let pdf_before = dir.join("before.pdf");
    run(
        &mut s,
        "file.exportPdf",
        &[
            ("path", pdf_before.to_str().unwrap()),
            ("timestamp", "2026-12-12T19:30:00"),
        ],
    );
    let bytes_before = std::fs::read(&pdf_before).unwrap();

    run(
        &mut s,
        "page.setBackground",
        &[("path", img_path.to_str().unwrap())],
    );
    assert_eq!(
        book(&s).sheets()[0].background_image.as_deref(),
        Some(img_path.to_str().unwrap())
    );
    let layout_after = layout(&s);
    assert_eq!(
        format!("{layout_before:?}"),
        format!("{layout_after:?}"),
        "setting a background must not change pagination"
    );
    let pdf_after = dir.join("after.pdf");
    run(
        &mut s,
        "file.exportPdf",
        &[
            ("path", pdf_after.to_str().unwrap()),
            ("timestamp", "2026-12-12T19:30:00"),
        ],
    );
    let bytes_after = std::fs::read(&pdf_after).unwrap();
    assert_eq!(
        bytes_before, bytes_after,
        "a background image must produce byte-identical PDF output"
    );

    run(&mut s, "page.clearBackground", &[]);
    assert_eq!(book(&s).sheets()[0].background_image, None);
    std::fs::remove_dir_all(dir).unwrap();
}
