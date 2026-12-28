#![cfg(test)]
//! Scenario tests for `localization/text-services`, requirement "Text is normalized on entry",
//! written from the approved proposal and delta spec of `fix-text-normalization-on-entry`
//! (defect RT-EDIT-03) before the fix exists.
//!
//! Scenarios covered:
//! - "Two encodings of the same word unify": a Vietnamese word typed precomposed (NFC) and typed
//!   with combining tone marks (NFD, or partly decomposed) is stored identically and `EXACT`
//!   gives TRUE.
//! - "Normalization does not alter other scripts": ASCII, already-NFC Vietnamese, CJK, kana,
//!   Hangul, Cyrillic, emoji and compatibility characters that NFC (unlike NFKC) leaves alone
//!   keep every byte.
//! - "Length reflects the stored form": `LEN` counts the stored characters and gives 14 for
//!   "Nguyễn Thị Ánh" typed either way (the defect report saw 18 for the decomposed form).
//! - "Pasted and imported text is normalized": text pasted through `edit.paste` (external text
//!   and internal copy) and `edit.pasteSpecial` (values from text), and text arriving from opened
//!   CSV, XLSX and ODS files is held in NFC, compares equal to the typed precomposed word, and
//!   saving (XLSX save, CSV export) writes the NFC form.
//! - "Text inside a typed formula is normalized": a decomposed string literal in a typed formula
//!   is stored in NFC and the formula's result compares equal to the precomposed word.
//!
//! Every Vietnamese string is spelt with escapes so the source file is unambiguous whatever the
//! editor's own normalization. Assertions compare bytes and list code points on failure.
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::{addr::CellAddr, serial::DateSystem, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent};

/// "Nguyễn Thị Ánh" in NFC: ễ U+1EC5, ị U+1ECB, Á U+00C1. 14 characters.
const NFC_NAME: &str = "Nguy\u{1EC5}n Th\u{1ECB} \u{C1}nh";
/// The same name fully decomposed (NFD): e + circumflex + tilde, i + dot below, A + acute.
/// 18 characters.
const NFD_NAME: &str = "Nguye\u{302}\u{303}n Thi\u{323} A\u{301}nh";
/// The same name partly decomposed: precomposed ê (U+00EA) followed by a combining tilde.
const MIXED_NAME: &str = "Nguy\u{EA}\u{303}n Thi\u{323} A\u{301}nh";
/// "Hậu" in NFC (ậ U+1EAD).
const NFC_HAU: &str = "H\u{1EAD}u";
/// "Hậu" with its two marks in non-canonical order (circumflex before dot below).
const REORDERED_HAU: &str = "Ha\u{302}\u{323}u";

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A unique temporary directory, removed on drop.
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-text-normalization-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The code points of `text`, for readable failure messages.
fn cps(text: &str) -> String {
    text.chars()
        .map(|c| format!("U+{:04X}", u32::from(c)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn has_combining_mark(text: &str) -> bool {
    text.chars().any(|c| ('\u{300}'..='\u{36F}').contains(&c))
}

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    s
}

fn path(target: &Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(target.display().to_string()))
}

/// Types `input` into the cell `at` as a user would.
fn set(s: &mut Session, at: &str, input: &str) {
    let r = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(at.parse().unwrap()))
            .with("text", ParamValue::Text(input.into())),
    );
    assert!(
        r.outcome.is_complete(),
        "cell.set {at} {}: {r:?}",
        cps(input)
    );
}

