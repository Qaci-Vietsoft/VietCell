#![cfg(test)]
//! QA-DIFF: differential testing of the calculation engine against a golden dataset.
//!
//! There is no spreadsheet application on the test machine to call as a live reference, so the
//! reference is a golden table: each expected value follows the documented behaviour of the
//! worksheet function (Microsoft's function reference, which VietCell's spec names as the
//! behavioural target) and was checked by hand. Every row is compared on value, on type
//! (number / text / logical / error) and, for errors, on the error code. Numbers use a relative
//! tolerance of 1e-9 so binary floating point is not mistaken for a wrong answer.
//!
//! All rows run before anything is asserted, and the full table is printed, so one run reports
//! every mismatch -- not only the first.

mod qa_common;
use qa_common::*;
use vietcell_core::value::Value;

#[derive(Clone, Copy, Debug)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    /// The error code as displayed, e.g. `#DIV/0!`.
    Err(&'static str),
}

struct Case {
    id: &'static str,
    formula: &'static str,
    want: Want,
}

const fn c(id: &'static str, formula: &'static str, want: Want) -> Case {
    Case { id, formula, want }
}

use Want::{Bool, Err, Num, Text};

/// Data every case can refer to (entered under en-US):
/// A1:A5 = 10, 20, 30, <blank>, "x"      D1:E3 = a/1, b/2, c/3
const GOLDEN: &[Case] = &[
    // Arithmetic and floating point.
    c("DIFF-001", "=1+2*3", Num(7.0)),
    c("DIFF-002", "=0.1+0.2", Num(0.3)),
    c("DIFF-003", "=2^10", Num(1024.0)),
    c("DIFF-004", "=-2^2", Num(4.0)),
    c("DIFF-005", "=10/4", Num(2.5)),
    c("DIFF-006", "=1/0", Err("#DIV/0!")),
    c("DIFF-007", "=\"a\"+1", Err("#VALUE!")),
    c("DIFF-008", "=\"1\"+1", Num(2.0)),
    // Rounding family: half away from zero, not banker's rounding.
    c("DIFF-010", "=ROUND(2.5,0)", Num(3.0)),
    c("DIFF-011", "=ROUND(-2.5,0)", Num(-3.0)),
    c("DIFF-012", "=ROUND(1234.5678,-2)", Num(1200.0)),
    c("DIFF-013", "=ROUNDUP(-2.1,0)", Num(-3.0)),
    c("DIFF-014", "=ROUNDDOWN(-2.9,0)", Num(-2.0)),
    c("DIFF-015", "=INT(-1.5)", Num(-2.0)),
    c("DIFF-016", "=TRUNC(-1.5)", Num(-1.0)),
    c("DIFF-017", "=MOD(-3,2)", Num(1.0)),
    c("DIFF-018", "=MOD(3,-2)", Num(-1.0)),
    c("DIFF-019", "=MOD(5,0)", Err("#DIV/0!")),
    c("DIFF-020", "=SQRT(16)", Num(4.0)),
    c("DIFF-021", "=SQRT(-1)", Err("#NUM!")),
    c("DIFF-022", "=ABS(-4.25)", Num(4.25)),
    c("DIFF-023", "=POWER(2,0.5)", Num(std::f64::consts::SQRT_2)),
    // Aggregates over a range with a blank and a text cell.
    c("DIFF-030", "=SUM(A1:A5)", Num(60.0)),
    c("DIFF-031", "=AVERAGE(A1:A5)", Num(20.0)),
    c("DIFF-032", "=COUNT(A1:A5)", Num(3.0)),
    c("DIFF-033", "=COUNTA(A1:A5)", Num(4.0)),
    c("DIFF-034", "=COUNTBLANK(A1:A5)", Num(1.0)),
    c("DIFF-035", "=MAX(A1:A5)", Num(30.0)),
    c("DIFF-036", "=MIN(A1:A5)", Num(10.0)),
    c("DIFF-037", "=MEDIAN(1,3,2,4)", Num(2.5)),
    c("DIFF-038", "=SUM()", Err("#VALUE!")),
    c("DIFF-039", "=AVERAGE(D1:D3)", Err("#DIV/0!")),
    // Conditional aggregates.
    c("DIFF-040", "=COUNTIF(A1:A5,\">15\")", Num(2.0)),
    c("DIFF-041", "=SUMIF(A1:A5,\">15\")", Num(50.0)),
    c("DIFF-042", "=AVERAGEIF(A1:A5,\"<25\")", Num(15.0)),
    c("DIFF-043", "=SUMPRODUCT({1,2},{3,4})", Num(11.0)),
    c(
        "DIFF-044",
        "=COUNTIFS(A1:A5,\">5\",A1:A5,\"<25\")",
        Num(2.0),
    ),
    // Statistics.
    c("DIFF-050", "=STDEV.P(2,4,4,4,5,5,7,9)", Num(2.0)),
    c(
        "DIFF-051",
        "=STDEV.S(2,4,4,4,5,5,7,9)",
        Num(2.138_089_935_299_395),
    ),
    c("DIFF-052", "=VAR.P(1,2,3,4)", Num(1.25)),
    // Logic.
    c("DIFF-060", "=IF(A1>5,\"lớn\",\"nhỏ\")", Text("lớn")),
    c("DIFF-061", "=AND(TRUE,FALSE)", Bool(false)),
    c("DIFF-062", "=OR(FALSE,TRUE)", Bool(true)),
    c("DIFF-063", "=XOR(TRUE,TRUE)", Bool(false)),
    c("DIFF-064", "=NOT(0)", Bool(true)),
    c("DIFF-065", "=IFERROR(1/0,\"lỗi\")", Text("lỗi")),
    c("DIFF-066", "=ISERROR(NA())", Bool(true)),
    c("DIFF-067", "=IFS(A1>25,\"a\",A1>5,\"b\")", Text("b")),
    // Lookup.
    c("DIFF-070", "=VLOOKUP(\"b\",D1:E3,2,FALSE)", Num(2.0)),
    c("DIFF-071", "=VLOOKUP(\"z\",D1:E3,2,FALSE)", Err("#N/A")),
    c("DIFF-072", "=INDEX(E1:E3,3)", Num(3.0)),
    c("DIFF-073", "=MATCH(\"c\",D1:D3,0)", Num(3.0)),
    c("DIFF-074", "=XLOOKUP(\"b\",D1:D3,E1:E3)", Num(2.0)),
    c(
        "DIFF-075",
        "=XLOOKUP(\"z\",D1:D3,E1:E3,\"không có\")",
        Text("không có"),
    ),
    c("DIFF-076", "=INDEX(E1:E3,9)", Err("#REF!")),
    c("DIFF-077", "=HLOOKUP(2,{1,2;10,20},2,FALSE)", Num(20.0)),
    // Text, including Vietnamese (precomposed) text.
    c("DIFF-080", "=LEN(\"Nguyễn\")", Num(6.0)),
    c("DIFF-081", "=UPPER(\"đường\")", Text("ĐƯỜNG")),
    c("DIFF-082", "=LOWER(\"ĐỨC\")", Text("đức")),
    c("DIFF-083", "=LEFT(\"Việt Nam\",4)", Text("Việt")),
    c("DIFF-084", "=MID(\"Hà Nội\",4,3)", Text("Nội")),
    c("DIFF-085", "=RIGHT(\"Hà Nội\",3)", Text("Nội")),
    c("DIFF-086", "=CONCAT(\"Hà\",\" \",\"Nội\")", Text("Hà Nội")),
    c("DIFF-087", "=TRIM(\"  a   b  \")", Text("a b")),
    c(
        "DIFF-088",
        "=SUBSTITUTE(\"a-b-c\",\"-\",\"+\")",
        Text("a+b+c"),
    ),
    c("DIFF-089", "=EXACT(\"a\",\"A\")", Bool(false)),
    c("DIFF-090", "=FIND(\"ộ\",\"Hà Nội\")", Num(5.0)),
    c(
        "DIFF-091",
        "=TEXTJOIN(\", \",TRUE,\"a\",\"\",\"b\")",
        Text("a, b"),
    ),
    c(
        "DIFF-092",
        "=PROPER(\"nguyễn văn a\")",
        Text("Nguyễn Văn A"),
    ),
    c("DIFF-093", "=REPT(\"ab\",3)", Text("ababab")),
    c("DIFF-094", "=VALUE(\"12.5\")", Num(12.5)),
    // Dates (1900 date system; serial 45351 = 29 Feb 2024).
    c("DIFF-100", "=DATE(2024,2,29)", Num(45351.0)),
    c("DIFF-101", "=DATE(2023,2,29)", Num(44986.0)),
    c("DIFF-102", "=YEAR(45351)", Num(2024.0)),
    c("DIFF-103", "=MONTH(45351)", Num(2.0)),
    c("DIFF-104", "=DAY(45351)", Num(29.0)),
    c("DIFF-105", "=EOMONTH(DATE(2024,1,15),1)", Num(45351.0)),
    c("DIFF-106", "=WEEKDAY(DATE(2024,1,1))", Num(2.0)),
    c(
        "DIFF-107",
        "=DATEDIF(DATE(2020,1,1),DATE(2024,1,1),\"y\")",
        Num(4.0),
    ),
    c("DIFF-108", "=DATE(2024,3,1)-DATE(2024,2,1)", Num(29.0)),
    c("DIFF-109", "=EDATE(DATE(2024,1,31),1)", Num(45351.0)),
    // Financial.
    c(
        "DIFF-120",
        "=PMT(0.1/12,12,-1000)",
        Num(87.915_887_230_009_29),
    ),
    c("DIFF-121", "=FV(0,10,-100)", Num(1000.0)),
    // Dynamic arrays and LET / LAMBDA.
    c("DIFF-130", "=SUM(SEQUENCE(4))", Num(10.0)),
    c("DIFF-131", "=LET(x,2,x*3)", Num(6.0)),
    c("DIFF-132", "=LAMBDA(x,x+1)(2)", Num(3.0)),
    // Errors and names.
    c("DIFF-140", "=NA()", Err("#N/A")),
    c("DIFF-141", "=KHONGCOHAM(1)", Err("#NAME?")),
    c("DIFF-142", "=ERROR.TYPE(1/0)", Num(2.0)),
];

