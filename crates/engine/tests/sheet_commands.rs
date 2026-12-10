//! The sheet commands, through a real session.
//!
//! Wrapped in a `#[cfg(test)]` module so the unwrap exemption in `clippy.toml` applies, as in
//! the sibling integration tests.
#[cfg(test)]
mod tests {
    use vietcell_core::value::Value;
    use vietcell_engine::{
        Session,
        cmd::{self, Outcome, ParamValue, ParamValues},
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

    fn text(key: &str, value: &str) -> (String, ParamValue) {
        (key.to_owned(), ParamValue::Text(value.to_owned()))
    }

    fn run(session: &mut Session, id: &str, args: &[(String, ParamValue)]) -> Outcome {
        let mut params = ParamValues::new();
        for (name, value) in args {
            params = params.with(name.clone(), value.clone());
        }
        session.execute(id, params).outcome
    }

    /// The name the default workbook gives its one sheet.
    fn first_name(session: &Session) -> String {
        book(session).sheets()[0].name().to_owned()
    }

    #[test]
    fn deleting_the_only_visible_sheet_is_refused() {
        let mut session = session();
        let only = first_name(&session);
        assert_eq!(book(&session).sheets().len(), 1);

        let outcome = run(&mut session, "sheet.delete", &[text("sheet", &only)]);
        assert!(
            matches!(outcome, Outcome::Failed { .. }),
            "a workbook with no visible sheet is not a workbook: {outcome:?}",
        );
        assert_eq!(
            book(&session).sheets().len(),
            1,
            "and the refusal must leave the sheet where it was",
        );

        // Hiding the last visible sheet is the same mistake by another route.
        let outcome = run(
            &mut session,
            "sheet.visibility",
            &[
                text("sheet", &only),
                ("state".to_owned(), ParamValue::Choice("hidden".to_owned())),
            ],
        );
        assert!(
            matches!(outcome, Outcome::Failed { .. }),
            "hiding the only visible sheet must be refused too: {outcome:?}",
        );
    }

    #[test]
    fn a_copy_is_independent_of_the_sheet_it_came_from() {
        let mut session = session();
        let original = first_name(&session);

        // Put something in the original, so there is something to duplicate.
        let mut params = ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("7,5".to_owned()));
        assert_eq!(session.execute("cell.set", params).outcome, Outcome::Done);

        assert_eq!(
            run(
                &mut session,
                "sheet.copy",
                &[text("sheet", &original), text("name", "Bản sao")],
            ),
            Outcome::Done,
        );

        let sheets = book(&session).sheets();
        assert_eq!(sheets.len(), 2, "the copy is a second sheet");
        let copy = sheets
            .iter()
            .find(|s| s.name() == "Bản sao")
            .expect("the copy is named what we asked");
        assert_eq!(
            copy.cells.get("A1".parse().unwrap()).cached_value(),
            &Value::Number(7.5),
            "the copy carries the original's content",
        );

        // Change the copy, and the original must not move.
        params = ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("9".to_owned()));
        assert_eq!(
            run(
                &mut session,
                "selection.set",
                &[("cell".to_owned(), ParamValue::Cell("A1".parse().unwrap()))],
            ),
            Outcome::Done,
        );
        assert_eq!(session.execute("cell.set", params).outcome, Outcome::Done);

