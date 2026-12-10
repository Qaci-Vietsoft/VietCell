//! Real workbook edits through the command layer, under Vietnamese input conventions.
//!
//! Wrapped in a `#[cfg(test)]` module so the unwrap exemption declared in `clippy.toml`
//! applies, as in the sibling integration tests. An integration target is built with
//! `--test`, so `cfg(test)` is set here.
#[cfg(test)]
mod tests {
    use vietcell_core::value::Value;
    use vietcell_engine::{
        Session,
        cmd::{self, Outcome, ParamValue, ParamValues},
    };
    use vietcell_model::Workbook;

    fn book(session: &Session) -> &Workbook {
        session
            .active_document()
            .unwrap()
            .content()
            .as_any()
            .downcast_ref()
            .unwrap()
    }
    fn edit(text: &str) -> ParamValues {
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text(text.to_owned()))
    }
    #[test]
    fn real_workbook_edits_use_vietnamese_input_and_shared_history() {
        let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
        assert_eq!(
            session.execute("file.new", ParamValues::new()).outcome,
            Outcome::Done
        );
        assert_eq!(
            session.execute("cell.set", edit("1.234,5")).outcome,
            Outcome::Done
        );
        assert_eq!(
            book(&session).sheets()[0]
                .cells
                .get("A1".parse().unwrap())
                .cached_value(),
            &Value::Number(1234.5)
        );
        let written = book(&session).clone();
        session.execute("history.undo", ParamValues::new());
        assert!(book(&session).sheets()[0].cells.is_empty());
        session.execute("history.redo", ParamValues::new());
        assert_eq!(book(&session), &written);
        assert!(matches!(
            session.execute("cell.set", edit("=SUM(A1)")).outcome,
            Outcome::Unsupported { .. }
        ));
        assert_eq!(book(&session), &written);
        session.execute(
            "selection.set",
            ParamValues::new().with("cell", ParamValue::Cell("B2".parse().unwrap())),
        );
        assert_eq!(
            session.active_document().unwrap().selection().active_cell,
            "B2".parse().unwrap()
        );
        session.execute("history.undo", ParamValues::new());
        assert!(book(&session).sheets()[0].cells.is_empty());
        assert_eq!(
            session.active_document().unwrap().selection().active_cell,
            "A1".parse().unwrap()
        );
    }
}
