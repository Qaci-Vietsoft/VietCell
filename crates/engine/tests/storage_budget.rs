#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use vietcell_core::{serial::DateSystem, value::Value};
    use vietcell_engine::{
        Session,
        cmd::*,
        session::{Selection, content::RetainedSize},
    };
    use vietcell_model::cells::{AllocationBudget, Cell, SheetCells};

    #[derive(Clone, Debug, PartialEq)]
    struct Sheet(SheetCells);
    impl RetainedSize for Sheet {
        fn retained_bytes(&self) -> usize {
            self.0.estimated_bytes()
        }
    }

    #[test]
    fn storage_failure_crosses_the_real_command_boundary_without_dirtying_or_breaking_the_session()
    {
        fn open(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
            w.command_open_document(
                Arc::new(Sheet(SheetCells::new(AllocationBudget {
                    cells: 1,
                    content_bytes: 10_000,
                }))),
                Selection::new("Trang tính 1", "A1".parse().unwrap()),
                DateSystem::Y1900,
            )
            .unwrap();
            Outcome::Done
        }
        fn write(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
            let count = p.number("count").unwrap().value() as u32;
            let sheet = &mut w
                .command_content_mut()
                .unwrap()
                .as_any_mut()
                .downcast_mut::<Sheet>()
                .unwrap()
                .0;
            let result = sheet.write_batch((1..=count).map(|row| {
                (
                    vietcell_core::addr::CellAddr::new(row, 1).unwrap(),
                    Cell::value(Value::Number(f64::from(row))),
                )
            }));
            match result {
                Ok(_) => Outcome::Done,
                Err(error) => Outcome::failed(error.to_string()),
            }
        }
        const PARAMS: &[ParamSpec] = &[ParamSpec::required("count", ParamKind::Number, "Count")];
        let mut registry = Registry::new();
        for (id, run, params, undo) in [
            (
                "test.open",
                open as vietcell_engine::cmd::spec::RunFn,
                &[] as &[ParamSpec],
                Undo::ViewOnly,
            ),
            (
                "test.write",
                write as vietcell_engine::cmd::spec::RunFn,
                PARAMS,
                Undo::Undoable,
            ),
        ] {
            registry
                .register(CommandSpec {
                    id: CommandId::new(id).unwrap(),
                    label: "Fixture",
                    description: "Fixture",
                    menu: None,
                    shortcut: None,
                    params,
                    enabled: vietcell_engine::cmd::spec::always,
                    undo,
                    recording: Recording::Recordable,
                    run,
                })
                .unwrap();
        }
        let mut session = Session::new(registry).unwrap();
        assert!(
            session
                .execute("test.open", ParamValues::new())
                .outcome
                .is_complete()
        );
        let failed = session.execute(
            "test.write",
            ParamValues::new().with("count", ParamValue::Number(2.0)),
        );
        assert_eq!(failed.outcome.kind(), "failed");
        assert!(!session.active_document().unwrap().is_modified());
        assert_eq!(session.active_document().unwrap().history().undo_len(), 0);
        assert!(
            session
                .execute(
                    "test.write",
                    ParamValues::new().with("count", ParamValue::Number(1.0))
                )
                .outcome
                .is_complete()
        );
        assert!(
            session
                .execute("history.undo", ParamValues::new())
                .outcome
                .is_complete()
        );
        assert!(!session.active_document().unwrap().is_modified());
    }
}