        let sheets = book(&session).sheets();
        let original_sheet = sheets
            .iter()
            .find(|s| s.name() == original)
            .expect("the original is still there");
        let copy = sheets
            .iter()
            .find(|s| s.name() == "Bản sao")
            .expect("so is the copy");
        assert_ne!(
            original_sheet
                .cells
                .get("A1".parse().unwrap())
                .cached_value(),
            copy.cells.get("A1".parse().unwrap()).cached_value(),
            "editing one sheet changed the other, so the copy shares storage with its original",
        );
    }

    #[test]
    fn an_undone_delete_restores_the_sheet_with_its_content_and_its_position() {
        let mut session = session();
        let first = first_name(&session);

        assert_eq!(
            run(&mut session, "sheet.add", &[text("name", "Giữa")]),
            Outcome::Done,
        );
        assert_eq!(
            run(&mut session, "sheet.add", &[text("name", "Cuối")]),
            Outcome::Done,
        );
        let before: Vec<String> = book(&session)
            .sheets()
            .iter()
            .map(|s| s.name().to_owned())
            .collect();
        assert_eq!(before, vec![first, "Giữa".to_owned(), "Cuối".to_owned()]);
        let whole = book(&session).clone();

        assert_eq!(
            run(&mut session, "sheet.delete", &[text("sheet", "Giữa")]),
            Outcome::Done,
        );
        assert_eq!(book(&session).sheets().len(), 2);

        session.execute("history.undo", ParamValues::new());
        let after: Vec<String> = book(&session)
            .sheets()
            .iter()
            .map(|s| s.name().to_owned())
            .collect();
        assert_eq!(
            after, before,
            "undo must put the sheet back where it was, not at the end",
        );
        assert_eq!(
            book(&session),
            &whole,
            "and must restore the whole sheet, not only its name and place",
        );
    }

    #[test]
    fn a_sheet_that_does_not_exist_is_refused_rather_than_ignored() {
        let mut session = session();
        for (id, args) in [
            ("sheet.delete", vec![text("sheet", "Không có")]),
            (
                "sheet.rename",
                vec![text("sheet", "Không có"), text("name", "Mới")],
            ),
            (
                "sheet.copy",
                vec![text("sheet", "Không có"), text("name", "Mới")],
            ),
            (
                "sheet.tabColour",
                vec![text("sheet", "Không có"), text("colour", "08774D")],
            ),
        ] {
            let outcome = run(&mut session, id, &args);
            assert!(
                matches!(outcome, Outcome::Failed { .. }),
                "{id} on a sheet that does not exist must fail: {outcome:?}",
            );
        }
        assert_eq!(book(&session).sheets().len(), 1, "and change nothing");
    }

    #[test]
    fn a_tab_colour_is_set_and_cleared_and_a_bad_one_is_refused() {
        let mut session = session();
        let only = first_name(&session);

        assert_eq!(
            run(
                &mut session,
                "sheet.tabColour",
                &[text("sheet", &only), text("colour", "08774D")],
            ),
            Outcome::Done,
        );
        assert_eq!(
            book(&session).sheets()[0].tab_colour,
            Some([0x08, 0x77, 0x4D]),
            "VietCell's own green, as the brand records it",
        );

        assert_eq!(
            run(
                &mut session,
                "sheet.tabColour",
                &[text("sheet", &only), text("colour", "")],
            ),
            Outcome::Done,
        );
        assert_eq!(
            book(&session).sheets()[0].tab_colour,
            None,
            "an empty value clears the colour",
        );

        let outcome = run(
            &mut session,
            "sheet.tabColour",
            &[text("sheet", &only), text("colour", "xanh lá")],
        );
        assert!(
            matches!(outcome, Outcome::Failed { .. }),
            "a colour name is not a colour here: {outcome:?}",
        );
    }

    #[test]
    fn the_unhide_list_shows_only_hidden_sheets_and_a_very_hidden_one_can_be_made_visible() {
        let mut session = session();
        let first = first_name(&session);
        assert_eq!(
            run(&mut session, "sheet.add", &[text("name", "Ẩn")]),
            Outcome::Done,
        );
        assert_eq!(
            run(&mut session, "sheet.add", &[text("name", "Rất ẩn")]),
            Outcome::Done,
        );

        for (sheet, state) in [("Ẩn", "hidden"), ("Rất ẩn", "veryHidden")] {
            assert_eq!(
                run(
                    &mut session,
                    "sheet.visibility",
                    &[
                        text("sheet", sheet),
                        ("state".to_owned(), ParamValue::Choice(state.to_owned())),
                    ],
                ),
                Outcome::Done,
            );
        }

        let offered: Vec<String> = book(&session)
            .unhide_list()
            .map(|s| s.name().to_owned())
            .collect();
        assert_eq!(
            offered,
            vec!["Ẩn".to_owned()],
            "the unhide list offers hidden sheets only: a visible one needs no unhiding, and a              very hidden one is not offered to a person at all",
        );
        assert!(
            !offered.contains(&first),
            "the visible sheet must not be offered",
        );

        // A very hidden sheet is still reachable by command, which is the only way back.
        assert_eq!(
            run(
                &mut session,
                "sheet.visibility",
                &[
                    text("sheet", "Rất ẩn"),
                    ("state".to_owned(), ParamValue::Choice("visible".to_owned())),
                ],
            ),
            Outcome::Done,
        );
        let visible: Vec<String> = book(&session)
            .sheets()
            .iter()
            .filter(|s| s.visibility() == vietcell_model::sheet::visibility::Visibility::Visible)
            .map(|s| s.name().to_owned())
            .collect();
        assert!(
            visible.contains(&"Rất ẩn".to_owned()),
            "a very hidden sheet becomes visible by command: {visible:?}",
        );
    }
}
