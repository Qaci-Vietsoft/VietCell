#![cfg(test)]
//! Independent QA scenario tests for `fix-cut-paste-moves-cells` (defect RT-EDIT-07).
//!
//! Written from the proposal and delta spec of `openspec/changes/fix-cut-paste-moves-cells`
//! (requirement "Copy and cut capture a complete picture of a range" in
//! `engine/editing-operations`) before any implementation existed. The tests observe state only
//! through registered commands and the public model API.
//!
//! The implementation must not alter, ignore or disable these tests.
//!
//! Formula sources are compared after normalising: a leading `=`, `$` anchors, sheet-name quotes
//! and whitespace are removed and letters are upper-cased, so `'Dich'!$B$2+1` and `Dich!B2+1`
//! compare equal. The spec fixes where a reference points, not how it is spelled.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamSpec, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

const NOTE_TEXT: &str = "Ghi chú: số liệu quý I";
const TARGET_SHEET: &str = "Dich";

// ---------------------------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------------------------

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    run_ok(&mut s, "file.new", ParamValues::new());
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as a cell address: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
    o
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

/// Select `range` (a cell or `A1:C3`) on the active sheet, with its first cell active.
fn select(s: &mut Session, range: &str) {
    let first = range.split(':').next().unwrap_or(range);
    run_ok(
        s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(first)))
            .with("range", ParamValue::Text(range.into())),
    );
}

fn add_note(s: &mut Session, address: &str, text: &str) {
    select(s, address);
    run_ok(
        s,
        "insert.note",
        ParamValues::new().with("text", ParamValue::Text(text.into())),
    );
}

fn add_sheet(s: &mut Session, name: &str) {
    run_ok(
        s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text(name.into())),
    );
}

fn activate(s: &mut Session, name: &str) {
    run_ok(
        s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text(name.into())),
    );
}

fn cut(s: &mut Session, range: &str) -> CommandOutcome {
    select(s, range);
    s.execute("edit.cut", ParamValues::new())
}

fn copy(s: &mut Session, range: &str) {
    select(s, range);
    run_ok(s, "edit.copy", ParamValues::new());
}

fn paste_at(s: &mut Session, address: &str) -> CommandOutcome {
    select(s, address);
    s.execute("edit.paste", ParamValues::new())
}

fn undo(s: &mut Session) {
    run_ok(s, "history.undo", ParamValues::new());
}

fn book(s: &Session) -> &Workbook {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be a Workbook"),
    }
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

fn first_sheet(s: &Session) -> &Sheet {
    match book(s).sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    }
}

fn first_sheet_name(s: &Session) -> String {
    first_sheet(s).name().to_owned()
}

fn sheet<'a>(s: &'a Session, name: &str) -> &'a Sheet {
    match book(s).sheet_named(name) {
        Some(sheet) => sheet,
        None => unreachable!("sheet `{name}` must exist"),
    }
}