fn seed(s: &mut vietcell_engine::Session) {
    for (address, text) in [
        ("A1", "10"),
        ("A2", "20"),
        ("A3", "30"),
        ("A5", "x"),
        ("D1", "a"),
        ("D2", "b"),
        ("D3", "c"),
        ("E1", "1"),
        ("E2", "2"),
        ("E3", "3"),
    ] {
        put(s, address, text);
    }
}

fn matches(actual: &Value, want: Want) -> bool {
    match (actual, want) {
        (Value::Number(a), Want::Num(w)) => (a - w).abs() <= 1e-9 * w.abs().max(1.0),
        (Value::Text(a), Want::Text(w)) => a == w,
        (Value::Logical(a), Want::Bool(w)) => *a == w,
        (Value::Error(e), Want::Err(w)) => e.to_string() == w,
        _ => false,
    }
}

#[test]
fn qa_diff_golden_dataset_matches_documented_function_behaviour() {
    let mut s = session("en-US");
    seed(&mut s);
    let mut mismatches = Vec::new();
    for (row, case) in GOLDEN.iter().enumerate() {
        // Column G, one row per case, so every formula sits beside the shared data.
        let address = format!("G{}", row + 1);
        let entered = try_put(&mut s, &address, case.formula);
        let actual = value(&s, &address);
        let ok = entered.outcome.is_complete() && matches(&actual, case.want);
        println!(
            "{} | {} | {:<44} | want {:?} | got {}{}",
            if ok { "PASS" } else { "FAIL" },
            case.id,
            case.formula,
            case.want,
            show(&actual),
            if entered.outcome.is_complete() {
                String::new()
            } else {
                format!(" (entry refused: {:?})", entered.outcome)
            }
        );
        if !ok {
            mismatches.push(format!(
                "{} {} -> {} (want {:?})",
                case.id,
                case.formula,
                show(&actual),
                case.want
            ));
        }
    }
    println!(
        "QA-DIFF summary: {} cases, {} pass, {} fail",
        GOLDEN.len(),
        GOLDEN.len() - mismatches.len(),
        mismatches.len()
    );
    assert!(
        mismatches.is_empty(),
        "{} golden case(s) differ:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

/// QA-DIFF-200: a dependent formula follows its precedents after an edit, in automatic mode.
#[test]
fn qa_diff_dependents_follow_an_edit_in_automatic_mode() {
    let mut s = session("en-US");
    put(&mut s, "A1", "2");
    put(&mut s, "A2", "=A1*10");
    put(&mut s, "A3", "=A2+A1");
    put(&mut s, "A1", "5");
    assert_eq!(value(&s, "A2"), Value::Number(50.0));
    assert_eq!(value(&s, "A3"), Value::Number(55.0));
}

/// QA-DIFF-201: in manual mode a dependent keeps its old value until recalculation, then
/// matches what automatic mode would have produced.
#[test]
fn qa_diff_manual_mode_defers_until_recalculate() {
    use vietcell_engine::cmd::{ParamValue, ParamValues};
    let mut s = session("en-US");
    put(&mut s, "A1", "2");
    put(&mut s, "A2", "=A1*10");
    ok(
        &mut s,
        "formula.calculationMode",
        ParamValues::new().with("mode", ParamValue::Choice("manual".into())),
    );
    put(&mut s, "A1", "7");
    assert_eq!(
        value(&s, "A2"),
        Value::Number(20.0),
        "manual mode keeps the previous result until F9"
    );
    ok(&mut s, "formula.recalculate", ParamValues::new());
    assert_eq!(value(&s, "A2"), Value::Number(70.0));
}

/// QA-DIFF-202: a circular reference is reported, never answered with a made-up number, and
/// never hangs or crashes.
#[test]
fn qa_diff_circular_reference_is_reported_not_computed() {
    let mut s = session("en-US");
    put(&mut s, "A1", "=B1+1");
    let outcome = try_put(&mut s, "B1", "=A1+1");
    let text = format!("{outcome:?}");
    assert!(
        text.contains("Circular") || text.contains("vòng"),
        "entering the second half of a cycle must warn about it: {text}"
    );
    assert!(
        !matches!(value(&s, "A1"), Value::Number(_)),
        "a cell in a cycle must not show a computed number: {}",
        show(&value(&s, "A1"))
    );
}