fn select(s: &mut Session, range: &str) {
    let r = s.execute(
        "selection.set",
        ParamValues::new()
            .with(
                "cell",
                ParamValue::Cell(range.split(':').next().unwrap().parse().unwrap()),
            )
            .with("range", ParamValue::Text(range.into())),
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

fn value(s: &Session, at: &str) -> Value {
    book(s).sheets()[0]
        .cells
        .get(at.parse().unwrap())
        .cached_value()
        .clone()
}

/// The text stored in `at`; fails if the cell does not hold text.
fn text(s: &Session, at: &str) -> String {
    match value(s, at) {
        Value::Text(t) => t,
        other => panic!("{at} should hold text, got {other:?}"),
    }
}

fn formula_source(s: &Session, at: &str) -> String {
    match &book(s).sheets()[0].cells.get(at.parse().unwrap()).content {
        CellContent::Formula { source, .. } => source.clone(),
        other => panic!("{at} should hold a formula, got {other:?}"),
    }
}

/// Asserts that `at` holds exactly the NFC text `expected`, byte for byte.
fn assert_nfc(s: &Session, at: &str, expected: &str) {
    let stored = text(s, at);
    assert_eq!(
        stored.as_bytes(),
        expected.as_bytes(),
        "{at} should hold the NFC form [{}], holds [{}]",
        cps(expected),
        cps(&stored)
    );
}

/// Asserts that the registry offers `id` with a `text` parameter, so a paste test cannot pass
/// vacuously because the command or its parameter was renamed.
fn assert_has_text_param(s: &Session, id: &str) {
    let listing = s
        .registry()
        .list(&Catalogue::source(), Default::default())
        .into_iter()
        .find(|c| c.id == id)
        .unwrap_or_else(|| panic!("the registry should offer {id}"));
    assert!(
        listing
            .params
            .iter()
            .any(|p| p.name == "text" && p.kind.to_ascii_lowercase().contains("text")),
        "{id} should take a `text` parameter: {:?}",
        listing.params
    );
}

/// Saving writes the NFC form: the CSV export's raw UTF-8 bytes hold each expected NFC string
/// and no combining mark, and an XLSX saved with `file.saveAs` reads back as NFC.
fn assert_saving_writes_nfc(s: &mut Session, dir: &Directory, expected: &[(&str, &str)]) {
    let csv = dir.0.join("saved.csv");
    let r = s.execute("file.exportCsv", path(&csv));
    assert!(r.outcome.is_complete(), "{r:?}");
    let bytes = std::fs::read(&csv).unwrap();
    let written = String::from_utf8(bytes).expect("the default CSV export is UTF-8");
    for (at, nfc) in expected {
        assert!(
            written.contains(nfc),
            "the CSV export should hold {at} as NFC [{}]; it holds [{}]",
            cps(nfc),
            cps(&written)
        );
    }
    assert!(
        !has_combining_mark(&written),
        "the CSV export should hold no combining mark: [{}]",
        cps(&written)
    );

    let xlsx = dir.0.join("saved.xlsx");
    // An edited workbook opened from XLSX asks the user to confirm conversion before saving; that
    // confirmation is pre-existing behaviour outside this delta, so the test gives it as a user
    // would. It does not change what the NFC assertions below check.
    let r = s.execute(
        "file.saveAs",
        path(&xlsx).with("allowConversion", ParamValue::Logical(true)),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
    let read = vietcell_io::spreadsheet::read(&std::fs::read(&xlsx).unwrap()).unwrap();
    let sheet = read.workbook.sheets.first().unwrap();
    for (at, nfc) in expected {
        let address: CellAddr = at.parse().unwrap();
        let saved = sheet
            .cells
            .iter()
            .find(|c| c.address == address)
            .map(|c| c.value.clone())
            .unwrap_or(Value::Blank);
        assert_eq!(
            saved,
            Value::text(*nfc),
            "the saved XLSX should hold {at} as NFC [{}], holds {saved:?}",
            cps(nfc)
        );
    }
}

/// Checks the compared-equal half of the import scenarios: the precomposed word typed into
/// `typed_at` and `=EXACT(imported_at;typed_at)` in `exact_at` gives TRUE.
fn assert_equals_typed_precomposed(
    s: &mut Session,
    imported_at: &str,
    typed_at: &str,
    exact_at: &str,
    nfc: &str,
) {
    set(s, typed_at, nfc);
    set(s, exact_at, &format!("=EXACT({imported_at};{typed_at})"));
    assert_eq!(
        value(s, exact_at),
        Value::Logical(true),
        "{imported_at} [{}] should compare equal to the typed precomposed word [{}]",
        cps(&text(s, imported_at)),
        cps(nfc)
    );
}

/// Builds the bytes of a spreadsheet whose first sheet holds the decomposed `NFD_NAME` in A1
/// and `REORDERED_HAU` in B1. The cell values are replaced in the exported file model directly,
/// not typed, so the fixture holds decomposed text whatever the session does on entry.
fn decomposed_file_sheet_book() -> vietcell_io::FileWorkbook {
    let mut s = session();
    set(&mut s, "A1", "placeholder one");
    set(&mut s, "B1", "placeholder two");
    let mut file = cmd::file::export_book(book(&s), DateSystem::Y1900);
    let sheet = file.sheets.first_mut().unwrap();
    for cell in &mut sheet.cells {
        if cell.address == "A1".parse::<CellAddr>().unwrap() {
            cell.value = Value::text(NFD_NAME);
        } else if cell.address == "B1".parse::<CellAddr>().unwrap() {
            cell.value = Value::text(REORDERED_HAU);
        }
    }
    let values: Vec<Value> = sheet.cells.iter().map(|c| c.value.clone()).collect();
    assert!(
        values.contains(&Value::text(NFD_NAME)) && values.contains(&Value::text(REORDERED_HAU)),
        "the fixture should hold the decomposed text: {values:?}"
    );
    file
}

// Fixture control (should pass before and after the fix): the constants really are the two
// encodings described in the defect report, 14 and 18 characters long.
#[test]
fn fixture_constants_are_the_precomposed_and_decomposed_forms_of_the_name() {
    assert_eq!(NFC_NAME.chars().count(), 14, "[{}]", cps(NFC_NAME));
    assert_eq!(NFD_NAME.chars().count(), 18, "[{}]", cps(NFD_NAME));
    assert!(!has_combining_mark(NFC_NAME));
    assert!(has_combining_mark(NFD_NAME));
    assert!(has_combining_mark(MIXED_NAME));
    assert!(has_combining_mark(REORDERED_HAU));
    assert_ne!(NFC_NAME.as_bytes(), NFD_NAME.as_bytes());
    // ễ is E1 BB 85 in UTF-8; the decomposed form carries CC 82 CC 83 after the base e.
    assert!(
        NFC_NAME
            .as_bytes()
            .windows(3)
            .any(|w| w == [0xE1, 0xBB, 0x85])
    );
    assert!(
        NFD_NAME
            .as_bytes()
            .windows(5)
            .any(|w| w == [b'e', 0xCC, 0x82, 0xCC, 0x83])
    );
}

// Scenario "Two encodings of the same word unify": typed precomposed and typed with combining
// tone marks (fully decomposed, partly decomposed, marks in non-canonical order), both cells
// hold identical stored text and EXACT gives TRUE.
#[test]
fn two_typed_encodings_of_the_same_word_are_stored_identically_and_exact_is_true() {
    let pairs = [
        (NFC_NAME, NFD_NAME),
        (NFC_NAME, MIXED_NAME),
        (NFC_HAU, REORDERED_HAU),
        // "Tiếng Việt": ế U+1EBF, ệ U+1EC7.
        (
            "Ti\u{1EBF}ng Vi\u{1EC7}t",
            "Tie\u{302}\u{301}ng Vie\u{323}\u{302}t",
        ),
        // "Đà Nẵng": Đ U+0110 has no decomposition, à U+00E0, ẵ U+1EB5.
        (
            "\u{110}\u{E0} N\u{1EB5}ng",
            "\u{110}a\u{300} Na\u{306}\u{303}ng",
        ),
    ];
    let mut s = session();
    for (row, (nfc, decomposed)) in (1..).zip(pairs) {
        let (a, b, c) = (format!("A{row}"), format!("B{row}"), format!("C{row}"));
        set(&mut s, &a, nfc);
        set(&mut s, &b, decomposed);
        set(&mut s, &c, &format!("=EXACT({a};{b})"));
        assert_nfc(&s, &a, nfc);
        assert_nfc(&s, &b, nfc);
        assert_eq!(value(&s, &a), value(&s, &b));
        assert_eq!(
            value(&s, &c),
            Value::Logical(true),
            "EXACT of [{}] and [{}] typed",
            cps(nfc),
            cps(decomposed)
        );
    }
}

// Scenario "Normalization does not alter other scripts" (control, expected to pass before the
// fix): text NFC leaves alone, including already-NFC Vietnamese and compatibility characters
// that only NFKC would fold, keeps every byte when typed and when pasted.
#[test]
fn text_unaffected_by_nfc_keeps_every_byte_when_typed_or_pasted() {
    let samples = [
        "Hello, world: report_2026 (v1.2) #ok",
        NFC_NAME,
        // "Tiếng Việt có dấu" in NFC.
        "Ti\u{1EBF}ng Vi\u{1EC7}t c\u{F3} d\u{1EA5}u",
        // Chinese.
        "\u{4E2D}\u{6587}\u{6D4B}\u{8BD5}",
        // Japanese with precomposed voiced kana: がっこう 日本語.
        "\u{304C}\u{3063}\u{3053}\u{3046} \u{65E5}\u{672C}\u{8A9E}",
        // Korean Hangul syllables: 한국어.
        "\u{D55C}\u{AD6D}\u{C5B4}",
        // Russian: Привет.
        "\u{41F}\u{440}\u{438}\u{432}\u{435}\u{442}",
        // Emoji: thumbs up with a skin tone, and a ZWJ family sequence.
        "\u{1F44D}\u{1F3FD} \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
        // "Mã ＡＢＣ１２３": full-width letters and digits, changed by NFKC but not by NFC.
        "M\u{E3} \u{FF21}\u{FF22}\u{FF23}\u{FF11}\u{FF12}\u{FF13}",
        // "ﬁle" with the fi ligature U+FB01, changed by NFKC but not by NFC.
        "\u{FB01}le",
    ];
    let mut s = session();
    for (row, sample) in (1..).zip(samples) {
        let at = format!("A{row}");
        set(&mut s, &at, sample);
        assert_nfc(&s, &at, sample);
    }
    select(&mut s, "C1");
    assert_has_text_param(&s, "edit.paste");
    let pasted = samples.join("\r\n");
    let r = s.execute(
        "edit.paste",
        ParamValues::new().with("text", ParamValue::Text(pasted)),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
    for (row, sample) in (1..).zip(samples) {
        assert_nfc(&s, &format!("C{row}"), sample);
    }
}

// Scenario "Length reflects the stored form": LEN counts the stored characters, and the word
// typed either way gives the same count (14, not 18).
#[test]
fn length_counts_the_stored_form_and_is_the_same_for_both_encodings() {
    let mut s = session();
    set(&mut s, "A1", NFC_NAME);
    set(&mut s, "A2", NFD_NAME);
    set(&mut s, "B1", "=LEN(A1)");
    set(&mut s, "B2", "=LEN(A2)");
    assert_eq!(value(&s, "B1"), Value::Number(14.0));
    let stored = text(&s, "A2");
    assert_eq!(
        value(&s, "B2"),
        Value::Number(14.0),
        "LEN of the word typed decomposed [stored as {}]",
        cps(&stored)
    );
    let count = u32::try_from(stored.chars().count()).unwrap();
    assert_eq!(value(&s, "B2"), Value::Number(f64::from(count)));
    assert_eq!(value(&s, "B1"), value(&s, "B2"));
}

// Scenario "Pasted and imported text is normalized" (external paste): decomposed text pasted
// with edit.paste is held in NFC, compares equal to the typed precomposed word, and saving
// writes NFC.
#[test]
fn externally_pasted_decomposed_text_is_nfc_and_saving_writes_nfc() {
    let dir = Directory::new();
    let mut s = session();
    assert_has_text_param(&s, "edit.paste");
    select(&mut s, "A1");
    let r = s.execute(
        "edit.paste",
        ParamValues::new().with(
            "text",
            ParamValue::Text(format!("{NFD_NAME}\t{REORDERED_HAU}\r\n")),
        ),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
    assert_nfc(&s, "A1", NFC_NAME);
    assert_nfc(&s, "B1", NFC_HAU);
    assert_equals_typed_precomposed(&mut s, "A1", "C1", "D1", NFC_NAME);
    assert_saving_writes_nfc(&mut s, &dir, &[("A1", NFC_NAME), ("B1", NFC_HAU)]);
}

// Scenario "Pasted and imported text is normalized" (paste special, values from text):
// decomposed text pasted as values with edit.pasteSpecial is held in NFC.
#[test]
fn paste_special_values_from_decomposed_text_is_nfc() {
    let mut s = session();
    assert_has_text_param(&s, "edit.pasteSpecial");
    select(&mut s, "A1");
    let r = s.execute(
        "edit.pasteSpecial",
        ParamValues::new()
            .with(
                "text",
                ParamValue::Text(format!("{NFD_NAME}\t{REORDERED_HAU}")),
            )
            .with("what", ParamValue::Choice("values".into())),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
    assert_nfc(&s, "A1", NFC_NAME);
    assert_nfc(&s, "B1", NFC_HAU);
    assert_equals_typed_precomposed(&mut s, "A1", "C1", "D1", NFC_NAME);
}

// Scenario "Pasted and imported text is normalized" (copy and paste through edit commands):
// a word entered decomposed, copied with edit.copy and pasted with edit.paste lands in NFC.
#[test]
fn copied_and_pasted_text_is_nfc() {
    let mut s = session();
    set(&mut s, "A1", NFD_NAME);
    select(&mut s, "A1");
    let r = s.execute("edit.copy", ParamValues::new());
    assert!(r.outcome.is_complete(), "{r:?}");
    select(&mut s, "C3");
    let r = s.execute("edit.paste", ParamValues::new());
    assert!(r.outcome.is_complete(), "{r:?}");
    assert_nfc(&s, "C3", NFC_NAME);
    assert_equals_typed_precomposed(&mut s, "C3", "D3", "E3", NFC_NAME);
}

// Scenario "Pasted and imported text is normalized" (opened CSV): decomposed UTF-8 text in an
// opened CSV file is held in NFC, compares equal to the typed precomposed word, and saving
// writes NFC.
#[test]
fn opened_csv_with_decomposed_text_is_nfc_and_saving_writes_nfc() {
    let dir = Directory::new();
    let source = dir.0.join("incoming.csv");
    let bytes = format!("{NFD_NAME};8,75\r\n{REORDERED_HAU};1\r\n").into_bytes();
    // Precondition: the file really holds the combining acute (CC 81) and tilde (CC 83).
    assert!(bytes.windows(2).any(|w| w == [0xCC, 0x81]));
    assert!(bytes.windows(2).any(|w| w == [0xCC, 0x83]));
    std::fs::write(&source, &bytes).unwrap();
    let mut s = session();
    let r = s.execute("file.open", path(&source));
    assert!(r.outcome.is_complete(), "{r:?}");
    assert_nfc(&s, "A1", NFC_NAME);
    assert_nfc(&s, "A2", NFC_HAU);
    assert_eq!(value(&s, "B1"), Value::Number(8.75));
    assert_equals_typed_precomposed(&mut s, "A1", "C1", "D1", NFC_NAME);
    assert_saving_writes_nfc(&mut s, &dir, &[("A1", NFC_NAME), ("A2", NFC_HAU)]);
}

// Scenario "Pasted and imported text is normalized" (opened XLSX): decomposed text in an
// opened XLSX file is held in NFC, compares equal to the typed precomposed word, and saving
// writes NFC.
#[test]
fn opened_xlsx_with_decomposed_text_is_nfc_and_saving_writes_nfc() {
    let dir = Directory::new();
    let source = dir.0.join("incoming.xlsx");
    let bytes = vietcell_io::spreadsheet::write(&decomposed_file_sheet_book()).unwrap();
    std::fs::write(&source, &bytes).unwrap();
    let mut s = session();
    let r = s.execute("file.open", path(&source));
    assert!(r.outcome.is_complete(), "{r:?}");
    assert_nfc(&s, "A1", NFC_NAME);
    assert_nfc(&s, "B1", NFC_HAU);
    assert_equals_typed_precomposed(&mut s, "A1", "C1", "D1", NFC_NAME);
    assert_saving_writes_nfc(&mut s, &dir, &[("A1", NFC_NAME), ("B1", NFC_HAU)]);
}

// Scenario "Pasted and imported text is normalized" (opened ODS): decomposed text in an opened
// ODS file is held in NFC, compares equal to the typed precomposed word, and saving writes NFC.
#[test]
fn opened_ods_with_decomposed_text_is_nfc_and_saving_writes_nfc() {
    let dir = Directory::new();
    let source = dir.0.join("incoming.ods");
    let file = decomposed_file_sheet_book();
    let bytes = vietcell_io::ods::write_values(file.sheets.first().unwrap()).unwrap();
    std::fs::write(&source, &bytes).unwrap();
    let mut s = session();
    let r = s.execute("file.open", path(&source));
    assert!(r.outcome.is_complete(), "{r:?}");
    assert_nfc(&s, "A1", NFC_NAME);
    assert_nfc(&s, "B1", NFC_HAU);
    assert_equals_typed_precomposed(&mut s, "A1", "C1", "D1", NFC_NAME);
    assert_saving_writes_nfc(&mut s, &dir, &[("A1", NFC_NAME), ("B1", NFC_HAU)]);
}

// Scenario "Text inside a typed formula is normalized": a decomposed string literal in a typed
// formula is stored in NFC, and the formula's result compares equal to the precomposed word.
#[test]
fn typed_formula_stores_a_decomposed_literal_in_nfc() {
    let mut s = session();
    set(&mut s, "A1", &format!("=\"{NFD_NAME}\""));
    let source = formula_source(&s, "A1");
    assert!(
        source.contains(NFC_NAME) && !has_combining_mark(&source),
        "the stored formula should hold the literal in NFC: [{}]",
        cps(&source)
    );
    assert_nfc(&s, "A1", NFC_NAME);
    set(&mut s, "B1", NFC_NAME);
    set(&mut s, "C1", "=EXACT(A1;B1)");
    assert_eq!(value(&s, "C1"), Value::Logical(true));

    set(
        &mut s,
        "A2",
        &format!("=EXACT(\"{NFD_NAME}\";\"{NFC_NAME}\")"),
    );
    let source = formula_source(&s, "A2");
    assert!(
        !has_combining_mark(&source),
        "the stored formula should hold its literals in NFC: [{}]",
        cps(&source)
    );
    assert_eq!(value(&s, "A2"), Value::Logical(true));

    set(&mut s, "A3", &format!("=LEN(\"{NFD_NAME}\")"));
    assert_eq!(value(&s, "A3"), Value::Number(14.0));
}
