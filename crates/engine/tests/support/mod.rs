//! Test-only document adapter; no production cell store is introduced by the foundation.
use std::{collections::BTreeMap, sync::Arc};
use vietcell_core::{
    serial::DateSystem,
    typed_input::{self, EntryConventions, TypedEntry},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::*,
    session::{Selection, content::RetainedSize},
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestDocument {
    pub cells: BTreeMap<String, Value>,
}

impl RetainedSize for TestDocument {
    fn retained_bytes(&self) -> usize {
        self.cells
            .iter()
            .map(|(k, v)| {
                k.len()
                    + 64
                    + match v {
                        Value::Text(text) => text.len(),
                        _ => 0,
                    }
            })
            .sum()
    }
}

pub fn spec(
    id: &str,
    params: &'static [ParamSpec],
    undo: Undo,
    run: vietcell_engine::cmd::spec::RunFn,
) -> CommandSpec {
    CommandSpec {
        id: CommandId::new(id).unwrap(),
        label: "Test command",
        description: "A test-only command",
        menu: None,
        shortcut: None,
        params,
        enabled: vietcell_engine::cmd::spec::always,
        undo,
        recording: Recording::Recordable,
        run,
    }
}

fn new(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let system = match p.choice("epoch").unwrap().value() {
        "1904" => DateSystem::Y1904,
        _ => DateSystem::Y1900,
    };
    match w.command_open_document(
        Arc::new(TestDocument::default()),
        Selection::new("Trang tính 1", "A1".parse().unwrap()),
        system,
    ) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}

fn set(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let address = p.cell("cell").unwrap().value().to_string();
    let text = p.text("text").unwrap().value();
    let system = w.date_system().unwrap();
    let entry = typed_input::resolve(
        text,
        EntryConventions {
            date_system: system,
            ..EntryConventions::VIETNAMESE
        },
    );
    let TypedEntry::Value { value, .. } = entry else {
        return Outcome::Unsupported {
            what: "Formulas are not implemented yet",
        };
    };
    w.command_content_mut()
        .unwrap()
        .as_any_mut()
        .downcast_mut::<TestDocument>()
        .unwrap()
        .cells
        .insert(address, value);
    Outcome::Done
}

fn select(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let cell = p.cell("cell").unwrap().value();
    let mut selection = Selection::new("Trang tính 1", cell);
    selection.areas = vec!["A1:A2".parse().unwrap(), "C1:C2".parse().unwrap()];
    match w.command_set_selection(selection) {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}

fn fill_selection(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let areas = w.selection().unwrap().areas.clone();
    let cells = &mut w
        .command_content_mut()
        .unwrap()
        .as_any_mut()
        .downcast_mut::<TestDocument>()
        .unwrap()
        .cells;
    for area in areas {
        cells.insert(area.to_string(), Value::Number(10.0));
    }
    let mut selection = w.selection().unwrap().clone();
    selection.active_cell = "D4".parse().unwrap();
    w.command_set_selection(selection).unwrap();
    Outcome::Done
}

fn save(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    match w.command_mark_saved() {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}
fn close(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    use vietcell_engine::session::lifecycle::CloseDecision;
    let decision = match p.choice("decision").unwrap().value() {
        "discard" => Some(CloseDecision::Discard),
        "cancel" => Some(CloseDecision::Cancel),
        _ => None,
    };
    match w.command_close_document(decision) {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}

pub fn registry() -> Registry {
    const NEW: &[ParamSpec] = &[ParamSpec::choice(
        "epoch",
        "Epoch",
        &["1900", "1904"],
        Some("1900"),
    )];
    const SET: &[ParamSpec] = &[
        ParamSpec::required("cell", ParamKind::Cell, "Cell"),
        ParamSpec::required("text", ParamKind::Text, "Text"),
    ];
    const SELECT: &[ParamSpec] = &[ParamSpec::required("cell", ParamKind::Cell, "Cell")];
    const CLOSE: &[ParamSpec] = &[ParamSpec::choice(
        "decision",
        "Decision",
        &["ask", "cancel", "discard"],
        Some("ask"),
    )];
    let mut r = Registry::new();
    r.register_all([
        spec("test.new", NEW, Undo::ViewOnly, new),
        spec("cell.set", SET, Undo::Undoable, set),
        spec("selection.set", SELECT, Undo::ViewOnly, select),
        spec("selection.fill", &[], Undo::Undoable, fill_selection),
        spec("test.save", &[], Undo::ViewOnly, save),
        spec("test.close", CLOSE, Undo::ViewOnly, close),
    ])
    .unwrap();
    r
}

pub fn session() -> Session {
    Session::new(registry()).unwrap()
}
pub fn open(s: &mut Session) {
    assert!(
        s.execute("test.new", ParamValues::new())
            .outcome
            .is_complete()
    );
}
pub fn set_value(s: &mut Session, text: &str) -> CommandOutcome {
    s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text(text.into())),
    )
}
pub fn data(s: &Session) -> &TestDocument {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
        .unwrap()
}
