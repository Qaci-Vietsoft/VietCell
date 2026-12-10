#[cfg(test)]
mod support;
use support::*;
use vietcell_engine::{Session, cmd::*, history::budget::HistoryBudget};

#[test]
fn execution_checks_enablement_and_parameters_before_mutating_and_reports_defaults_aliases() {
    let mut r = registry();
    r.add_alias("old.set", "cell.set").unwrap();
    let mut disabled = spec("test.disabled", &[], Undo::Undoable, |_, _| {
        panic!("must never run")
    });
    disabled.enabled = |_| Enabled::No {
        reason: "The selection is unavailable",
    };
    r.register(disabled).unwrap();
    let mut s = Session::new(r).unwrap();
    let opened = s.execute("test.new", ParamValues::new());
    assert_eq!(opened.defaults[0].name, "epoch");
    assert_eq!(
        s.active_document().unwrap().date_system(),
        vietcell_core::serial::DateSystem::Y1900
    );
    let before = data(&s).clone();
    for (id, p) in [
        ("test.disabled", ParamValues::new()),
        ("cell.set", ParamValues::new()),
        (
            "cell.set",
            ParamValues::new().with("cell", ParamValue::Text("A1".into())),
        ),
    ] {
        assert!(!s.execute(id, p).outcome.is_complete());
        assert_eq!(data(&s), &before);
        assert_eq!(s.active_document().unwrap().history().undo_len(), 0);
    }
    let result = s.execute(
        "old.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("12".into())),
    );
    assert!(result.outcome.is_complete());
    assert!(result.ui_request.is_none());
    assert_eq!(
        data(&s).cells.get("A1"),
        Some(&vietcell_core::value::Value::Number(12.0))
    );
    assert_eq!(result.alias.unwrap().current, "cell.set");
    assert!(s.request_input("cell.set").ui_request.is_some());
}

#[test]
fn selection_does_not_dirty_saved_content_and_undo_restores_content_and_selection() {
    let mut s = session();
    open(&mut s);
    s.execute(
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell("C2".parse().unwrap())),
    );
    assert!(!s.active_document().unwrap().is_modified());
    assert_eq!(s.active_document().unwrap().selection().areas.len(), 2);
    assert_eq!(s.active_document().unwrap().history().undo_len(), 0);
    let before_selection = s.active_document().unwrap().selection().clone();
    s.execute("selection.fill", ParamValues::new());
    assert_eq!(data(&s).cells.len(), 2);
    s.execute("history.undo", ParamValues::new());
    assert!(data(&s).cells.is_empty());
    assert_eq!(s.active_document().unwrap().selection(), &before_selection);
    assert!(!s.active_document().unwrap().is_modified());
    s.execute("history.redo", ParamValues::new());
    assert_eq!(data(&s).cells.len(), 2);
    s.execute("history.undo", ParamValues::new());
    set_value(&mut s, "7");
    assert!(!s.active_document().unwrap().history().can_redo());
}