/// The cached value of `address` on the first sheet.
fn value(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn value_on(s: &Session, sheet_name: &str, address: &str) -> Value {
    sheet(s, sheet_name)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn formula_in(sheet: &Sheet, address: &str) -> Option<String> {
    match &sheet.cells.get(cell(address)).content {
        CellContent::Formula { source, .. } => Some(source.clone()),
        _ => None,
    }
}

/// The formula source of `address` on the first sheet, if it holds a formula.
fn formula(s: &Session, address: &str) -> Option<String> {
    formula_in(first_sheet(s), address)
}

fn formula_on(s: &Session, sheet_name: &str, address: &str) -> Option<String> {
    formula_in(sheet(s, sheet_name), address)
}

/// Normalised formula text: no leading `=`, no `$`, no quotes, no whitespace, upper case.
fn norm(text: &str) -> String {
    text.trim_start_matches('=')
        .chars()
        .filter(|c| !matches!(c, '$' | '\'') && !c.is_whitespace())
        .collect::<String>()
        .to_uppercase()
}

fn norm_formula(s: &Session, address: &str) -> Option<String> {
    formula(s, address).map(|f| norm(&f))
}

fn note_text(s: &Session, address: &str) -> Option<String> {
    first_sheet(s)
        .notes
        .get(&cell(address))
        .map(|n| n.text.clone())
}

fn is_blank(s: &Session, address: &str) -> bool {
    matches!(
        first_sheet(s).cells.get(cell(address)).content,
        CellContent::Value(Value::Blank)
    )
}

/// What a command must not change: every sheet (cells, notes, threads, links …) and every name.
fn snapshot(s: &Session) -> (Vec<Sheet>, Vec<vietcell_model::workbook::DefinedName>) {
    (book(s).sheets().to_vec(), book(s).names.clone())
}

/// The declared parameter schema of a registered command.
fn schema_of(s: &Session, id: &str) -> &'static [ParamSpec] {
    match s.registry().resolve(id) {
        Some((spec, _)) => spec.params,
        None => panic!("command `{id}` is not registered in the workbook registry"),
    }
}

/// Build parameters from (candidate names, candidate values) pairs against `id`'s schema.
fn params_for(s: &Session, id: &str, wanted: &[(&[&str], &[&str])]) -> ParamValues {
    let schema = schema_of(s, id);
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for (names, values) in wanted {
        let Some(spec) = schema.iter().find(|p| names.contains(&p.name)) else {
            let declared: Vec<&str> = schema.iter().map(|p| p.name).collect();
            panic!("`{id}` must declare one of {names:?}; it declares {declared:?}");
        };
        let chosen = match spec.kind {
            ParamKind::Choice => {
                match values.iter().find_map(|v| {
                    spec.choices
                        .iter()
                        .copied()
                        .find(|c| c.eq_ignore_ascii_case(v))
                }) {
                    Some(choice) => choice,
                    None => panic!(
                        "parameter `{}` of `{id}` offers none of {values:?}; choices {:?}",
                        spec.name, spec.choices
                    ),
                }
            }
            _ => values.first().copied().unwrap_or_default(),
        };
        pairs.push((spec.name, chosen));
    }
    match ParamValues::from_text(schema, pairs) {
        Ok(p) => p,
        Err(e) => panic!("parameters for `{id}` must parse against its schema: {e}"),
    }
}

/// A registered command that cancels a pending cut (the engine side of pressing Esc), if any.
fn cancel_cut_command(s: &Session) -> Option<String> {
    s.registry()
        .list(&Catalogue::source(), Default::default())
        .into_iter()
        .map(|listing| listing.id)
        .find(|id| {
            let lower = id.to_ascii_lowercase();
            lower.contains("escape")
                || lower.contains("cancelcut")
                || lower.contains("clearclipboard")
                || (lower.starts_with("edit.") && lower.contains("cancel"))
        })
}

/// A1 = 5 with a note, C1 = `=A1*10`. The fixture of the delta scenario.
fn delta_fixture(s: &mut Session) {
    put(s, "A1", "5");
    put(s, "C1", "=A1*10");
    add_note(s, "A1", NOTE_TEXT);
    assert_eq!(value(s, "A1"), Value::Number(5.0), "fixture: A1 holds 5");
    assert_eq!(value(s, "C1"), Value::Number(50.0), "fixture: C1 shows 50");
    assert_eq!(
        note_text(s, "A1").as_deref(),
        Some(NOTE_TEXT),
        "fixture: A1 has the note"
    );
}

// ---------------------------------------------------------------------------------------------
// Delta scenario: Cutting and pasting moves the cells, their notes and the references to them
// ---------------------------------------------------------------------------------------------

/// Scenario "Cutting and pasting moves the cells, their notes and the references to them",
/// first WHEN/THEN: A1 holds 5 with a note, C1 holds `=A1*10`, A1 is cut and nothing else
/// happens -> A1 still holds 5 and C1 still shows 50.
#[test]
fn scenario_cut_alone_leaves_a1_and_its_dependent_unchanged() {
    let mut s = session();
    delta_fixture(&mut s);

    let o = cut(&mut s, "A1");

    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    assert_eq!(
        value(&s, "A1"),
        Value::Number(5.0),
        "after cut alone, A1 must still hold 5 (cut must not clear the source before paste)"
    );
    assert_eq!(
        value(&s, "C1"),
        Value::Number(50.0),
        "after cut alone, C1 must still show 50"
    );
    assert_eq!(
        norm_formula(&s, "C1").as_deref(),
        Some("A1*10"),
        "after cut alone, C1 must still be =A1*10"
    );
    assert_eq!(
        note_text(&s, "A1").as_deref(),
        Some(NOTE_TEXT),
        "after cut alone, A1 keeps its note"
    );
}

/// Scenario "Cutting and pasting moves the cells, their notes and the references to them",
/// second WHEN/THEN: the cut cell is pasted at E5 -> E5 holds 5 with the note, A1 is empty with
/// no note, C1 holds `=E5*10` showing 50, and one undo restores A1, the note and `=A1*10`.
#[test]
fn scenario_paste_after_cut_moves_value_note_and_reference_in_one_undo_step() {
    let mut s = session();
    delta_fixture(&mut s);
    let o = cut(&mut s, "A1");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    let undo_before_paste = undo_len(&s);

    let o = paste_at(&mut s, "E5");

    assert!(
        o.outcome.is_complete(),
        "edit.paste at E5 must succeed: {o:?}"
    );
    assert_eq!(value(&s, "E5"), Value::Number(5.0), "E5 must hold 5");
    assert_eq!(
        note_text(&s, "E5").as_deref(),
        Some(NOTE_TEXT),
        "E5 must carry the note that moved with the cell"
    );
    assert!(
        is_blank(&s, "A1"),
        "A1 must be empty after the move, found {:?}",
        first_sheet(&s).cells.get(cell("A1")).content
    );
    assert_eq!(
        note_text(&s, "A1"),
        None,
        "A1 must have no note after the move"
    );
    assert_eq!(
        norm_formula(&s, "C1").as_deref(),
        Some("E5*10"),
        "C1 must now refer to the new location: =E5*10"
    );
    assert_eq!(
        value(&s, "C1"),
        Value::Number(50.0),
        "C1 must still show 50"
    );
    assert_eq!(
        undo_len(&s),
        undo_before_paste + 1,
        "the move must be exactly one undo step"
    );

    undo(&mut s);

    assert_eq!(
        value(&s, "A1"),
        Value::Number(5.0),
        "one undo must restore A1 = 5"
    );
    assert_eq!(
        note_text(&s, "A1").as_deref(),
        Some(NOTE_TEXT),
        "one undo must restore the note on A1"
    );
    assert_eq!(
        norm_formula(&s, "C1").as_deref(),
        Some("A1*10"),
        "one undo must restore C1 = =A1*10"
    );
    assert_eq!(
        value(&s, "C1"),
        Value::Number(50.0),
        "C1 shows 50 after undo"
    );
    assert!(is_blank(&s, "E5"), "one undo must empty E5 again");
    assert_eq!(
        note_text(&s, "E5"),
        None,
        "one undo must remove the note from E5"
    );
}

// ---------------------------------------------------------------------------------------------
// Delta scenario: A cut formula moves with its own references
// ---------------------------------------------------------------------------------------------

/// Scenario "A cut formula moves with its own references": A1 holds 2 and A2 holds `=A1*3`,
/// A1:A2 is cut and pasted on another sheet at B1 -> that sheet's B2 holds a formula referring
/// to its B1 and shows 6, the source cells are empty, and a formula elsewhere that referred to
/// A2 now refers to the other sheet's B2. (Also covers: cutting formula cells is allowed.)
#[test]
fn scenario_cut_formula_block_moves_to_another_sheet_with_its_references() {
    let mut s = session();
    let source_sheet = first_sheet_name(&s);
    add_sheet(&mut s, TARGET_SHEET);
    activate(&mut s, &source_sheet);
    put(&mut s, "A1", "2");
    put(&mut s, "A2", "=A1*3");
    put(&mut s, "D1", "=A2+1");
    assert_eq!(value(&s, "A2"), Value::Number(6.0), "fixture: A2 shows 6");
    assert_eq!(value(&s, "D1"), Value::Number(7.0), "fixture: D1 shows 7");

    let o = cut(&mut s, "A1:A2");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1:A2 containing a formula must be allowed: {o:?}"
    );
    let undo_before_paste = undo_len(&s);
    activate(&mut s, TARGET_SHEET);
    let o = paste_at(&mut s, "B1");

    assert!(
        o.outcome.is_complete(),
        "edit.paste at {TARGET_SHEET}!B1 must succeed: {o:?}"
    );
    assert_eq!(
        value_on(&s, TARGET_SHEET, "B1"),
        Value::Number(2.0),
        "{TARGET_SHEET}!B1 must hold 2"
    );
    let b2 = formula_on(&s, TARGET_SHEET, "B2").map(|f| norm(&f));
    let own_b1 = format!("{}!B1*3", TARGET_SHEET.to_uppercase());
    assert!(
        b2.as_deref() == Some("B1*3") || b2.as_deref() == Some(own_b1.as_str()),
        "{TARGET_SHEET}!B2 must hold a formula referring to its own B1 (B1*3), found {b2:?}"
    );
    assert_eq!(
        value_on(&s, TARGET_SHEET, "B2"),
        Value::Number(6.0),
        "{TARGET_SHEET}!B2 must show 6"
    );
    assert!(is_blank(&s, "A1"), "source A1 must be empty after the move");
    assert!(is_blank(&s, "A2"), "source A2 must be empty after the move");
    assert_eq!(
        norm_formula(&s, "D1"),
        Some(format!("{}!B2+1", TARGET_SHEET.to_uppercase())),
        "D1 must now refer to the other sheet's B2"
    );
    assert_eq!(value(&s, "D1"), Value::Number(7.0), "D1 must still show 7");
    assert_eq!(
        undo_len(&s),
        undo_before_paste + 1,
        "the move across sheets must be exactly one undo step"
    );

    undo(&mut s);

    assert_eq!(value(&s, "A1"), Value::Number(2.0), "undo restores A1 = 2");
    assert_eq!(
        norm_formula(&s, "A2").as_deref(),
        Some("A1*3"),
        "undo restores A2 = =A1*3"
    );
    assert_eq!(
        norm_formula(&s, "D1").as_deref(),
        Some("A2+1"),
        "undo restores D1 = =A2+1"
    );
    assert_eq!(value(&s, "D1"), Value::Number(7.0), "D1 shows 7 after undo");
    assert_eq!(
        formula_on(&s, TARGET_SHEET, "B2"),
        None,
        "undo empties {TARGET_SHEET}!B2"
    );
}

