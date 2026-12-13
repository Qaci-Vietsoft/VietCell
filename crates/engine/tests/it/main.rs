//! Scripted foundation acceptance under both interchange date systems.
#[cfg(test)]
mod file_workflow;
#[cfg(test)]
#[path = "../support/mod.rs"]
mod support;

#[cfg(test)]
mod scenarios {
    use super::support::*;
    use vietcell_core::{serial::DateSystem, value::Value};
    use vietcell_engine::{Session, cmd::*, session::Selection};

    fn panic_mid_edit(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
        w.command_content_mut()
            .unwrap()
            .as_any_mut()
            .downcast_mut::<TestDocument>()
            .unwrap()
            .cells
            .clear();
        w.command_set_selection(Selection::new("Tạm", "XFD1048576".parse().unwrap()))
            .unwrap();
        w.command_group_begin().unwrap();
        panic!("deliberate command failure after content, selection and group mutations");
    }

    fn guarded_session() -> Session {
        let mut r = registry();
        r.register(spec("test.panic", &[], Undo::Undoable, panic_mid_edit))
            .unwrap();
        r.add_alias("old.panic", "test.panic").unwrap();
        Session::new(r).unwrap()
    }

    #[test]
    fn empty_session_rejects_unknown_commands_without_creating_a_document() {
        let mut s = session();
        assert_eq!(
            s.execute("missing.command", ParamValues::new())
                .outcome
                .kind(),
            "failed"
        );
        assert_eq!(s.documents().count(), 0);
        assert!(s.recorded_commands().is_empty());
    }

    #[test]
    fn typed_entry_grouped_edits_panic_recovery_and_undo_restore_initial_bytes_in_both_epochs() {
        for (epoch, expected_serial) in [("1900", 46_387.0), ("1904", 44_925.0)] {
            let mut s = guarded_session();
            assert!(
                s.execute(
                    "test.new",
                    ParamValues::new().with("epoch", ParamValue::Choice(epoch.into()))
                )
                .outcome
                .is_complete()
            );
            let initial_bytes = format!("{:?}", data(&s)).into_bytes();
            assert!(set_value(&mut s, "31/12/2026").outcome.is_complete());
            assert_eq!(
                data(&s).cells.get("A1"),
                Some(&Value::Number(expected_serial))
            );
            assert_eq!(
                s.active_document().unwrap().date_system(),
                if epoch == "1900" {
                    DateSystem::Y1900
                } else {
                    DateSystem::Y1904
                }
            );
            let typed_date = data(&s).clone();
            assert!(
                s.grouped(|s| {
                    for i in 0..20 {
                        assert!(set_value(s, &format!("{i},5")).outcome.is_complete());
                    }
                    Outcome::Done.into()
                })
                .outcome
                .is_complete()
            );
            let before_panic = data(&s).clone();
            let before_selection = s.active_document().unwrap().selection().clone();
            let before_recording = s.recorded_commands().to_vec();
            assert_eq!(s.active_document().unwrap().history().undo_len(), 2);
            let failure = s.execute("old.panic", ParamValues::new());
            assert_eq!(failure.outcome.kind(), "failed");
            assert_eq!(failure.alias.as_ref().unwrap().current, "test.panic");
            let vi = failure.format(&vietcell_i18n::Catalogue::vietnamese().unwrap());
            assert!(vi.text.contains("Lệnh test.panic"));
            assert_eq!(data(&s), &before_panic);
            assert_eq!(s.active_document().unwrap().selection(), &before_selection);
            assert_eq!(s.recorded_commands(), before_recording);
            assert_eq!(s.active_document().unwrap().history().group_depth(), 0);
            assert_eq!(s.active_document().unwrap().history().undo_len(), 2);
            assert!(
                s.execute("history.undo", ParamValues::new())
                    .outcome
                    .is_complete()
            );
            assert_eq!(data(&s), &typed_date);
            assert!(
                s.execute("history.undo", ParamValues::new())
                    .outcome
                    .is_complete()
            );
            assert_eq!(format!("{:?}", data(&s)).into_bytes(), initial_bytes);
            assert!(!s.active_document().unwrap().is_modified());
            assert!(
                set_value(&mut s, "sau lỗi").outcome.is_complete(),
                "session remains usable"
            );
        }
    }

    #[test]
    fn panic_rolls_back_the_outermost_explicit_group_and_preserves_prior_undo_and_other_documents()
    {
        let mut s = guarded_session();
        open(&mut s);
        let first = s.active_id().unwrap();
        set_value(&mut s, "tài liệu một");
        open(&mut s);
        set_value(&mut s, "trước nhóm");
        let before_group = data(&s).clone();
        let selection = s.active_document().unwrap().selection().clone();
        s.group_begin();
        set_value(&mut s, "một");
        s.group_begin();
        set_value(&mut s, "hai");
        assert_eq!(
            s.execute("test.panic", ParamValues::new()).outcome.kind(),
            "failed"
        );
        assert_eq!(data(&s), &before_group);
        assert_eq!(s.active_document().unwrap().selection(), &selection);
        assert_eq!(s.active_document().unwrap().history().group_depth(), 0);
        assert_eq!(s.active_document().unwrap().history().undo_len(), 1);
        assert!(s.document(first).unwrap().is_modified());
        assert_eq!(s.document(first).unwrap().history().undo_len(), 1);
        assert!(
            s.execute("history.undo", ParamValues::new())
                .outcome
                .is_complete()
        );
        assert!(data(&s).cells.is_empty());
        assert!(set_value(&mut s, "sau lỗi").outcome.is_complete());
    }

    #[test]
    fn predicate_and_grouped_caller_panics_are_contained_too() {
        let mut r = registry();
        let mut bad = spec("test.badPredicate", &[], Undo::Undoable, |_, _| {
            Outcome::Done
        });
        bad.enabled = |_| panic!("predicate failure");
        r.register(bad).unwrap();
        let mut s = Session::new(r).unwrap();
        open(&mut s);
        set_value(&mut s, "giữ lại");
        let before = data(&s).clone();
        assert_eq!(
            s.execute("test.badPredicate", ParamValues::new())
                .outcome
                .kind(),
            "failed"
        );
        assert_eq!(data(&s), &before);
        let result = s.grouped(|s| {
            set_value(s, "tạm");
            panic!("caller failure");
        });
        assert_eq!(result.outcome.kind(), "failed");
        assert_eq!(data(&s), &before);
        assert_eq!(s.active_document().unwrap().history().group_depth(), 0);
        assert!(set_value(&mut s, "còn dùng được").outcome.is_complete());
    }
}
