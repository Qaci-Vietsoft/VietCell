#![cfg(test)]
//! `data.sort`, through `Session::execute`.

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

fn read(s: &Session, address: &str) -> Value {
    let book = s
        .active_document()
        .and_then(|d| d.content().as_any().downcast_ref::<Workbook>())
        .expect("a workbook");
    let sheet = book.sheets().first().expect("a sheet");
    sheet.cells.get(cell(address)).cached_value().clone()
}

fn text_at(s: &Session, address: &str) -> String {
    match read(s, address) {
        Value::Text(text) => text,
        other => panic!("{address} holds {other:?}, not text"),
    }
}

fn number_at(s: &Session, address: &str) -> f64 {
    match read(s, address) {
        Value::Number(n) => n,
        other => panic!("{address} holds {other:?}, not a number"),
    }
}

fn sort(s: &mut Session, params: ParamValues) -> cmd::Outcome {
    s.execute("data.sort", params).outcome
}

fn keys(keys: &str, range: &str) -> ParamValues {
    ParamValues::new()
        .with("keys", ParamValue::Text(keys.into()))
        .with("range", ParamValue::Text(range.into()))
}

/// Task 7.8's first clause: keys apply in order, with ties broken by the next.
#[test]
fn keys_apply_in_order_with_ties_broken_by_the_next() {
    let mut s = session();
    // Two departments, each with two people; the second key decides inside a department.
    for (at, value) in [
        ("A1", "Kinh doanh"),
        ("B1", "2"),
        ("A2", "Ke toan"),
        ("B2", "9"),
        ("A3", "Kinh doanh"),
        ("B3", "1"),
        ("A4", "Ke toan"),
        ("B4", "4"),
    ] {
        put(&mut s, at, value);
    }

    let outcome = sort(&mut s, keys("A:asc,B:asc", "A1:B4"));
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(text_at(&s, "A1"), "Ke toan");
    assert_eq!(
        number_at(&s, "B1"),
        4.0,
        "the smaller of the two Ke toan rows"
    );
    assert_eq!(text_at(&s, "A2"), "Ke toan");
    assert_eq!(number_at(&s, "B2"), 9.0);
    assert_eq!(text_at(&s, "A3"), "Kinh doanh");
    assert_eq!(number_at(&s, "B3"), 1.0);
    assert_eq!(text_at(&s, "A4"), "Kinh doanh");
    assert_eq!(number_at(&s, "B4"), 2.0);
}

/// The second key's direction is its own: ascending on the first, descending on the second.
#[test]
fn each_key_carries_its_own_direction() {
    let mut s = session();
    for (at, value) in [
        ("A1", "b"),
        ("B1", "1"),
        ("A2", "a"),
        ("B2", "1"),
        ("A3", "a"),
        ("B3", "2"),
    ] {
        put(&mut s, at, value);
    }
    assert!(sort(&mut s, keys("A:asc,B:desc", "A1:B3")).is_complete());
    assert_eq!(text_at(&s, "A1"), "a");
    assert_eq!(number_at(&s, "B1"), 2.0, "descending inside the a group");
    assert_eq!(text_at(&s, "A2"), "a");
    assert_eq!(number_at(&s, "B2"), 1.0);
    assert_eq!(text_at(&s, "A3"), "b");
}

/// Task 7.8's second clause: Vietnamese names order by vi-VN collation, and the result says
/// which collation that was.
#[test]
fn vietnamese_names_order_by_vietnamese_collation_and_the_locale_is_reported() {
    let mut s = session();
    // Chosen so the two collations genuinely disagree, which `Đinh` vs `Dương` does not:
    // U+0110 sorts after D by character code too, so that pair proves nothing.
    //
    // `Á` and `Ư` are the letters a and u carrying marks, so Vietnamese order puts Ánh among
    // the a's (before Bình) and Ước among the u's (before Vân). By character code both sit far
    // above the ASCII letters -- á is U+00E1, ư is U+01B0 -- so code-point order puts them
    // last, which is the wrong answer this test exists to catch.
    for (at, value) in [("A1", "Vân"), ("A2", "Ánh"), ("A3", "Bình"), ("A4", "Ước")] {
        put(&mut s, at, value);
    }
    let outcome = sort(&mut s, keys("A:asc", "A1:A4"));
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(
        [
            text_at(&s, "A1"),
            text_at(&s, "A2"),
            text_at(&s, "A3"),
            text_at(&s, "A4"),
        ],
        [
            "Ánh".to_owned(),
            "Bình".to_owned(),
            "Ước".to_owned(),
            "Vân".to_owned(),
        ],
        "Vietnamese order reads a, b, ..., u, ư, v; code-point order would have put Ánh and \
         Ước after Vân",
    );

    let reported: Vec<String> = outcome
        .warnings()
        .iter()
        .map(|w| format!("{} {}", w.message, w.about.clone().unwrap_or_default()))
        .collect();
    assert!(
        reported.iter().any(|line| line.contains("vi-VN")),
        "the collation used is part of the result, since another one gives another order: \
         {reported:?}",
    );
}