// ---------------------------------------------------------------------------------------------
// Base scenario: Cut source survives until paste
// ---------------------------------------------------------------------------------------------

/// Base scenario "Cut source survives until paste" (cancel path): a range is cut and the user
/// cancels instead of pasting -> the source range is unchanged. When the engine registers a
/// cancel-cut command (the engine side of Esc) it is run; either way no paste of the cut block
/// happens, and the source must hold its contents.
#[test]
fn scenario_cut_source_survives_when_cut_is_cancelled() {
    let mut s = session();
    put(&mut s, "A1", "Tiếng Việt");
    put(&mut s, "B1", "42");
    let before = snapshot(&s);

    let o = cut(&mut s, "A1:B1");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1:B1 must succeed: {o:?}"
    );
    let cancel = cancel_cut_command(&s);
    match &cancel {
        None => assert!(
            snapshot(&s) == before,
            "a cut that is never pasted must leave every sheet and name unchanged"
        ),
        Some(id) => {
            let o = s.execute(id, ParamValues::new());
            assert!(o.outcome.is_complete(), "{id} must cancel the cut: {o:?}");
            assert!(
                snapshot(&s) == before,
                "after `{id}` every sheet and name must be unchanged"
            );
            // After a cancel, a paste (refused or not) must not move anything out of the source.
            let _ = paste_at(&mut s, "E5");
        }
    }

    assert_eq!(
        value(&s, "A1"),
        Value::text("Tiếng Việt"),
        "the cut source A1 must be unchanged when no paste happens"
    );
    assert_eq!(
        value(&s, "B1"),
        Value::Number(42.0),
        "the cut source B1 must be unchanged when no paste happens"
    );
}

