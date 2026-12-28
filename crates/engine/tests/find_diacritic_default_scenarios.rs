#![cfg(test)]
//! Independent QA scenario tests for `fix-find-diacritic-default` (defect RT-EDIT-04).
//!
//! Written from the approved proposal and the delta of `localization/text-services`,
//! requirement "Diacritic-insensitive matching is opt-in", before implementation. Every test
//! drives `edit.find`, `edit.findAll` and `edit.replace` through `Session::execute`, the same
//! entry point the command line, scripts and the automation gateway use.
//!
//! One fixture is used throughout: A1 `Má`, A2 `Mà`, A3 `Ma`, and the query is exactly `Ma`
//! (same case as A3), so letter case can never be the reason a cell matches or not.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_model::Workbook;

const FIXTURE: [(&str, &str); 3] = [("A1", "Má"), ("A2", "Mà"), ("A3", "Ma")];

fn session(locale: &str) -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    run_ok(&mut s, "file.new", ParamValues::new());
    run_ok(
        &mut s,
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text(locale.to_owned())),
    );
    s
}

fn fixture_session() -> Session {
    let mut s = session("vi-VN");
    for (address, text) in FIXTURE {
        put(&mut s, address, text);
    }
    s
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let outcome = s.execute(id, params);
    assert!(
        outcome.outcome.is_complete(),
        "{id} must succeed: {outcome:?}"
    );
    outcome
}

fn cell(text: &str) -> CellAddr {
    text.parse().expect("a cell address")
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

fn fixture_texts(s: &Session) -> Vec<String> {
    FIXTURE
        .iter()
        .map(|(address, _)| text_at(s, address))
        .collect()
}

fn active_cell(s: &Session) -> CellAddr {
    s.active_document()
        .expect("a document")
        .selection()
        .active_cell
}

fn found(outcome: &cmd::Outcome) -> String {
    match outcome {
        cmd::Outcome::DoneWithText { text, .. } => text.clone(),
        other => panic!("expected a text answer, got {other:?}"),
    }
}

/// Splits a find-all answer such as `2 A1 A2` into its count and its cell list.
fn matches(outcome: &cmd::Outcome) -> (usize, Vec<String>) {
    let text = found(outcome);
    let mut parts = text.split_whitespace();
    let count = parts
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("a find-all answer starts with a count: {text:?}"));
    (count, parts.map(str::to_owned).collect())
}

fn query(text: &str) -> ParamValues {
    ParamValues::new().with("query", ParamValue::Text(text.into()))
}

fn replace_params(ignore: Option<bool>) -> ParamValues {
    let params = query("Ma").with("replacement", ParamValue::Text("Bo".into()));
    match ignore {
        Some(flag) => params.with("ignoreAccents", ParamValue::Logical(flag)),
        None => params,
    }
}

/// Builds parameters the way the command line, scripts and the automation gateway do: from
/// name/text pairs checked against the command's declared schema.
fn from_text(s: &Session, id: &str, pairs: &[(&str, &str)]) -> ParamValues {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| panic!("{id} is registered"));
    ParamValues::from_text(spec.params, pairs.iter().copied())
        .unwrap_or_else(|e| panic!("{id} accepts {pairs:?}: {e:?}"))
}

/// An omitted option must never be reported as applied with the value "on".
fn assert_no_default_ignores_accents(id: &str, outcome: &CommandOutcome) {
    for applied in &outcome.defaults {
        if applied.name == "ignoreAccents" {
            assert_ne!(
                applied.value,
                ParamValue::Logical(true),
                "{id} reported ignoreAccents = true as the default it applied: {outcome:?}",
            );
        }
    }
}

/// Runs `edit.find` four times and records where the cursor landed each time.
fn find_walk(s: &mut Session, params: &ParamValues) -> Vec<(cmd::Outcome, CellAddr)> {
    (0..4)
        .map(|_| {
            let outcome = s.execute("edit.find", params.clone());
            (outcome.outcome, active_cell(s))
        })
        .collect()
}

