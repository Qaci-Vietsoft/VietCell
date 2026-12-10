//! `data.setLocale` changes the view and nothing else.
//!
//! Wrapped in a `#[cfg(test)]` module so the unwrap exemption in `clippy.toml` applies, as in
//! the sibling integration tests.
#[cfg(test)]
mod tests {
    use vietcell_engine::{
        Session,
        cmd::{self, Outcome, ParamValue, ParamValues},
        locale::Source,
    };
    use vietcell_model::Workbook;

    fn session() -> Session {
        let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
        assert_eq!(
            session.execute("file.new", ParamValues::new()).outcome,
            Outcome::Done,
        );
        session
    }

    fn book(session: &Session) -> &Workbook {
        session
            .active_document()
            .unwrap()
            .content()
            .as_any()
            .downcast_ref()
            .unwrap()
    }

    fn set(session: &mut Session, cell: &str, text: &str) {
        let params = ParamValues::new()
            .with("cell", ParamValue::Cell(cell.parse().unwrap()))
            .with("text", ParamValue::Text(text.to_owned()));
        assert_eq!(session.execute("cell.set", params).outcome, Outcome::Done);
    }

    fn set_locale(session: &mut Session, tag: &str) -> Outcome {
        let params = ParamValues::new().with("locale", ParamValue::Text(tag.to_owned()));
        session.execute("data.setLocale", params).outcome
    }

    /// Task 1.5's clause: cell values are byte-identical after a locale switch, and the history
    /// length is unchanged.
    #[test]
    fn switching_the_locale_rewrites_no_value_and_adds_no_undo_step() {
        let mut session = session();
        set(&mut session, "A1", "7,5");
        set(&mut session, "A2", "Hà Nội");
        set(&mut session, "A3", "01/09/2026");

        let before = book(&session).clone();
        let undo_depth_before = session.active_document().unwrap().history().undo_len();

        assert_eq!(set_locale(&mut session, "en-US"), Outcome::Done);
        assert_eq!(
            session.locale().map(|s| s.tag().to_owned()),
            Some("en-US".to_owned()),
        );

        assert_eq!(
            book(&session),
            &before,
            "the locale decides how a value is shown, never what it is: every cell must be \
             byte-identical after the switch",
        );
        assert_eq!(
            session.active_document().unwrap().history().undo_len(),
            undo_depth_before,
            "a locale change must add no undo step, or undoing after it swallows the edit \
             before it -- and a person who changed a separator and then pressed undo meant the \
             edit. This holds because nothing in the document changed; the declaration that \
             says so is asserted separately, since this assertion cannot see it.",
        );

        // And back again, to show the first switch did not quietly normalise anything.
        assert_eq!(set_locale(&mut session, "vi-VN"), Outcome::Done);
        assert_eq!(book(&session), &before);
    }

    #[test]
    fn undo_after_a_locale_change_undoes_the_edit_before_it() {
        let mut session = session();
        set(&mut session, "A1", "7,5");
        assert_eq!(set_locale(&mut session, "en-US"), Outcome::Done);

        assert_eq!(
            session.execute("history.undo", ParamValues::new()).outcome,
            Outcome::Done,
        );
        assert_eq!(
            book(&session)
                .sheets()
                .first()
                .unwrap()
                .cells
                .get("A1".parse().unwrap())
                .cached_value(),
            &vietcell_core::value::Value::Blank,
            "undo must reach past the locale change to the edit, which is what `ViewOnly` is \
             for",
        );
    }

    #[test]
    fn a_locale_with_no_definition_is_refused_and_the_active_one_does_not_move() {
        let mut session = session();
        assert_eq!(set_locale(&mut session, "vi-VN"), Outcome::Done);

        let outcome = set_locale(&mut session, "cs-CZ");
        assert!(
            matches!(
                outcome,
                Outcome::Failed { .. } | Outcome::FailedWithContext { .. }
            ),
            "somebody typed this tag, so answering with a different locale and reporting \
             success would be a lie about what happened: {outcome:?}",
        );
        assert_eq!(
            session.locale().map(|s| s.tag().to_owned()),
            Some("vi-VN".to_owned()),
            "and the refusal must leave the active locale where it was",
        );
    }

    #[test]
    fn the_locale_is_session_state_and_outlives_the_document() {
        let mut session = session();
        assert_eq!(set_locale(&mut session, "en-US"), Outcome::Done);
        assert_eq!(
            session
                .execute("document.close", ParamValues::new())
                .outcome,
            Outcome::Done,
        );
        assert_eq!(
            session.locale().map(|s| s.tag().to_owned()),
            Some("en-US".to_owned()),
            "a person works in one set of conventions whichever workbook is in front of them",
        );
        assert_eq!(
            session.locale().map(|s| s.source),
            Some(Source::Explicit),
            "and the session remembers that they chose it rather than inheriting it",
        );
    }

    #[test]
    fn the_command_is_declared_view_only() {
        // The tests above cannot tell the declaration apart from its opposite. `History::record`
        // returns early when the content did not change, so declaring this command `Undoable`
        // today would also leave the history untouched -- the plant that should have failed
        // those tests did not. The declaration is still what carries the promise: the engine
        // refuses a `ViewOnly` command that writes to a document, so the pair is enforced the
        // moment this command ever touches content. Asserting it here is what catches the
        // change, since nothing else can.
        let session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
        let spec = session
            .registry()
            .specs()
            .find(|spec| spec.id.as_str() == "data.setLocale")
            .expect("the command is registered");
        assert_eq!(spec.undo, cmd::Undo::ViewOnly);
    }

    #[test]
    fn the_command_is_reachable_without_a_document() {
        // Every feature must work without the GUI, and a locale is not about a workbook.
        let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
        assert_eq!(
            set_locale(&mut session, "vi-VN"),
            Outcome::Done,
            "setting conventions before opening anything is the ordinary first run",
        );
    }
}
