#![cfg(test)]
//! `edit.findAll` and `edit.replace`, through `Session::execute`.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    s.execute("file.new", ParamValues::new());
    s
}

fn cell(text: &str) -> CellAddr {
    text.parse().expect("a cell address")
}

fn put(s: &mut Session, address: &str, text: &str) {
    let outcome = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        outcome.outcome.is_complete(),
        "{address} = {text}: {outcome:?}"
    );
}

fn value_at(s: &Session, address: &str) -> Value {
    let book = s
        .active_document()
        .and_then(|d| d.content().as_any().downcast_ref::<Workbook>())
        .expect("a workbook");
    let sheet = book.sheets().first().expect("a sheet");
    sheet.cells.get(cell(address)).cached_value().clone()
}

fn text_at(s: &Session, address: &str) -> String {
    match value_at(s, address) {
        Value::Text(text) => text,
        other => panic!("{address} holds {other:?}, not text"),
    }
}

fn find_all(s: &mut Session, params: ParamValues) -> cmd::Outcome {
    s.execute("edit.findAll", params).outcome
}

fn replace(s: &mut Session, params: ParamValues) -> cmd::Outcome {
    s.execute("edit.replace", params).outcome
}

fn found(outcome: &cmd::Outcome) -> String {
    match outcome {
        cmd::Outcome::DoneWithText { text, .. } => text.clone(),
        other => panic!("expected matches, got {other:?}"),
    }
}

/// Task 7.10's first clause: ignoring diacritics changes which Vietnamese spellings match.
#[test]
fn ignoring_accents_changes_which_vietnamese_spellings_match() {
    let mut s = session();
    put(&mut s, "A1", "Hà Nội");
    put(&mut s, "A2", "Ha Noi");
    put(&mut s, "A3", "Huế");

    // Accent-insensitive: the unaccented query reaches the accented cell, which is the whole
    // point -- two people typing the same name must find each other's rows.
    let loose = find_all(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("ha noi".into()))
            .with("ignoreAccents", ParamValue::Logical(true)),
    );
    let loose = found(&loose);
    assert!(loose.contains("A1"), "{loose}");
    assert!(loose.contains("A2"), "{loose}");
    assert!(!loose.contains("A3"), "{loose}");

    // Exact: the same query now reaches only the cell spelled that way.
    let strict = find_all(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("ha noi".into()))
            .with("ignoreAccents", ParamValue::Logical(false)),
    );
    let strict = found(&strict);
    assert!(strict.contains("A2"), "{strict}");
    assert!(
        !strict.contains("A1"),
        "turning accents back on must stop matching Hà Nội: {strict}",
    );
}

/// Task 7.10's third clause: searching what cells store finds a function name in a cell whose
/// displayed value does not contain it.
#[test]
fn searching_formulas_finds_a_function_name_the_displayed_value_lacks() {
    let mut s = session();
    put(&mut s, "A1", "2");
    put(&mut s, "A2", "3");
    put(&mut s, "B1", "=SUM(A1:A2)");

    // The cell displays its result, so a search over displayed text cannot see SUM.
    let shown = find_all(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("SUM".into()))
            .with("searchFormulas", ParamValue::Logical(false)),
    );
    assert!(
        !shown.is_complete(),
        "nothing displays the word SUM, so a displayed-text search must find nothing: {shown:?}",
    );

    // Searching what is stored finds it.
    let stored = find_all(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("SUM".into()))
            .with("searchFormulas", ParamValue::Logical(true)),
    );
    let stored = found(&stored);
    assert!(
        stored.contains("B1"),
        "the formula's source holds SUM: {stored}",
    );
}

/// Task 7.10's second clause: replacing across two hundred cells undoes in one step.
#[test]
fn replacing_two_hundred_cells_undoes_in_one_step() {
    let mut s = session();
    for row in 1..=200 {
        put(&mut s, &format!("A{row}"), "Ha Noi");
    }

    let outcome = replace(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("Ha Noi".into()))
            .with("replacement", ParamValue::Text("Hà Nội".into())),
    );
    assert!(outcome.is_complete(), "{outcome:?}");
    assert_eq!(
        found(&outcome),
        "200",
        "the count replaced is the answer the caller reads",
    );
    assert_eq!(text_at(&s, "A1"), "Hà Nội");
    assert_eq!(text_at(&s, "A200"), "Hà Nội");

    s.execute("history.undo", ParamValues::new());
    assert_eq!(
        text_at(&s, "A1"),
        "Ha Noi",
        "one undo restores all two hundred, not the last one",
    );
    assert_eq!(text_at(&s, "A200"), "Ha Noi");
}

/// Replace rewrites text; a formula that merely displays a match is reported, not edited.
/// Replacing inside `=SUM(A1:A2)` would change what the cell computes, not how it reads.
#[test]
fn a_formula_matching_its_displayed_value_is_reported_rather_than_rewritten() {
    let mut s = session();
    put(&mut s, "A1", "5");
    put(&mut s, "B1", "=A1");

    let outcome = replace(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("5".into()))
            .with("replacement", ParamValue::Text("6".into())),
    );
    assert!(
        !outcome.is_complete(),
        "nothing was a text cell, so this is not a plain success: {outcome:?}",
    );
    assert_eq!(
        value_at(&s, "A1"),
        Value::Number(5.0),
        "the number cell was left alone",
    );
    let reported = format!("{outcome:?}");
    assert!(
        reported.contains("Formula cells") || reported.contains("number"),
        "what was skipped has to be said: {reported}",
    );
}

/// A range confines the replace: cells outside it keep their text even when they match.
#[test]
fn a_range_confines_the_replace_to_itself() {
    let mut s = session();
    put(&mut s, "A1", "cũ");
    put(&mut s, "A2", "cũ");
    put(&mut s, "B1", "cũ");

    let outcome = replace(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("cũ".into()))
            .with("replacement", ParamValue::Text("mới".into()))
            .with("range", ParamValue::Text("A1:A2".into())),
    );
    assert!(outcome.is_complete(), "{outcome:?}");
    assert_eq!(text_at(&s, "A1"), "mới");
    assert_eq!(text_at(&s, "A2"), "mới");
    assert_eq!(text_at(&s, "B1"), "cũ", "B1 was outside the range");
}

/// A search that matches nothing says so rather than reporting an empty success.
#[test]
fn a_search_matching_nothing_is_not_reported_as_success() {
    let mut s = session();
    put(&mut s, "A1", "Hà Nội");
    let outcome = find_all(
        &mut s,
        ParamValues::new().with("query", ParamValue::Text("Đà Lạt".into())),
    );
    assert!(!outcome.is_complete(), "{outcome:?}");

    let replaced = replace(
        &mut s,
        ParamValues::new()
            .with("query", ParamValue::Text("Đà Lạt".into()))
            .with("replacement", ParamValue::Text("x".into())),
    );
    assert!(!replaced.is_complete(), "{replaced:?}");
    assert_eq!(text_at(&s, "A1"), "Hà Nội", "and nothing was touched");
}

#[test]
fn an_empty_query_is_refused_rather_than_matching_everything() {
    let mut s = session();
    put(&mut s, "A1", "x");
    assert!(
        !find_all(
            &mut s,
            ParamValues::new().with("query", ParamValue::Text("".into()))
        )
        .is_complete()
    );
    assert!(
        !replace(
            &mut s,
            ParamValues::new()
                .with("query", ParamValue::Text("".into()))
                .with("replacement", ParamValue::Text("y".into()))
        )
        .is_complete()
    );
    assert_eq!(text_at(&s, "A1"), "x");
}
