//! A throwaway demonstration of what `vietcell-core` can do today.
//!
//! This is NOT the application. There is no application yet: `vietcell-core` is a library with
//! no `main`, and the desktop app and the command line both arrive in much later changes. This
//! example exists only so the behaviour built so far can be looked at rather than inferred from
//! test names.
//!
//!     cargo run --example demo -p vietcell-core

use vietcell_core::addr::{
    CellAddr, RangeAddr, SheetName, SheetRef, r1c1::R1C1Ref, sheet_ref::Reference,
};
use vietcell_core::coerce::{self, NumericConventions};
use vietcell_core::ord::{CodePointCollation, Collation, VietnameseCollation};
use vietcell_core::serial::{self, DateSystem};
use vietcell_core::value::{CellError, ErrorTextReading, Value};

const VI: NumericConventions = NumericConventions::COMMA_DECIMAL;
const EN: NumericConventions = NumericConventions::DOT_DECIMAL;

fn heading(title: &str) {
    println!("\n\x1b[1m{title}\x1b[0m");
    println!("{}", "-".repeat(title.chars().count()));
}

/// Print one input and what it produced.
fn row(input: &str, output: &str) {
    println!("  {input:<28} -> {output}");
}

fn addresses() {
    heading("1. Cell addresses (A1 notation)");
    for text in [
        "A1",
        "bc12",
        "$A$1",
        "XFD1048576",
        "XFE1",
        "A1048577",
        "A01",
        "A1 ",
    ] {
        match CellAddr::parse_a1(text) {
            Ok(cell) => row(
                &format!("\"{text}\""),
                &format!(
                    "{}   row {}, column {}",
                    cell.to_a1(),
                    cell.row(),
                    cell.column()
                ),
            ),
            Err(error) => row(&format!("\"{text}\""), &format!("rejected: {error}")),
        }
    }

    let a1 = CellAddr::parse_a1("A1");
    let absolute = CellAddr::parse_a1("$A$1");
    if let (Ok(a1), Ok(absolute)) = (a1, absolute) {
        println!();
        println!("  A1 == $A$1 ?            {}", a1 == absolute);
        println!(
            "  same cell ?             {}  <- anchoring is identity, not location",
            a1.is_same_cell(absolute)
        );
    }
}

fn r1c1() {
    heading("2. R1C1 notation, resolved against a base cell");
    let Ok(base) = CellAddr::parse_a1("C3") else {
        return;
    };
    println!("  base cell: C3\n");
    for text in ["R[-1]C[2]", "R2C5", "RC", "R2C[2]", "R[-5]C1"] {
        let described = match R1C1Ref::parse(text).map(|r| r.resolve(base)) {
            Ok(Ok(cell)) => format!(
                "{}   (row {}, column {})",
                cell.to_a1(),
                cell.row(),
                cell.column()
            ),
            Ok(Err(error)) => format!("will not resolve: {error}"),
            Err(error) => format!("rejected: {error}"),
        };
        row(text, &described);
    }

    println!();
    for text in ["A1", "$A$1", "$A1"] {
        if let Ok(cell) = CellAddr::parse_a1(text) {
            row(&format!("{text} written from C3"), &cell.to_r1c1(base));
        }
    }
}

fn ranges() {
    heading("3. Ranges, normalized");
    for text in [
        "A1:C9", "C9:A1", "A9:C1", "$C9:A$1", "B:D", "3:7", "D:B", "B7:B7", "A1:B",
    ] {
        match RangeAddr::parse_a1(text) {
            Ok(range) => row(
                text,
                &format!(
                    "{:<14} {} rows x {} columns = {} cells",
                    range.to_a1(),
                    range.row_count(),
                    range.column_count(),
                    range.cell_count()
                ),
            ),
            Err(error) => row(text, &format!("rejected: {error}")),
        }
    }
}