/// Base scenario "Cut source survives until paste" (copy-else path, from the proposal: copying
/// another block drops the cut mark): A1 is cut, B3 is copied, the clipboard is pasted at E5 ->
/// A1 and its dependent are unchanged and E5 receives a copy of B3.
#[test]
fn scenario_cut_source_survives_when_another_block_is_copied() {
    let mut s = session();
    put(&mut s, "A1", "5");
    put(&mut s, "C1", "=A1*10");
    put(&mut s, "B3", "7");

    let o = cut(&mut s, "A1");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    copy(&mut s, "B3");
    let o = paste_at(&mut s, "E5");

    assert!(
        o.outcome.is_complete(),
        "pasting the copied B3 must succeed: {o:?}"
    );
    assert_eq!(
        value(&s, "E5"),
        Value::Number(7.0),
        "E5 receives the copy of B3"
    );
    assert_eq!(value(&s, "B3"), Value::Number(7.0), "the copied B3 stays");
    assert_eq!(
        value(&s, "A1"),
        Value::Number(5.0),
        "the abandoned cut source A1 must be unchanged"
    );
    assert_eq!(
        norm_formula(&s, "C1").as_deref(),
        Some("A1*10"),
        "C1 must still refer to A1"
    );
    assert_eq!(
        value(&s, "C1"),
        Value::Number(50.0),
        "C1 must still show 50"
    );
}

