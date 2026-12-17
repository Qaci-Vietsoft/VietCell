//! Session controls use the same registry and execution boundary as feature commands.

use super::{
    CommandId, CommandSpec, Enabled, Outcome, Recording, RegistryError, State, Undo,
    ValidatedParams, Workspace,
};
use vietcell_i18n::t;

fn ready(_: State) -> Enabled {
    Enabled::Yes
}
fn undo_ready(state: State) -> Enabled {
    if state.can_undo {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("Nothing to undo or an undo group is open"),
        }
    }
}
fn redo_ready(state: State) -> Enabled {
    if state.can_redo {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("Nothing to redo or an undo group is open"),
        }
    }
}
fn outcome(result: Result<(), &'static str>) -> Outcome {
    match result {
        Ok(()) => Outcome::Done,
        Err(reason) => Outcome::failed(reason),
    }
}
fn undo(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    outcome(w.command_undo())
}
fn redo(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    outcome(w.command_redo())
}
fn begin(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    outcome(w.command_group_begin())
}
fn end(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    outcome(w.command_group_end())
}
fn rollback(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    outcome(w.command_group_rollback())
}
fn close(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    use crate::session::lifecycle::CloseDecision;
    let decision = match p.choice("decision") {
        Ok(value) => match value.value() {
            "discard" => Some(CloseDecision::Discard),
            "cancel" => Some(CloseDecision::Cancel),
            _ => None,
        },
        Err(error) => return Outcome::failed(error.to_string()),
    };
    outcome(w.command_close_document(decision))
}
fn stop(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    w.command_abort_groups();
    Outcome::done_with(vec![super::outcome::Warning::plain(t!(
        "The running action was stopped; open undo groups were rolled back"
    ))])
}

fn macro_ui_only(_: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    Outcome::failed("Macro chỉ ghi và phát lại được trong giao diện đồ họa")
}

pub(crate) fn commands() -> Result<Vec<CommandSpec>, RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        super::spec::RunFn,
        super::spec::EnablementFn,
    );
    let entries: [Entry; 9] = [
        ("macro.record", t!("Record action"), macro_ui_only, ready),
        (
            "automation.script",
            t!("Command script"),
            macro_ui_only,
            ready,
        ),
        ("macro.play", t!("Replay action"), macro_ui_only, ready),
        ("history.undo", t!("Undo"), undo, undo_ready),
        ("history.redo", t!("Redo"), redo, redo_ready),
        ("history.groupBegin", t!("Begin undo group"), begin, ready),
        ("history.groupEnd", t!("Finish undo group"), end, ready),
        (
            "history.groupRollback",
            t!("Roll back undo group"),
            rollback,
            ready,
        ),
        (
            "automate.stopAction",
            t!("Stop running action"),
            stop,
            ready,
        ),
    ];
    entries
        .into_iter()
        .map(|(id, label, run, enabled)| {
            let id = CommandId::new(id).map_err(|error| RegistryError::InvalidAlias {
                reason: error.to_string(),
            })?;
            Ok(CommandSpec {
                id,
                label,
                description: label,
                menu: None,
                shortcut: None,
                params: &[],
                enabled,
                undo: Undo::ViewOnly,
                recording: Recording::Excluded,
                run,
            })
        })
        .chain(std::iter::once({
            const PARAMS: &[super::ParamSpec] = &[super::ParamSpec::choice(
                "decision",
                t!("Unsaved changes"),
                &["ask", "discard", "cancel"],
                Some("ask"),
            )];
            CommandId::new("document.close")
                .map(|id| CommandSpec {
                    id,
                    label: t!("Close document"),
                    description: t!("Close document"),
                    menu: None,
                    shortcut: None,
                    params: PARAMS,
                    enabled: ready,
                    undo: Undo::ViewOnly,
                    recording: Recording::Recordable,
                    run: close,
                })
                .map_err(|error| RegistryError::InvalidAlias {
                    reason: error.to_string(),
                })
        }))
        .collect()
}
