#[cfg(test)]
mod tests {
    use vietcell_engine::{
        Session,
        cmd::{self, ParamValue, ParamValues},
    };
    use vietcell_i18n::Catalogue;
    use vietcell_model::Workbook;
    fn session() -> Session {
        let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
        s.execute("file.new", ParamValues::new());
        s
    }
    fn run(
        s: &mut Session,
        id: &str,
        pairs: &[(&str, &str)],
    ) -> vietcell_engine::cmd::CommandOutcome {
        let schema = s.registry().find(id).unwrap().params;
        let params = ParamValues::from_text(schema, pairs.iter().copied()).unwrap();
        s.execute(id, params)
    }
    fn book(s: &Session) -> &Workbook {
        s.active_document()
            .unwrap()
            .content()
            .as_any()
            .downcast_ref()
            .unwrap()
    }
    fn selected(s: &Session) -> &str {
        &s.active_document().unwrap().selection().sheet
    }
    #[test]
    fn rename_hide_delete_and_undo_keep_a_visible_selection() {
        let mut s = session();
        assert!(
            run(&mut s, "sheet.add", &[("name", "Báo cáo")])
                .outcome
                .is_complete()
        );
        assert_eq!(selected(&s), "Báo cáo");
        assert!(
            run(
                &mut s,
                "sheet.rename",
                &[("sheet", "Báo cáo"), ("name", "Kế hoạch")]
            )
            .outcome
            .is_complete()
        );
        assert_eq!(selected(&s), "Kế hoạch");
        assert!(
            s.execute(
                "cell.set",
                ParamValues::new()
                    .with("cell", ParamValue::Cell("A1".parse().unwrap()))
                    .with("text", ParamValue::Text("42".to_owned()))
            )
            .outcome
            .is_complete()
        );
        let saved = book(&s).clone();
        for operation in ["sheet.visibility", "sheet.delete"] {
            let pairs = if operation == "sheet.visibility" {
                vec![("sheet", "Kế hoạch"), ("state", "hidden")]
            } else {
                vec![("sheet", "Kế hoạch")]
            };
            assert!(run(&mut s, operation, &pairs).outcome.is_complete());
            assert_eq!(selected(&s), "Trang 1");
            assert!(
                s.execute("history.undo", ParamValues::new())
                    .outcome
                    .is_complete()
            );
            assert_eq!(selected(&s), "Kế hoạch");
            assert_eq!(book(&s), &saved);
        }
        assert!(
            run(&mut s, "sheet.activate", &[("sheet", "Trang 1")])
                .outcome
                .is_complete()
        );
        assert_eq!(selected(&s), "Trang 1");
        assert!(
            s.execute("history.undo", ParamValues::new())
                .outcome
                .is_complete()
        );
        assert_eq!(selected(&s), "Kế hoạch");
        assert!(book(&s).sheet_named("Kế hoạch").unwrap().cells.is_empty());
    }
    #[test]
    fn invalid_names_are_translated_with_the_conflict_and_leave_the_document_unchanged() {
        let mut s = session();
        let vi = Catalogue::vietnamese().unwrap();
        let before = book(&s).clone();
        let duplicate = run(&mut s, "sheet.add", &[("name", "TRANG 1")]);
        assert_eq!(duplicate.format(&vi).status, "failed");
        assert!(duplicate.format(&vi).text.contains("Trang 1"));
        assert!(duplicate.format(&vi).text.contains("đã tồn tại"));
        assert_eq!(book(&s), &before);
        let invalid = run(
            &mut s,
            "sheet.rename",
            &[("sheet", "Trang 1"), ("name", "Sai/tên")],
        );
        assert!(invalid.format(&vi).text.contains('/'));
        assert!(invalid.format(&vi).text.contains("ký tự"));
        assert_eq!(book(&s), &before);
        assert!(
            !run(
                &mut s,
                "sheet.move",
                &[("sheet", "Trang 1"), ("position", "1.5")]
            )
            .outcome
            .is_complete()
        );
    }
}