// Scenario: Default matching distinguishes words -- edit.findAll with the default setting.
#[test]
fn find_all_with_the_default_setting_does_not_match_the_diacritic_words() {
    let mut s = fixture_session();
    let outcome = s.execute("edit.findAll", query("Ma"));
    let (count, cells) = matches(&outcome.outcome);
    assert!(
        cells.contains(&"A3".to_owned()),
        "Ma itself matches: {cells:?}"
    );
    assert!(
        !cells.contains(&"A1".to_owned()),
        "Má is a different word and must not match by default: {cells:?}",
    );
    assert!(
        !cells.contains(&"A2".to_owned()),
        "Mà is a different word and must not match by default: {cells:?}",
    );
    assert_eq!(count, 1, "only one cell holds Ma: {outcome:?}");
}

// Scenario: Default matching distinguishes words -- edit.find with the default setting.
// Find wraps from the current cell, so the walk only ever lands on A3.
#[test]
fn find_with_the_default_setting_only_lands_on_the_undiacritic_word() {
    let mut s = fixture_session();
    let walk = find_walk(&mut s, &query("Ma"));
    for (step, (outcome, at)) in walk.iter().enumerate() {
        assert!(outcome.is_complete(), "find step {step}: {outcome:?}");
        assert_eq!(
            *at,
            cell("A3"),
            "find step {step} landed on {at}; Má and Mà must not match by default",
        );
    }
    assert_eq!(
        fixture_texts(&s),
        ["Má", "Mà", "Ma"],
        "find changes nothing"
    );
}

// Scenario: Replace leaves words with other diacritics alone by default.
#[test]
fn replace_with_the_default_setting_changes_only_the_exact_word() {
    let mut s = fixture_session();
    let outcome = s.execute("edit.replace", replace_params(None));
    assert!(outcome.outcome.is_complete(), "{outcome:?}");
    assert_eq!(
        found(&outcome.outcome),
        "1",
        "the result reports one replacement: {outcome:?}",
    );
    assert_eq!(text_at(&s, "A3"), "Bo", "the cell holding Ma changes");
    assert_eq!(text_at(&s, "A1"), "Má", "Má is unchanged");
    assert_eq!(text_at(&s, "A2"), "Mà", "Mà is unchanged");
}

// Scenario: Opt-in matching finds both -- edit.findAll and edit.find with the option on.
#[test]
fn opting_in_finds_the_word_with_and_without_diacritics() {
    let mut s = fixture_session();
    let on = query("Ma").with("ignoreAccents", ParamValue::Logical(true));

    let outcome = s.execute("edit.findAll", on.clone());
    let (count, cells) = matches(&outcome.outcome);
    for address in ["A1", "A2", "A3"] {
        assert!(
            cells.contains(&address.to_owned()),
            "with ignore-diacritics on, {address} matches: {cells:?}",
        );
    }
    assert_eq!(count, 3, "{outcome:?}");

    let landed: Vec<CellAddr> = find_walk(&mut s, &on)
        .into_iter()
        .map(|(_, at)| at)
        .collect();
    for address in ["A1", "A2", "A3"] {
        assert!(
            landed.contains(&cell(address)),
            "with ignore-diacritics on, find reaches {address}: {landed:?}",
        );
    }
}

// Scenario: Opt-in matching finds both -- replace with the option on still reaches every
// spelling, and the whole replace undoes in one step.
#[test]
fn opting_in_replace_changes_every_spelling_and_undoes_in_one_step() {
    let mut s = fixture_session();
    let outcome = s.execute("edit.replace", replace_params(Some(true)));
    assert!(outcome.outcome.is_complete(), "{outcome:?}");
    assert_eq!(found(&outcome.outcome), "3", "{outcome:?}");
    assert_eq!(fixture_texts(&s), ["Bo", "Bo", "Bo"]);

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(
        fixture_texts(&s),
        ["Má", "Mà", "Ma"],
        "one undo restores all three",
    );
}

