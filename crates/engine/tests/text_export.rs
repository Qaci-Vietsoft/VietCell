#![cfg(test)]
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use vietcell_core::{
    addr::CellAddr,
    style::{NumFmt, Style},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_io::{
    FileCell, FileNote,
    text::{self, Encoding, TextOptions},
};
use vietcell_model::Workbook;
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-text-export-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    s
}
fn path(path: &Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(path.display().to_string()))
}
fn set(s: &mut Session, cell: &str, text: &str) {
    let r = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell.parse().unwrap()))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
}
fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}
fn read_cell(bytes: &[u8], encoding: Encoding, address: &str) -> Value {
    let read = text::read(
        bytes,
        &TextOptions {
            encoding,
            delimiter: Some(b';'),
            all_text: true,
            ..Default::default()
        },
    )
    .unwrap();
    read.0
        .workbook
        .sheets
        .first()
        .unwrap()
        .cells
        .iter()
        .find(|c| c.address == address.parse::<CellAddr>().unwrap())
        .map_or(Value::Blank, |c| c.value.clone())
}
#[test]
fn csv_export_defaults_report_utf8_semicolon_and_preserve_the_session() {
    let dir = Directory::new();
    let target = dir.0.join("default.csv");
    let mut s = session();
    let source = "Nguyễn Thị Ánh; một,\"hai\"\r\nba";
    set(&mut s, "A1", source);
    set(&mut s, "B1", "8,75");
    let doc = s.active_document().unwrap();
    let before = doc.content_snapshot();
    let history = doc.history().undo_len();
    let selection = doc.selection().clone();
    let result = s.execute("file.exportCsv", path(&target));
    let formatted = result.format(&Catalogue::vietnamese().unwrap());
    assert!(formatted.is_success, "{result:?}");
    assert_eq!(formatted.exit_code, 0);
    assert!(formatted.text.contains("utf8"));
    assert!(formatted.text.contains(";"));
    assert!(formatted.text.contains("BOM 0"));
    let bytes = std::fs::read(&target).unwrap();
    assert!(!bytes.starts_with(&[0xef, 0xbb, 0xbf]));
    assert_eq!(read_cell(&bytes, Encoding::Auto, "A1"), Value::text(source));
    assert_eq!(read_cell(&bytes, Encoding::Auto, "B1"), Value::text("8,75"));
    let doc = s.active_document().unwrap();
    assert!(Arc::ptr_eq(&before, &doc.content_snapshot()));
    assert_eq!(doc.selection(), &selection);
    assert_eq!(doc.history().undo_len(), history);
    assert!(doc.file().is_none());
    assert!(doc.is_modified());
    assert!(
        result.outcome.warnings().is_empty(),
        "plain values should have no loss report"
    );
}
#[test]
fn csv_export_six_encodings_and_unicode_boms_reopen_through_file_open() {
    let dir = Directory::new();
    let target = dir.0.join("roundtrip.csv");
    let mut s = session();
    let source = "TIẾNG VIỆT: Nguyễn Thị Ánh, \"một;hai\"\r\nba";
    for (key, encoding) in [
        ("utf8", Encoding::Utf8),
        ("utf16le", Encoding::Utf16Le),
        ("utf16be", Encoding::Utf16Be),
        ("windows1258", Encoding::Windows1258),
        ("tcvn3", Encoding::Tcvn3),
        ("vni", Encoding::Vni),
    ] {
        for bom in [false, true] {
            if bom
                && matches!(
                    encoding,
                    Encoding::Windows1258 | Encoding::Tcvn3 | Encoding::Vni
                )
            {
                continue;
            }
            set(&mut s, "A1", source);
            set(&mut s, "B1", "001234567890123456789");
            let result = s.execute(
                "file.exportCsv",
                path(&target)
                    .with("encoding", ParamValue::Choice(key.into()))
                    .with("bom", ParamValue::Logical(bom)),
            );
            assert!(result.outcome.is_complete(), "{key} {result:?}");
            let bytes = std::fs::read(&target).unwrap();
            assert_eq!(
                read_cell(&bytes, encoding, "A1"),
                Value::text(source),
                "{key}"
            );
            assert!(cmd::file::needs_text_preview(&target).unwrap(), "{key}");
            let mut reopened = session();
            let result = reopened.execute(
                "file.open",
                path(&target)
                    .with("encoding", ParamValue::Choice(key.into()))
                    .with("allText", ParamValue::Logical(true)),
            );
            assert!(result.outcome.is_complete(), "{key} {result:?}");
            assert_eq!(
                book(&reopened)
                    .sheets()
                    .first()
                    .unwrap()
                    .cells
                    .get("A1".parse().unwrap())
                    .cached_value(),
                &Value::text(source)
            );
            if matches!(encoding, Encoding::Utf16Le | Encoding::Utf16Be) {
                assert_eq!(text::detect_encoding(&bytes).unwrap().encoding, encoding);
            }
            assert_eq!(
                result.format(&Catalogue::vietnamese().unwrap()).exit_code,
                0
            );
        }
    }
}
#[test]
fn csv_export_refuses_each_unrepresentable_cell_without_replacing_existing_file() {
    let dir = Directory::new();
    let target = dir.0.join("existing.csv");
    let mut s = session();
    set(&mut s, "A1", "emoji 😀");
    set(&mut s, "C2", "漢字");
    set(&mut s, "B1", "bad\0value");
    std::fs::write(&target, b"original").unwrap();
    let doc = s.active_document().unwrap();
    let before = doc.content_snapshot();
    let history = doc.history().undo_len();
    let result = s.execute(
        "file.exportCsv",
        path(&target).with("encoding", ParamValue::Choice("windows1258".into())),
    );
    let shown = result.format(&Catalogue::vietnamese().unwrap());
    assert!(!shown.is_success);
    assert_ne!(shown.exit_code, 0);
    for address in ["A1", "B1", "C2"] {
        assert!(shown.text.contains(address), "{}", shown.text);
    }
    assert_eq!(std::fs::read(&target).unwrap(), b"original");
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
    let doc = s.active_document().unwrap();
    assert!(Arc::ptr_eq(&before, &doc.content_snapshot()));
    assert_eq!(doc.history().undo_len(), history);
    assert!(doc.is_modified());
    assert!(doc.file().is_none());
}
#[test]
fn csv_export_applies_number_formats_and_reports_only_actual_losses_for_all_clients() {
    let dir = Directory::new();
    let source = dir.0.join("source.xlsx");
    let target = dir.0.join("formatted.csv");
    let mut s = session();
    let mut file = cmd::file::export_book(book(&s), Default::default());
    let date = file.styles.intern(Style {
        num_fmt: NumFmt::new("dd/mm/yyyy"),
        ..Default::default()
    });
    let currency = file.styles.intern(Style {
        num_fmt: NumFmt::new("#,##0.00\" ₫\""),
        ..Default::default()
    });
    let mut second = file.sheets.first().unwrap().clone();
    second.name = "Không xuất".into();
    file.sheets.push(second);
    let sheet = file.sheets.first_mut().unwrap();
    sheet.name = "Bảng điểm".into();
    sheet.cells = vec![
        FileCell {
            address: "A1".parse().unwrap(),
            value: Value::Number(3.0),
            formula: Some("=SUM(1,2)".into()),
            style: Default::default(),
            hyperlink: None,
            array_range: None,
        },
        FileCell {
            address: "B1".parse().unwrap(),
            value: Value::Number(1.0),
            formula: None,
            style: date,
            hyperlink: None,
            array_range: None,
        },
        FileCell {
            address: "C1".parse().unwrap(),
            value: Value::Number(1500.0),
            formula: None,
            style: currency,
            hyperlink: None,
            array_range: None,
        },
    ];
    sheet.notes.insert(
        "A1".parse().unwrap(),
        FileNote {
            author: "Huy".into(),
            text: "Giữ trong sổ gốc".into(),
            visible: false,
            box_geometry: Default::default(),
        },
    );
    sheet.layout.rows.push(vietcell_io::FileLine {
        index: 1,
        size: None,
        hidden: true,
    });
    std::fs::write(&source, vietcell_io::spreadsheet::write(&file).unwrap()).unwrap();
    assert!(s.execute("file.open", path(&source)).outcome.is_complete());
    let before = s.active_document().unwrap().content_snapshot();
    let result = s.execute("file.exportCsv", path(&target));
    assert!(result.outcome.is_complete(), "{result:?}");
    let bytes = std::fs::read(&target).unwrap();
    assert_eq!(read_cell(&bytes, Encoding::Utf8, "A1"), Value::text("3"));
    assert_eq!(
        read_cell(&bytes, Encoding::Utf8, "B1"),
        Value::text("01/01/1900")
    );
    assert_eq!(
        read_cell(&bytes, Encoding::Utf8, "C1"),
        Value::text("1.500,00 ₫")
    );
    let warnings = result.outcome.warnings();
    for key in [
        "Formulas were not carried; cached displayed values were written without recalculating",
        "Cell formatting was not carried; number formats were applied to the exported text",
        "Worksheet was not exported",
        "Notes were not carried",
        "Row, column, sheet and print layout were not carried; hidden cells were included",
    ] {
        assert!(
            warnings.iter().any(|w| w.message == key),
            "{key}: {warnings:?}"
        );
    }
    assert!(
        !warnings
            .iter()
            .any(|w| w.message == "Hyperlink targets were not carried")
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.about.as_deref() == Some("Không xuất"))
    );
    assert!(
        result
            .format(&Catalogue::vietnamese().unwrap())
            .text
            .contains("Bảng điểm")
    );
    let again = s.execute("file.exportCsv", path(&target));
    assert_eq!(result.outcome, again.outcome);
    let doc = s.active_document().unwrap();
    assert!(Arc::ptr_eq(&before, &doc.content_snapshot()));
    assert!(!doc.is_modified());
    assert_eq!(doc.file().unwrap().path.as_ref(), Some(&source));
}
#[test]
fn csv_export_uses_active_locale_tsv_rules_and_reports_legacy_normalization() {
    let dir = Directory::new();
    let target = dir.0.join("english.csv");
    let mut s = session();
    s.execute(
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("en-US".into())),
    );
    set(&mut s, "A1", "8.75");
    set(&mut s, "B1", "tail");
    assert!(
        s.execute("file.exportCsv", path(&target))
            .outcome
            .is_complete()
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "\"8.75\",\"tail\"\r\n"
    );
    let tsv = target.with_extension("tsv");
    assert!(
        !s.execute(
            "file.exportCsv",
            path(&tsv).with("delimiter", ParamValue::Choice("comma".into()))
        )
        .outcome
        .is_complete()
    );
    assert!(!tsv.exists());
    assert!(
        s.execute("file.exportCsv", path(&tsv))
            .outcome
            .is_complete()
    );
    assert!(std::fs::read_to_string(&tsv).unwrap().contains('\t'));
    set(&mut s, "A1", "a\u{301}");
    let result = s.execute(
        "file.exportCsv",
        path(&target).with("encoding", ParamValue::Choice("windows1258".into())),
    );
    assert!(result.outcome.is_complete());
    assert!(result.outcome.warnings().iter().any(|w| w.message
        == "Text was normalized to NFC for the legacy encoding"
        && w.about.as_ref().unwrap().contains("A1")));
    let before = std::fs::read(&target).unwrap();
    assert!(
        !s.execute(
            "file.exportCsv",
            path(&target)
                .with("encoding", ParamValue::Choice("vni".into()))
                .with("bom", ParamValue::Logical(true))
        )
        .outcome
        .is_complete()
    );
    assert_eq!(std::fs::read(&target).unwrap(), before);
}
#[test]
fn csv_export_does_not_evaluate_imported_formulas_and_bounds_sparse_rectangles() {
    let dir = Directory::new();
    let source = dir.0.join("formula.csv");
    let target = dir.0.join("export.csv");
    let mut s = session();
    std::fs::write(&source, "=SUM(1;2)").unwrap();
    let opened = s.execute(
        "file.open",
        path(&source)
            .with("delimiter", ParamValue::Choice("tab".into()))
            .with("interpretFormulas", ParamValue::Logical(true)),
    );
    assert!(opened.outcome.is_complete(), "{opened:?}");
    assert!(
        s.execute("file.exportCsv", path(&target))
            .outcome
            .is_complete()
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "\"\"\r\n");
    assert_eq!(
        book(&s)
            .sheets()
            .first()
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .cached_value(),
        &Value::Blank
    );
    set(&mut s, "XFD1048576", "1");
    std::fs::write(&target, b"previous").unwrap();
    let result = s.execute("file.exportCsv", path(&target));
    assert!(!result.outcome.is_complete());
    assert!(
        result
            .format(&Catalogue::vietnamese().unwrap())
            .text
            .contains("2000000 exported delimited fields")
    );
    assert_eq!(std::fs::read(&target).unwrap(), b"previous");
}