fn sheet_references() {
    heading("4. Sheet-qualified references and quoting");
    for text in [
        "Sheet1!A1",
        "Báocáo!A1",
        "'Báo cáo tháng 1'!A1:C9",
        "Sheet1:Sheet3!A1",
        "'Q1''24'!B7",
        "Sheet/1!A1",
    ] {
        match Reference::parse(text) {
            Ok(reference) => {
                let sheet = reference.sheets().map_or_else(
                    || "(active sheet)".to_owned(),
                    |s| s.first().as_str().to_owned(),
                );
                row(
                    text,
                    &format!("{:<26} sheet = {sheet}", reference.to_text()),
                );
            }
            Err(error) => row(text, &format!("rejected: {error}")),
        }
    }

    println!();
    println!("  Quoting is added only where it is needed:");
    for name in [
        "Baocao",
        "Báocáo",
        "Báo cáo",
        "Q1'24",
        "My!Sheet",
        "A1",
        "2026",
    ] {
        let Ok(sheet) = SheetName::new(name) else {
            continue;
        };
        let Ok(cell) = CellAddr::parse_a1("A1") else {
            continue;
        };
        let written = Reference::qualified(SheetRef::one(sheet), RangeAddr::single(cell)).to_text();
        row(&format!("sheet named {name}"), &written);
    }

    println!();
    println!("  An unqualified reference takes the active sheet:");
    if let (Ok(reference), Ok(active)) = (Reference::parse("A1"), SheetName::new("Tháng 1")) {
        row(
            "\"A1\" + active \"Tháng 1\"",
            &reference.resolve(&active).to_text(),
        );
    }
}

fn errors() {
    heading("5. The ten error values and their interchange text");
    println!("  The text is the same in every locale, Vietnamese included.\n");
    for member in CellError::ALL {
        row(member.id(), member.interchange_text());
    }

    println!();
    println!("  Text that is not in the set does not become a new error:");
    for text in ["#REF!", "#MADE_UP!", "#div/0!"] {
        let reading = CellError::read_interchange_text(text);
        let described = match &reading {
            ErrorTextReading::Known(member) => format!("recognised as {}", member.id()),
            ErrorTextReading::Unrecognised { fallback, found } => format!(
                "not recognised -> stores {}, warning quotes \"{found}\"",
                fallback.interchange_text()
            ),
        };
        row(&format!("file says \"{text}\""), &described);
    }
}

fn coercion() {
    heading("6. Coercion, which depends on the locale's number conventions");
    println!("  vi-VN writes 1.234,56 where English writes 1,234.56.\n");
    println!(
        "  {:<16} {:>18} {:>18}",
        "text in a cell", "as vi-VN", "as dot-decimal"
    );
    for text in [
        "1.234,56",
        "1.234",
        "1,234",
        "1.234.567",
        "1.2.3",
        "50%",
        "xin chào",
    ] {
        let as_vi = match coerce::to_number(&Value::text(text), VI) {
            Ok(n) => coerce::general_form(n, EN),
            Err(error) => error.interchange_text().to_owned(),
        };
        let as_en = match coerce::to_number(&Value::text(text), EN) {
            Ok(n) => coerce::general_form(n, EN),
            Err(error) => error.interchange_text().to_owned(),
        };
        println!("  {text:<16} {as_vi:>18} {as_en:>18}");
    }

    println!();
    println!("  Other kinds:");
    let cases = [
        ("blank cell", Value::Blank),
        ("logical TRUE", Value::Logical(true)),
        ("number 1234.56", Value::number(1234.56)),
        ("error #REF!", Value::Error(CellError::BrokenReference)),
    ];
    for (label, value) in cases {
        let as_number = match coerce::to_number(&value, VI) {
            Ok(n) => coerce::general_form(n, VI),
            Err(error) => error.interchange_text().to_owned(),
        };
        let as_text = match coerce::to_text(&value, VI) {
            Ok(text) if text.is_empty() => "\"\" (empty string)".to_owned(),
            Ok(text) => format!("\"{text}\""),
            Err(error) => error.interchange_text().to_owned(),
        };
        row(label, &format!("number {as_number:<10} text {as_text}"));
    }
}

