//! Original integration case across commands, XLSX, legacy CSV, clipboard and PDF.
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::{serial::DateSystem, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        for _ in 0..100 {
            let path = std::env::temp_dir().join(format!(
                "vietcell-file-workflow-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("cannot create workflow fixture: {e}"),
            }
        }
        panic!("cannot allocate a unique workflow fixture directory");
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        for name in ["Bảng điểm.xlsx", "Dữ liệu cũ.csv", "Bảng điểm.pdf"] {
            let _ = std::fs::remove_file(self.0.join(name));
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}
fn run(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let parameters = s.registry().find(id).unwrap().params;
    let outcome = s.execute(
        id,
        ParamValues::from_text(parameters, pairs.iter().copied()).unwrap(),
    );
    let catalogue = Catalogue::vietnamese().unwrap();
    let report = outcome.format(&catalogue);
    assert!(report.is_success, "{id}: {}", report.text);
    assert!(!report.text.is_empty());
    for warning in outcome.outcome.warnings() {
        assert!(
            report
                .warnings
                .iter()
                .any(|text| text.contains(catalogue.translate(warning.message))),
            "{id} dropped a warning: {warning:?}"
        );
    }
    outcome
}
fn file(s: &mut Session, command: &str, path: &Path, options: &[(&str, &str)]) -> CommandOutcome {
    let path = path.to_str().unwrap();
    let mut pairs = options.to_vec();
    pairs.push(("path", path));
    run(s, command, &pairs)
}
fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
        .unwrap()
}
fn value(s: &Session, address: &str) -> Value {
    let selection = s.active_document().unwrap().selection();
    book(s)
        .sheet_named(&selection.sheet)
        .unwrap()
        .cells
        .get(address.parse().unwrap())
        .cached_value()
        .clone()
}
/// Read the standard UTF-16 ActualText marked-content strings, independently of the writer's
/// shaping and glyph ids. This intentionally tests text extraction, not just a byte substring.
fn extracted_text(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .split("/ActualText <")
        .skip(1)
        .map(|part| {
            let hex = part.split_once('>').unwrap().0;
            let hex = hex.strip_prefix("FEFF").unwrap();
            let (units, remainder) = hex.as_bytes().as_chunks::<4>();
            assert!(remainder.is_empty());
            let units: Vec<_> = units
                .iter()
                .map(|hex| u16::from_str_radix(std::str::from_utf8(hex).unwrap(), 16).unwrap())
                .collect();
            String::from_utf16(&units).unwrap()
        })
        .collect()
}
#[test]
fn vietnamese_file_roundtrip_legacy_import_and_a4_pdf_preserve_extractable_text() {
    let dir = Directory::new();
    let xlsx = dir.0.join("Bảng điểm.xlsx");
    let csv = dir.0.join("Dữ liệu cũ.csv");
    let pdf = dir.0.join("Bảng điểm.pdf");
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run(&mut s, "data.setLocale", &[("locale", "vi-VN")]);
    run(&mut s, "file.new", &[]);
    run(
        &mut s,
        "sheet.rename",
        &[("sheet", "Trang 1"), ("name", "Bảng điểm")],
    );
    for (cell, text) in [
        ("A1", "Họ tên"),
        ("B1", "Điểm"),
        ("C1", "Mã số"),
        ("A2", "Thị Ánh"),
        ("B2", "9,5"),
        ("C2", "00001"),
    ] {
        run(&mut s, "cell.set", &[("cell", cell), ("text", text)]);
    }
    file(&mut s, "file.saveAs", &xlsx, &[]);
    let original = std::fs::read(&xlsx).unwrap();
    run(&mut s, "document.close", &[]);
    let reopened = file(&mut s, "file.open", &xlsx, &[]);
    assert!(
        reopened
            .outcome
            .warnings()
            .iter()
            .any(|w| w.message == "XLSX workbook form: Transitional")
    );
    assert_eq!(value(&s, "A2"), Value::text("Thị Ánh"));
    let target = s.active_id();
    // Independent synthetic TCVN3 bytes: the legacy table's U+0169 is byte F2.
    let legacy = b"V\xf2 Huy;8,75;00123\r\n";
    std::fs::write(&csv, legacy).unwrap();
    let imported = file(
        &mut s,
        "file.open",
        &csv,
        &[
            ("encoding", "tcvn3"),
            ("delimiter", "semicolon"),
            ("columnTypes", "3:text"),
        ],
    );
    assert!(imported.outcome.warnings().iter().any(
        |w| w.message == "Text encoding chosen" && w.about.as_ref().unwrap().contains("TCVN3")
    ));
    assert_eq!(value(&s, "A1"), Value::text("Vũ Huy"));
    assert_eq!(value(&s, "B1"), Value::Number(8.75));
    assert_eq!(value(&s, "C1"), Value::text("00123"));
    // Transfer the typed import into the original workbook through public clipboard commands.
    run(
        &mut s,
        "selection.set",
        &[("cell", "A1"), ("range", "A1:C1")],
    );
    run(&mut s, "edit.copy", &[]);
    let count = s.documents().count();
    file(&mut s, "file.open", &xlsx, &[]);
    assert_eq!(s.active_id(), target);
    assert_eq!(s.documents().count(), count);
    run(&mut s, "selection.set", &[("cell", "A3")]);
    run(&mut s, "edit.paste", &[("useInternal", "true")]);
    assert_eq!(value(&s, "A3"), Value::text("Vũ Huy"));
    assert_eq!(value(&s, "C3"), Value::text("00123"));
    run(&mut s, "cell.set", &[("cell", "A4"), ("text", "Tổng")]);
    run(
        &mut s,
        "cell.set",
        &[("cell", "B4"), ("text", "=SUM(B2;B3)")],
    );
    assert_eq!(value(&s, "B4"), Value::Number(18.25));
    run(
        &mut s,
        "page.setup",
        &[("paper", "A4"), ("areas", "A1:C4"), ("headerCenter", "&A")],
    );
    let sheet = book(&s).sheet_named("Bảng điểm").unwrap();
    assert_eq!(sheet.print.paper, "A4");
    let layout = vietcell_engine::printing::paginate(
        book(&s),
        sheet,
        &s.locale().unwrap().locale,
        DateSystem::Y1900,
    )
    .unwrap();
    assert_eq!(layout.pages.len(), 1);
    let page = layout.pages.first().unwrap();
    assert!((page.width - 595.28).abs() < 0.1);
    assert!((page.height - 841.89).abs() < 0.1);
    let preview = run(&mut s, "print.preview", &[]);
    let history = s.active_document().unwrap().history().undo_len();
    let exported = file(&mut s, "file.exportPdf", &pdf, &[]);
    assert_eq!(preview.outcome.warnings(), exported.outcome.warnings());
    let cmd::Outcome::DoneWithContext { arguments, .. } = &exported.outcome else {
        panic!("missing PDF report");
    };
    assert_eq!(
        arguments.iter().find(|(key, _)| *key == "count").unwrap().1,
        "1"
    );
    let bytes = std::fs::read(&pdf).unwrap();
    let text = extracted_text(&bytes);
    for expected in [
        "Bảng điểm",
        "Họ tên",
        "Điểm",
        "Mã số",
        "Thị Ánh",
        "Vũ Huy",
        "00123",
        "8,75",
        "18,25",
        "Tổng",
    ] {
        assert!(
            text.iter().any(|actual| actual == expected),
            "missing extracted text {expected:?}: {text:?}"
        );
    }
    file(&mut s, "file.exportPdf", &pdf, &[]);
    assert_eq!(std::fs::read(&pdf).unwrap(), bytes);
    assert_eq!(std::fs::read(&csv).unwrap(), legacy);
    assert_eq!(std::fs::read(&xlsx).unwrap(), original);
    assert!(s.active_document().unwrap().is_modified());
    assert_eq!(s.active_document().unwrap().history().undo_len(), history);
    assert_eq!(
        s.active_document().unwrap().file().unwrap().path.as_ref(),
        Some(&xlsx)
    );
}