#[test]
fn documents_and_their_histories_are_independent_and_can_be_targeted_without_switching() {
    let mut s = session();
    open(&mut s);
    let first = s.active_id().unwrap();
    set_value(&mut s, "12");
    open(&mut s);
    let second = s.active_id().unwrap();
    assert!(
        !s.execute("history.undo", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(s.document(first).unwrap().history().undo_len(), 1);
    s.execute_for(first, "history.undo", ParamValues::new());
    assert!(!s.document(first).unwrap().is_modified());
    assert_eq!(s.active_id(), Some(second));
    assert!(data(&s).cells.is_empty());
}

#[test]
fn twenty_grouped_edits_undo_as_one_and_a_failed_tenth_edit_reverts_all() {
    let mut s = session();
    open(&mut s);
    let result = s.grouped(|s| {
        for i in 0..20 {
            assert!(set_value(s, &i.to_string()).outcome.is_complete());
        }
        Outcome::Done.into()
    });
    assert!(result.outcome.is_complete());
    assert_eq!(s.active_document().unwrap().history().undo_len(), 1);
    s.execute("history.undo", ParamValues::new());
    assert!(data(&s).cells.is_empty());
    s.group_begin();
    for i in 0..9 {
        set_value(&mut s, &i.to_string());
    }
    assert!(!s.active_document().unwrap().history().can_undo());
    let result = s.execute("cell.set", ParamValues::new());
    assert!(!result.outcome.is_complete());
    assert!(data(&s).cells.is_empty());
    assert_eq!(s.active_document().unwrap().history().group_depth(), 0);
    assert_eq!(s.active_document().unwrap().history().undo_len(), 0);
    assert!(
        s.active_document().unwrap().history().can_redo(),
        "failed group preserves pre-existing redo"
    );
}

#[test]
fn stopping_an_abandoned_group_is_translated_and_not_recorded() {
    let mut s = session();
    open(&mut s);
    set_value(&mut s, "before");
    s.group_begin();
    set_value(&mut s, "temporary");
    let result = s.execute("automate.stopAction", ParamValues::new());
    assert!(result.outcome.is_complete());
    assert_eq!(s.active_document().unwrap().history().group_depth(), 0);
    assert!(s.active_document().unwrap().history().can_undo());
    assert!(
        s.recorded_commands()
            .iter()
            .all(|c| c.id != "automate.stopAction")
    );
    let c = vietcell_i18n::Catalogue::load("vi-VN", "\"The running action was stopped; open undo groups were rolled back\" = \"Đã dừng thao tác; các nhóm hoàn tác đang mở đã được khôi phục\"").unwrap();
    assert!(result.format(&c).warnings[0].starts_with("Đã dừng"));
    assert!(
        data(&s)
            .cells
            .values()
            .any(|v| v == &vietcell_core::value::Value::text("before"))
    );
}

#[test]
fn retention_trims_old_steps_but_a_single_oversize_step_stays_undoable() {
    let mut s = session().with_history_budget(HistoryBudget {
        steps: 2,
        bytes: usize::MAX,
    });
    open(&mut s);
    for text in ["one", "two", "three"] {
        set_value(&mut s, text);
    }
    assert_eq!(s.active_document().unwrap().history().undo_len(), 2);
    let mut s = session().with_history_budget(HistoryBudget {
        steps: 100,
        bytes: 1,
    });
    open(&mut s);
    set_value(&mut s, "before");
    set_value(&mut s, &"x".repeat(4096));
    assert_eq!(s.active_document().unwrap().history().undo_len(), 1);
    assert!(
        s.active_document()
            .unwrap()
            .history()
            .estimated_retained_bytes()
            > 1
    );
    assert!(
        s.execute("history.undo", ParamValues::new())
            .outcome
            .is_complete()
    );
}

#[test]
fn saving_and_close_decisions_do_not_silently_discard_content() {
    let mut s = session();
    open(&mut s);
    set_value(&mut s, "unsaved");
    assert!(s.active_document().unwrap().is_modified());
    assert!(
        !s.execute("test.close", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(s.documents().count(), 1);
    s.execute(
        "test.close",
        ParamValues::new().with("decision", ParamValue::Choice("cancel".into())),
    );
    assert_eq!(s.documents().count(), 1);
    s.execute("test.save", ParamValues::new());
    assert!(!s.active_document().unwrap().is_modified());
    s.execute("test.close", ParamValues::new());
    assert_eq!(s.documents().count(), 0);
    assert_eq!(s.active_id(), None);
}

#[test]
fn failed_and_misdeclared_commands_restore_their_mutations_before_returning() {
    fn write(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
        w.command_content_mut()
            .unwrap()
            .as_any_mut()
            .downcast_mut::<TestDocument>()
            .unwrap()
            .cells
            .clear();
        Outcome::failed("Deliberate failure")
    }
    fn view_write(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
        write(w, p);
        Outcome::Done
    }
    let mut r = registry();
    r.register(spec("test.failAfterWrite", &[], Undo::Undoable, write))
        .unwrap();
    r.register(spec("test.viewWrite", &[], Undo::ViewOnly, view_write))
        .unwrap();
    let mut s = Session::new(r).unwrap();
    open(&mut s);
    set_value(&mut s, "kept");
    let before = data(&s).clone();
    for id in ["test.failAfterWrite", "test.viewWrite"] {
        assert!(!s.execute(id, ParamValues::new()).outcome.is_complete());
        assert_eq!(data(&s), &before);
        assert_eq!(s.active_document().unwrap().history().undo_len(), 1);
    }
}

#[test]
fn nested_groups_commit_one_step_and_inner_rollback_preserves_outer_edits() {
    let mut s = session();
    open(&mut s);
    s.group_begin();
    set_value(&mut s, "outer");
    s.group_begin();
    set_value(&mut s, "inner");
    s.group_rollback();
    assert!(
        data(&s)
            .cells
            .values()
            .any(|v| v == &vietcell_core::value::Value::text("outer"))
    );
    s.group_end();
    assert_eq!(s.active_document().unwrap().history().undo_len(), 1);
    s.execute("history.undo", ParamValues::new());
    assert!(data(&s).cells.is_empty());
}

#[test]
fn a_partial_group_is_reported_as_rolled_back_instead_of_claiming_that_some_edits_remain() {
    let mut s = session();
    open(&mut s);
    let result = s.grouped(|s| {
        set_value(s, "temporary");
        Outcome::Partial {
            done: "A1".into(),
            not_done: "B2".into(),
            warnings: vec![],
        }
        .into()
    });
    assert_eq!(result.outcome.kind(), "failed");
    assert!(data(&s).cells.is_empty());
    assert_eq!(s.active_document().unwrap().history().undo_len(), 0);
    assert!(
        result
            .format(&vietcell_i18n::Catalogue::vietnamese().unwrap())
            .text
            .contains("mọi thay đổi đã được khôi phục")
    );
}

#[test]
fn shipped_vietnamese_covers_discovery_parameter_errors_and_unsaved_close_requests() {
    let catalogue = vietcell_i18n::Catalogue::vietnamese().unwrap();
    let mut s = session();
    for key in s.registry().translatable_strings() {
        if key != "Test command"
            && key != "A test-only command"
            && !["Epoch", "Cell", "Text", "Decision"].contains(&key)
        {
            assert!(catalogue.has(key), "missing built-in key: {key}");
        }
    }
    open(&mut s);
    let missing = s.execute("cell.set", ParamValues::new()).format(&catalogue);
    assert!(missing.text.contains("thiếu tham số bắt buộc"));
    assert!(missing.text.contains("cell"));
    let unknown = s.execute("wrong.id", ParamValues::new()).format(&catalogue);
    assert_eq!(unknown.text, "Không tìm thấy lệnh: wrong.id");
    set_value(&mut s, "unsaved");
    let id = s.active_id().unwrap();
    let request = s.request_close(id).format(&catalogue);
    assert_eq!(
        request.dialog_title.as_deref(),
        Some("Bỏ các thay đổi chưa lưu?")
    );
    assert!(!request.is_success);
    assert_eq!(s.documents().count(), 1);
    assert!(
        s.execute_for(
            id,
            "document.close",
            ParamValues::new().with("decision", ParamValue::Choice("discard".into()))
        )
        .outcome
        .is_complete()
    );
    assert_eq!(s.documents().count(), 0);
}