// ---------------------------------------------------------------------------------------------
// Proposal claims
// ---------------------------------------------------------------------------------------------

/// Proposal: `edit.cut` only records the block and marks the source; it changes no cell and
/// creates no undo step.
#[test]
fn cut_changes_nothing_and_adds_no_undo_step() {
    let mut s = session();
    delta_fixture(&mut s);
    let before = snapshot(&s);
    let undo_before = undo_len(&s);

    let o = cut(&mut s, "A1");

    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "edit.cut must not add an undo step"
    );
    assert!(
        snapshot(&s) == before,
        "edit.cut must change no cell, note or name"
    );
}

/// Proposal: after the move the cut mark is cleared; pasting again pastes a copy of the
/// destination block and does not clear anything again.
#[test]
fn second_paste_after_move_pastes_a_copy_without_clearing_again() {
    let mut s = session();
    delta_fixture(&mut s);
    let o = cut(&mut s, "A1");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    let o = paste_at(&mut s, "E5");
    assert!(
        o.outcome.is_complete(),
        "first paste at E5 must succeed: {o:?}"
    );
    assert_eq!(
        norm_formula(&s, "C1").as_deref(),
        Some("E5*10"),
        "C1 follows to E5"
    );
    let undo_before_second = undo_len(&s);

    let o = paste_at(&mut s, "G1");

    assert!(
        o.outcome.is_complete(),
        "second paste at G1 must succeed: {o:?}"
    );
    assert_eq!(
        value(&s, "G1"),
        Value::Number(5.0),
        "G1 receives a copy of 5"
    );
    assert_eq!(
        value(&s, "E5"),
        Value::Number(5.0),
        "the second paste is a copy: E5 must not be cleared"
    );
    assert_eq!(
        note_text(&s, "E5").as_deref(),
        Some(NOTE_TEXT),
        "the second paste must not take the note away from E5"
    );
    assert!(is_blank(&s, "A1"), "A1 stays empty");
    assert_eq!(
        norm_formula(&s, "C1").as_deref(),
        Some("E5*10"),
        "the second paste is a copy: C1 must still refer to E5"
    );
    assert_eq!(value(&s, "C1"), Value::Number(50.0), "C1 still shows 50");
    assert_eq!(
        undo_len(&s),
        undo_before_second + 1,
        "the second paste is one undo step"
    );

    undo(&mut s);

    assert!(is_blank(&s, "G1"), "undoing the copy empties G1");
    assert_eq!(
        value(&s, "E5"),
        Value::Number(5.0),
        "undoing the copy keeps E5"
    );
    assert_eq!(
        norm_formula(&s, "C1").as_deref(),
        Some("E5*10"),
        "undoing the copy keeps C1 at E5"
    );
}