fn collation() {
    heading("7. Vietnamese alphabetical order");
    let names = [
        "Đà Nẵng",
        "Vũng Tàu",
        "Cần Thơ",
        "Đắk Lắk",
        "An Giang",
        "Hà Nội",
    ];

    let mut by_vi: Vec<&str> = names.to_vec();
    by_vi.sort_by(|a, b| VietnameseCollation.text_order(a, b));
    let mut by_cp: Vec<&str> = names.to_vec();
    by_cp.sort_by(|a, b| CodePointCollation.text_order(a, b));

    println!("  {:<22} by Unicode code point", "vi-VN collation");
    for (vi, cp) in by_vi.iter().zip(by_cp.iter()) {
        let flag = if vi == cp { " " } else { "*" };
        println!("  {vi:<22} {cp} {flag}");
    }
    println!();
    println!("  * where they differ. `Đ` is U+0110, past `Z`, so code-point order files");
    println!("    the Đ names last. Vietnamese order puts `Đ` straight after `D`.");

    println!();
    println!("  Tone order within one letter (ngang, huyền, hỏi, ngã, sắc, nặng):");
    let mut tones = ["ạ", "á", "ã", "ả", "à", "a"];
    tones.sort_by(|a, b| VietnameseCollation.text_order(a, b));
    println!("    {}", tones.join(" < "));

    println!();
    println!("  Equality ignores case but not diacritics:");
    for (a, b) in [
        ("Đà Nẵng", "đà nẵng"),
        ("Đà Nẵng", "Da Nang"),
        ("hoa", "hoà"),
    ] {
        row(
            &format!("\"{a}\" = \"{b}\""),
            if VietnameseCollation.text_equal(a, b) {
                "equal"
            } else {
                "different"
            },
        );
    }
}

fn serials() {
    heading("8. Dates as numbers, under both epochs");
    println!(
        "  {:<10} {:<16} {:<16}",
        "serial", "1900 system", "1904 system"
    );
    for s in [1_i64, 59, 60, 61, 45_000, 2_957_003] {
        let under_1900 = serial::date_from_serial(s, DateSystem::Y1900)
            .map_or_else(|e| e.interchange_text().to_owned(), |d| d.written());
        let under_1904 = serial::date_from_serial(s, DateSystem::Y1904)
            .map_or_else(|e| e.interchange_text().to_owned(), |d| d.written());
        println!("  {s:<10} {under_1900:<16} {under_1904:<16}");
    }
    println!();
    println!("  Serial 60 under the 1900 system is 1900-02-29 -- a date that never happened.");
    println!("  1900 was not a leap year. The file formats carry the discrepancy, so VietCell");
    println!("  reproduces it for interchange and keeps it out of the 1904 system entirely.");

    println!();
    println!("  The fractional part is the time of day:");
    for fraction in [0.0, 0.25, 0.5, 0.75] {
        match serial::split(45_000.0 + fraction, DateSystem::Y1900) {
            Ok((date, time)) => row(
                &format!("45000{}", fraction.to_string().trim_start_matches('0')),
                &format!("{} {time}", date.written()),
            ),
            Err(error) => row("45000", error.interchange_text()),
        }
    }
}

fn main() {
    println!("\x1b[1mVietCell core -- what is implemented so far\x1b[0m");
    println!();
    println!("This is a library demonstration, not the application. There is no application");
    println!("yet: the desktop app and the command line are specified in much later changes.");
    println!("Everything printed below is produced by vietcell-core, live.");

    addresses();
    r1c1();
    ranges();
    sheet_references();
    errors();
    coercion();
    collation();
    serials();

    println!();
    println!("\x1b[1mNot built yet\x1b[0m");
    println!("-------------");
    println!("  typed entry resolution, the translation system, the command registry,");
    println!("  the session and its undo history -- the rest of this change;");
    println!("  then cells, formulas, functions, files, charts, pivots, the interface,");
    println!("  and the command line. Two crates exist of the twenty planned.");
}
