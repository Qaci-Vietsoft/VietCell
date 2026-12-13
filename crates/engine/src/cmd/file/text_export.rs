//! The same formatted values, encoding decisions and loss report serve every client.
use super::*;
use outcome::Warning;
use vietcell_core::style::Style;
use vietcell_io::text::{Encoding, ExportIssueKind, WriteError, WriteOptions};
use vietcell_model::{display, sheet::Sheet};

pub(super) const PARAMS: &[ParamSpec] = &[
    ParamSpec::required("path", ParamKind::Text, t!("File path")),
    ParamSpec::choice(
        "encoding",
        t!("Text encoding"),
        &["utf8", "utf16le", "utf16be", "windows1258", "tcvn3", "vni"],
        Some("utf8"),
    ),
    ParamSpec::choice(
        "delimiter",
        t!("Column separator"),
        &["locale", "comma", "semicolon", "tab"],
        Some("locale"),
    ),
    ParamSpec::optional(
        "bom",
        ParamKind::Logical,
        t!("Include a byte-order mark"),
        "false",
    ),
];
fn qualified(sheet: &str, cell: CellAddr) -> String {
    format!("'{}'!{cell}", sheet.replace('\'', "''"))
}
fn losses(book: &Workbook, sheet: &Sheet) -> Vec<Warning> {
    let mut warnings = Vec::new();
    let formulas = sheet
        .cells
        .iter()
        .filter(|(_, c)| matches!(c.content, CellContent::Formula { .. }))
        .count();
    if formulas > 0 {
        warnings.push(Warning::about(t!("Formulas were not carried; cached displayed values were written without recalculating"), format!("{}: {formulas}", sheet.name())));
    }
    let styles = sheet
        .cells
        .iter()
        .filter(|(_, c)| book.styles.get(c.style) != &Style::default())
        .count();
    if styles > 0 {
        warnings.push(Warning::about(
            t!("Cell formatting was not carried; number formats were applied to the exported text"),
            format!("{}: {styles}", sheet.name()),
        ));
    }
    for other in book.sheets().iter().filter(|s| s.id() != sheet.id()) {
        warnings.push(Warning::about(
            t!("Worksheet was not exported"),
            other.name(),
        ));
    }
    if !sheet.notes.is_empty() {
        warnings.push(Warning::about(
            t!("Notes were not carried"),
            format!("{}: {}", sheet.name(), sheet.notes.len()),
        ));
    }
    if !sheet.hyperlinks.is_empty() {
        warnings.push(Warning::about(
            t!("Hyperlink targets were not carried"),
            format!("{}: {}", sheet.name(), sheet.hyperlinks.len()),
        ));
    }
    let attributes = sheet
        .cells
        .iter()
        .filter(|(_, c)| c.attributes.is_some_and(|a| !a.is_empty()))
        .count();
    if attributes > 0 {
        warnings.push(Warning::about(
            t!("Cell annotations and controls were not carried"),
            format!("{}: {attributes}", sheet.name()),
        ));
    }
    if sheet.lines != Default::default()
        || sheet.print != Default::default()
        || sheet.tab_colour.is_some()
        || sheet.visibility() != Visibility::Visible
    {
        warnings.push(Warning::about(
            t!("Row, column, sheet and print layout were not carried; hidden cells were included"),
            sheet.name(),
        ));
    }
    if !sheet.spill_ranges.is_empty() {
        warnings.push(Warning::about(
            t!("Array relationships were not carried; displayed values were written"),
            sheet.name(),
        ));
    }
    for name in book
        .names
        .iter()
        .filter(|n| n.scope.is_none_or(|id| id == sheet.id()))
    {
        warnings.push(Warning::about(
            t!("Defined name was not carried"),
            &name.name,
        ));
    }
    warnings
}
pub(super) fn run(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let path = match p.text("path") {
        Ok(p) => Path::new(p.value()),
        Err(e) => return failure(e),
    };
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    if let Some(failed) = refuse_read_only_destination(w, path) {
        return failed;
    }
    if !extension.eq_ignore_ascii_case("csv") && !extension.eq_ignore_ascii_case("tsv") {
        return Outcome::failed(t!("Choose a .csv or .tsv file for text export"));
    }
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = w.selection().and_then(|s| book.sheet_named(&s.sheet)) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let fallback;
    let locale = match w.locale() {
        Some(locale) => &locale.locale,
        None => {
            fallback = match crate::locale::select(None, None) {
                Ok(l) => l,
                Err(e) => return failure(e),
            };
            &fallback.locale
        }
    };
    let encoding_name = match p.choice("encoding") {
        Ok(p) => p.value(),
        Err(e) => return failure(e),
    };
    let encoding = match encoding_name {
        "utf16le" => Encoding::Utf16Le,
        "utf16be" => Encoding::Utf16Be,
        "windows1258" => Encoding::Windows1258,
        "tcvn3" => Encoding::Tcvn3,
        "vni" => Encoding::Vni,
        _ => Encoding::Utf8,
    };
    let choice = match p.choice("delimiter") {
        Ok(p) => p.value(),
        Err(e) => return failure(e),
    };
    let delimiter = match choice {
        "comma" => b',',
        "semicolon" => b';',
        "tab" => b'\t',
        _ if extension.eq_ignore_ascii_case("tsv") => b'\t',
        _ if locale.list_separator == ',' => b',',
        _ => b';',
    };
    if extension.eq_ignore_ascii_case("tsv") && delimiter != b'\t' {
        return Outcome::failed(t!("TSV export requires the tab separator"));
    }
    let bom = match p.logical("bom") {
        Ok(p) => p.value(),
        Err(e) => return failure(e),
    };
    if bom
        && matches!(
            encoding,
            Encoding::Windows1258 | Encoding::Tcvn3 | Encoding::Vni
        )
    {
        return Outcome::failed(t!(
            "A byte-order mark is available only for Unicode encodings"
        ));
    }
    if let Err(e) = preflight_destination(path) {
        return failure(e);
    }
    let extent = sheet
        .cells
        .used_range()
        .map_or((0, 0), |r| (r.bottom, r.right));
    let conventions = display::Borrowed::new(locale);
    let output = match text::write_with(
        extent,
        &WriteOptions {
            encoding,
            delimiter,
            bom,
            decimal_separator: locale.decimal_separator,
        },
        |address| {
            let cell = sheet.cells.get(address);
            display::value(
                cell.cached_value(),
                book.styles.get(cell.style).num_fmt.as_str(),
                w.date_system().unwrap_or_default(),
                &conventions.conventions(),
            )
        },
    ) {
        Ok(output) => output,
        Err(WriteError::Format(e)) => return io_failure(e),
        Err(WriteError::Cells(issues)) => {
            let locations = |kind| {
                issues
                    .iter()
                    .filter(|i| i.kind == kind)
                    .map(|i| qualified(sheet.name(), i.cell))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            return Outcome::failed_with(
                t!(
                    "No text file was written. Encoding {encoding} cannot represent: {cells}. Cells containing NUL: {nul}."
                ),
                [
                    ("encoding", encoding_name.to_owned()),
                    ("cells", locations(ExportIssueKind::Unrepresentable)),
                    ("nul", locations(ExportIssueKind::Nul)),
                ],
            );
        }
    };
    let mut warnings = losses(book, sheet);
    for address in output.normalized_cells {
        warnings.push(Warning::about(
            t!("Text was normalized to NFC for the legacy encoding"),
            qualified(sheet.name(), address),
        ));
    }
    if let Err(e) = atomic_write(path, &output.bytes) {
        return failure(e);
    }
    Outcome::DoneWithContext {
        message: t!(
            "Exported sheet {sheet}; encoding {encoding}; separator {separator}; BOM {bom}. The workbook was not saved."
        ),
        arguments: vec![
            ("sheet", sheet.name().to_owned()),
            ("encoding", encoding_name.to_owned()),
            (
                "separator",
                match delimiter {
                    b'\t' => "U+0009",
                    b',' => ",",
                    _ => ";",
                }
                .into(),
            ),
            ("bom", if bom { "U+FEFF" } else { "0" }.into()),
        ],
        warnings,
    }
}