// Scenario: Formula lookups are unaffected by the interface option. A find with
// ignore-diacritics on runs first; lookups evaluated afterwards stay diacritic-sensitive, and
// the next find without the option is diacritic-sensitive too (not a global mode).
#[test]
fn lookups_stay_diacritic_sensitive_after_an_opt_in_find() {
    let mut s = session("en-US");
    for (address, text) in FIXTURE {
        put(&mut s, address, text);
    }
    put(&mut s, "B1", "10");
    put(&mut s, "B2", "20");
    put(&mut s, "B3", "30");

    let opt_in = s.execute(
        "edit.findAll",
        query("Ma").with("ignoreAccents", ParamValue::Logical(true)),
    );
    assert_eq!(
        matches(&opt_in.outcome).0,
        3,
        "the opt-in find did run: {opt_in:?}"
    );

    put(&mut s, "D1", "=MATCH(\"Ma\",A1:A3,0)");
    put(&mut s, "D2", "=VLOOKUP(\"Ma\",A1:B3,2,FALSE)");
    assert_eq!(
        value_at(&s, "D1"),
        Value::Number(3.0),
        "MATCH finds Ma in A3, not Má in A1",
    );
    assert_eq!(
        value_at(&s, "D2"),
        Value::Number(30.0),
        "VLOOKUP returns the row of Ma, not of Má",
    );

    let after = s.execute("edit.findAll", query("Ma"));
    let (count, cells) = matches(&after.outcome);
    assert_eq!(
        (count, cells.clone()),
        (1, vec!["A3".to_owned()]),
        "the opt-in find left no global mode behind: {after:?}",
    );
}

// Scenario: A command call that omits the option is diacritic-sensitive -- edit.findAll.
#[test]
fn find_all_call_omitting_the_option_matches_as_if_it_were_off() {
    let mut omitted = fixture_session();
    let mut off = fixture_session();
    let params = from_text(&omitted, "edit.findAll", &[("query", "Ma")]);
    let explicit = from_text(
        &off,
        "edit.findAll",
        &[("query", "Ma"), ("ignoreAccents", "false")],
    );

    let a = omitted.execute("edit.findAll", params);
    let b = off.execute("edit.findAll", explicit);
    assert_no_default_ignores_accents("edit.findAll", &a);
    assert_eq!(
        matches(&b.outcome),
        (1, vec!["A3".to_owned()]),
        "explicit off: {b:?}"
    );
    assert_eq!(
        a.outcome, b.outcome,
        "omitting ignoreAccents must behave exactly as ignoreAccents=false",
    );
}

// Scenario: A command call that omits the option is diacritic-sensitive -- edit.find.
#[test]
fn find_call_omitting_the_option_matches_as_if_it_were_off() {
    let mut omitted = fixture_session();
    let mut off = fixture_session();
    let params = from_text(&omitted, "edit.find", &[("query", "Ma")]);
    let explicit = from_text(
        &off,
        "edit.find",
        &[("query", "Ma"), ("ignoreAccents", "false")],
    );

    let first = omitted.execute("edit.find", params.clone());
    assert_no_default_ignores_accents("edit.find", &first);
    let mut a = vec![(first.outcome, active_cell(&omitted))];
    a.extend(find_walk(&mut omitted, &params).into_iter().take(3));
    let b = find_walk(&mut off, &explicit);

    assert!(
        b.iter().all(|(_, at)| *at == cell("A3")),
        "explicit off only reaches A3: {b:?}",
    );
    assert_eq!(
        a, b,
        "omitting ignoreAccents must walk exactly like ignoreAccents=false",
    );
}

// Scenario: A command call that omits the option is diacritic-sensitive -- edit.replace.
#[test]
fn replace_call_omitting_the_option_matches_as_if_it_were_off() {
    let mut omitted = fixture_session();
    let mut off = fixture_session();
    let params = from_text(
        &omitted,
        "edit.replace",
        &[("query", "Ma"), ("replacement", "Bo")],
    );
    let explicit = from_text(
        &off,
        "edit.replace",
        &[
            ("query", "Ma"),
            ("replacement", "Bo"),
            ("ignoreAccents", "false"),
        ],
    );

    let a = omitted.execute("edit.replace", params);
    let b = off.execute("edit.replace", explicit);
    assert_no_default_ignores_accents("edit.replace", &a);
    assert_eq!(found(&b.outcome), "1", "explicit off: {b:?}");
    assert_eq!(fixture_texts(&off), ["Má", "Mà", "Bo"]);
    assert_eq!(
        a.outcome, b.outcome,
        "omitting ignoreAccents must report exactly as ignoreAccents=false",
    );
    assert_eq!(
        fixture_texts(&omitted),
        fixture_texts(&off),
        "omitting ignoreAccents must edit exactly the cells ignoreAccents=false edits",
    );
}
