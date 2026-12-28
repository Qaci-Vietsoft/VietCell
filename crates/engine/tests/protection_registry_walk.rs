#![cfg(test)]
//! Registry walk for `fix-sheet-protection-enforcement` (task 2.6).
//!
//! Every undoable command in the registry runs against a protected sheet whose cells are all
//! locked. Whatever the command does or refuses, the protected sheet's cells, merges, rules,
//! validations, tables, links and notes must be unchanged afterwards. A command added later is
//! walked too, so a new write path cannot skip the protection check.

use vietcell_core::{addr::CellAddr, style::Style, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamKind, ParamValues, Undo},
};
use vietcell_model::{Workbook, cells::CellContent};

/// Commands that change cells for a reason sheet protection does not cover, or that would
/// reach outside the test (files, recovery stores, the network).
fn skipped(id: &str) -> bool {
    id.starts_with("file.")
        || id.starts_with("recovery.")
        || id.starts_with("history.")
        || id.starts_with("assist.")
        || id.starts_with("collab.")
        || id.starts_with("python.")
        || id.starts_with("print.")
        || matches!(
            id,
            "row.insert" | "row.delete" | "column.insert" | "column.delete"
        )
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .expect("an open document")
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .expect("a workbook")
}

fn run(s: &mut Session, id: &str, pairs: &[(&str, &str)]) {
    let spec = s.registry().find(id).expect("registered");
    let params = ParamValues::from_text(spec.params, pairs.iter().copied()).expect("valid");
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} {pairs:?}: {o:?}");
}

/// A sheet holding numbers and text in A1:C3, every cell locked (the default), protected with
/// default options, with A1:C3 selected.
fn fixture() -> Session {
    let registry = cmd::workbook::registry().expect("registry");
    let mut s = Session::new(registry).expect("session");
    run(&mut s, "file.new", &[]);
    for (address, text) in [
        ("A1", "10"),
        ("B1", "Hà Nội"),
        ("C1", "3"),
        ("A2", "20"),
        ("B2", "Huế"),
        ("C2", "1"),
        ("A3", "30"),
        ("B3", "Cần Thơ"),
        ("C3", "2"),
    ] {
        run(&mut s, "cell.set", &[("cell", address), ("text", text)]);
    }
    run(
        &mut s,
        "selection.set",
        &[("cell", "A1"), ("range", "A1:C3")],
    );
    run(&mut s, "review.protectSheet", &[]);
    s
}

#[derive(PartialEq, Debug)]
struct Protected {
    cells: Vec<(Option<Value>, Option<String>, Style)>,
    merges: usize,
    rules: usize,
    validations: usize,
    tables: usize,
    links: usize,
    notes: usize,
}

fn protected(s: &Session) -> Protected {
    let b = book(s);
    let sheet = b.sheets().first().expect("a sheet");
    let mut cells = Vec::new();
    for row in 1..=3 {
        for column in 1..=3 {
            let addr = CellAddr::new(row, column).expect("an address");
            let cell = sheet.cells.get(addr);
            let (value, formula) = match &cell.content {
                CellContent::Value(v) => (Some(v.clone()), None),
                CellContent::Formula { source, .. } => (None, Some(source.clone())),
                CellContent::Spill { .. } => (None, None),
            };
            cells.push((value, formula, b.styles.get(cell.style).clone()));
        }
    }
    Protected {
        cells,
        merges: sheet.merges.len(),
        rules: sheet.cf_rules.iter().count(),
        validations: sheet.validations.len(),
        tables: sheet.tables.len(),
        links: sheet.hyperlinks.len(),
        notes: sheet.notes.len(),
    }
}

/// A value for each parameter that aims the command at the locked block.
fn arguments(spec: &cmd::CommandSpec) -> Vec<(&'static str, String)> {
    let mut pairs = Vec::new();
    for p in spec.params {
        let aimed = matches!(p.kind, ParamKind::Range | ParamKind::Cell)
            || matches!(
                p.name,
                "range" | "cell" | "target" | "destination" | "source" | "ranges"
            );
        let value = if aimed {
            if p.kind == ParamKind::Cell || p.name == "cell" {
                "A1".to_owned()
            } else {
                "A1:C3".to_owned()
            }
        } else if let Some(default) = p.default {
            if !p.is_required() {
                continue;
            }
            default.to_owned()
        } else {
            match p.kind {
                ParamKind::Number => "1".to_owned(),
                ParamKind::Logical => "true".to_owned(),
                ParamKind::Choice => p
                    .choices
                    .first()
                    .map_or_else(String::new, |c| (*c).to_owned()),
                _ => "x".to_owned(),
            }
        };
        pairs.push((p.name, value));
    }
    pairs
}

#[test]
fn no_undoable_command_changes_a_locked_cell_of_a_protected_sheet() {
    let ids: Vec<String> = fixture()
        .registry()
        .specs()
        .filter(|spec| spec.undo == Undo::Undoable && !skipped(spec.id.as_str()))
        .map(|spec| spec.id.as_str().to_owned())
        .collect();
    assert!(
        ids.len() > 100,
        "the walk must cover the registry, got {}",
        ids.len()
    );
    let mut walked = 0;
    let mut changed = Vec::new();
    for id in &ids {
        let mut s = fixture();
        let before = protected(&s);
        let spec = s.registry().find(id).expect("registered").clone();
        let pairs = arguments(&spec);
        let Ok(params) =
            ParamValues::from_text(spec.params, pairs.iter().map(|(n, v)| (*n, v.as_str())))
        else {
            continue;
        };
        walked += 1;
        let outcome = s.execute(id, params);
        if protected(&s) != before {
            changed.push(format!("{id} ({})", outcome.outcome.kind()));
        }
    }
    assert!(walked > 100, "too few commands could be called: {walked}");
    assert!(
        changed.is_empty(),
        "these commands changed a locked cell of a protected sheet: {changed:#?}"
    );
}