/// Proposal (agent choice awaiting PIC confirmation): `edit.pasteSpecial` with a cut block is
/// refused, with a message, and nothing changes.
#[test]
fn paste_special_with_a_cut_block_is_refused_and_changes_nothing() {
    let mut s = session();
    delta_fixture(&mut s);
    let o = cut(&mut s, "A1");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    select(&mut s, "E5");
    let params = params_for(
        &s,
        "edit.pasteSpecial",
        &[(&["what", "paste", "kind", "mode"], &["values", "value"])],
    );
    let before = snapshot(&s);
    let undo_before = undo_len(&s);

    let o = s.execute("edit.pasteSpecial", params);

    assert!(
        !o.outcome.is_complete(),
        "edit.pasteSpecial with a cut block must be refused: {o:?}"
    );
    let message = match Catalogue::vietnamese() {
        Ok(vi) => o.format(&vi).text,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    };
    assert!(
        !message.trim().is_empty(),
        "the refusal must carry a message"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "a refused paste adds no undo step"
    );
    assert!(
        snapshot(&s) == before,
        "a refused paste special must change no cell, note or name"
    );
    assert_eq!(value(&s, "A1"), Value::Number(5.0), "A1 still holds 5");
    assert!(is_blank(&s, "E5"), "E5 stays empty");
}

/// Proposal: every formula, including defined names, that refers to the source refers to the
/// destination after the move; one undo restores the name.
#[test]
fn defined_name_referring_to_the_cut_source_follows_the_move() {
    let mut s = session();
    put(&mut s, "A1", "5");
    select(&mut s, "A1");
    run_ok(
        &mut s,
        "formula.defineName",
        ParamValues::new()
            .with("name", ParamValue::Text("Gia".into()))
            .with("definition", ParamValue::Text(String::new()))
            .with("scope", ParamValue::Text(String::new()))
            .with("replace", ParamValue::Logical(false)),
    );
    put(&mut s, "B1", "=Gia*2");
    assert_eq!(
        value(&s, "B1"),
        Value::Number(10.0),
        "fixture: B1 = Gia*2 shows 10"
    );
    let name_formula = |s: &Session| -> String {
        match book(s).names.iter().find(|n| n.name == "Gia") {
            Some(n) => norm(&n.formula),
            None => panic!("defined name `Gia` must exist"),
        }
    };
    assert!(
        name_formula(&s).ends_with("A1"),
        "fixture: Gia refers to A1, found {}",
        name_formula(&s)
    );

    let o = cut(&mut s, "A1");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    let o = paste_at(&mut s, "E5");
    assert!(
        o.outcome.is_complete(),
        "edit.paste at E5 must succeed: {o:?}"
    );

    let moved = name_formula(&s);
    assert!(
        moved.ends_with("E5") && !moved.contains("A1"),
        "the defined name Gia must now refer to E5, found {moved}"
    );
    assert_eq!(
        value(&s, "B1"),
        Value::Number(10.0),
        "B1 = Gia*2 still shows 10"
    );
    assert!(is_blank(&s, "A1"), "A1 is empty after the move");

    undo(&mut s);

    let restored = name_formula(&s);
    assert!(
        restored.ends_with("A1") && !restored.contains("E5"),
        "one undo must restore Gia to A1, found {restored}"
    );
    assert_eq!(
        value(&s, "B1"),
        Value::Number(10.0),
        "B1 shows 10 after undo"
    );
}

/// Proposal: the move carries comments (threads) as well as notes.
#[test]
fn comment_thread_moves_with_the_cut_cell() {
    let mut s = session();
    put(&mut s, "A1", "5");
    select(&mut s, "A1");
    let params = params_for(
        &s,
        "review.newComment",
        &[
            (&["cell", "at"], &["A1"]),
            (
                &["text", "comment", "content", "body"],
                &["Bình luận cần chuyển"],
            ),
        ],
    );
    run_ok(&mut s, "review.newComment", params);
    assert!(
        first_sheet(&s).threads.contains_key(&cell("A1")),
        "fixture: A1 has a comment thread"
    );
    let thread = first_sheet(&s).threads.get(&cell("A1")).cloned();

    let o = cut(&mut s, "A1");
    assert!(
        o.outcome.is_complete(),
        "edit.cut of A1 must succeed: {o:?}"
    );
    let o = paste_at(&mut s, "E5");
    assert!(
        o.outcome.is_complete(),
        "edit.paste at E5 must succeed: {o:?}"
    );

    assert_eq!(
        first_sheet(&s).threads.get(&cell("E5")).cloned(),
        thread,
        "E5 must carry the comment thread that moved with the cell"
    );
    assert!(
        !first_sheet(&s).threads.contains_key(&cell("A1")),
        "A1 must have no comment thread after the move"
    );
}