/// Task 7.8's third clause, first half: a one-column selection inside a wider block prompts
/// rather than quietly sorting one column out of alignment with its rows.
#[test]
fn a_column_inside_a_wider_block_prompts_instead_of_sorting_silently() {
    let mut s = session();
    for (at, value) in [
        ("A1", "b"),
        ("B1", "giữ cùng hàng"),
        ("A2", "a"),
        ("B2", "cũng vậy"),
    ] {
        put(&mut s, at, value);
    }
    let outcome = sort(&mut s, keys("A:asc", "A1:A2"));
    assert!(
        !outcome.is_complete(),
        "a wider block must be reported, not guessed at: {outcome:?}",
    );
    assert_eq!(text_at(&s, "A1"), "b", "and nothing moved");
    assert_eq!(text_at(&s, "A2"), "a");
    let message = format!("{outcome:?}");
    assert!(
        message.contains("expand"),
        "the message has to say how to answer: {message}",
    );
}

/// The same clause, second half: declining to expand sorts the column alone and reports the
/// narrower effect rather than leaving the caller to discover it.
#[test]
fn declining_to_expand_sorts_the_column_alone_and_reports_the_effect() {
    let mut s = session();
    for (at, value) in [
        ("A1", "b"),
        ("B1", "hàng của b"),
        ("A2", "a"),
        ("B2", "hàng của a"),
    ] {
        put(&mut s, at, value);
    }
    let outcome = sort(
        &mut s,
        keys("A:asc", "A1:A2").with("expand", ParamValue::Choice("no".into())),
    );
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(text_at(&s, "A1"), "a", "the column alone was sorted");
    assert_eq!(text_at(&s, "A2"), "b");
    assert_eq!(
        text_at(&s, "B1"),
        "hàng của b",
        "and column B deliberately stayed put, which is what makes the warning necessary",
    );

    let warned = outcome
        .warnings()
        .iter()
        .any(|w| w.message.contains("no longer line up"));
    assert!(
        warned,
        "the row-breaking effect must be reported: {:?}",
        outcome.warnings(),
    );
}

/// Accepting the expansion moves whole rows, so every column stays with its own row.
#[test]
fn expanding_moves_whole_rows() {
    let mut s = session();
    for (at, value) in [
        ("A1", "b"),
        ("B1", "hàng của b"),
        ("A2", "a"),
        ("B2", "hàng của a"),
    ] {
        put(&mut s, at, value);
    }
    let outcome = sort(
        &mut s,
        keys("A:asc", "A1:A2").with("expand", ParamValue::Choice("yes".into())),
    );
    assert!(outcome.is_complete(), "{outcome:?}");
    assert_eq!(text_at(&s, "A1"), "a");
    assert_eq!(text_at(&s, "B1"), "hàng của a", "B travelled with its row");
    assert_eq!(text_at(&s, "A2"), "b");
    assert_eq!(text_at(&s, "B2"), "hàng của b");
}

/// A header row is a label, not data: it stays at the top.
#[test]
fn a_header_row_stays_where_it_is() {
    let mut s = session();
    for (at, value) in [("A1", "Tên"), ("A2", "b"), ("A3", "a")] {
        put(&mut s, at, value);
    }
    assert!(
        sort(
            &mut s,
            keys("A:asc", "A1:A3").with("headerRow", ParamValue::Logical(true))
        )
        .is_complete()
    );
    assert_eq!(text_at(&s, "A1"), "Tên");
    assert_eq!(text_at(&s, "A2"), "a");
    assert_eq!(text_at(&s, "A3"), "b");
}

/// One sort is one undo step, however many rows moved.
#[test]
fn a_sort_undoes_in_one_step() {
    let mut s = session();
    for (at, value) in [("A1", "c"), ("A2", "a"), ("A3", "b")] {
        put(&mut s, at, value);
    }
    assert!(sort(&mut s, keys("A:asc", "A1:A3")).is_complete());
    assert_eq!(text_at(&s, "A1"), "a");

    s.execute("history.undo", ParamValues::new());
    assert_eq!(text_at(&s, "A1"), "c", "one undo restores the whole sort");
    assert_eq!(text_at(&s, "A2"), "a");
    assert_eq!(text_at(&s, "A3"), "b");
}

/// A key naming a column outside the sorted block is refused by name, not clamped to one
/// inside it: a clamp would sort by a column nobody asked for.
#[test]
fn a_key_outside_the_block_is_refused_by_name() {
    let mut s = session();
    put(&mut s, "A1", "a");
    put(&mut s, "A2", "b");
    let outcome = sort(&mut s, keys("D:asc", "A1:A2"));
    assert!(!outcome.is_complete(), "{outcome:?}");
    assert!(format!("{outcome:?}").contains('D'), "{outcome:?}");
}

#[test]
fn a_direction_that_is_not_asc_or_desc_is_refused() {
    let mut s = session();
    put(&mut s, "A1", "a");
    put(&mut s, "A2", "b");
    assert!(!sort(&mut s, keys("A:upwards", "A1:A2")).is_complete());
    assert!(
        !sort(&mut s, keys("", "A1:A2")).is_complete(),
        "no key at all"
    );
}
