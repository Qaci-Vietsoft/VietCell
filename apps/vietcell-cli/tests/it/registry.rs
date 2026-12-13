//! That the command line exposes the whole registry, and says so when it cannot.

use vietcell_cli::output::{self, Form};
use vietcell_engine::cmd::{CommandOutcome, Outcome, outcome::Warning};

#[test]
fn script_preserves_quoted_vietnamese_values_and_windows_paths() {
    let (mut session, catalogue) = vietcell_cli::open().unwrap();
    let result = vietcell_cli::script(
        &mut session,
        &catalogue,
        "cell.set cell=A1 text=\"Nguyễn Vũ Huy\"\nhome.bold\n",
    )
    .unwrap();
    assert_eq!(result.len(), 2);
    let book = session
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<vietcell_model::Workbook>()
        .unwrap();
    assert_eq!(
        book.sheets()
            .first()
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .cached_value(),
        &vietcell_core::value::Value::text("Nguyễn Vũ Huy")
    );
    let result = vietcell_cli::script(
        &mut session,
        &catalogue,
        "file.open path=\"C:\\Missing Folder\\Danh sách.xlsx\"",
    )
    .unwrap();
    let shown = result.first().unwrap().format(&catalogue);
    assert!(!shown.is_success);
    assert!(shown.text.contains("không tồn tại"), "{}", shown.text);
    assert!(
        shown.text.contains(r"C:\Missing Folder\Danh sách.xlsx"),
        "{}",
        shown.text
    );
    let error = vietcell_cli::script(&mut session, &catalogue, "cell.set cell=B1 text=\"unclosed")
        .unwrap_err();
    assert!(error.0.contains("dấu nháy"));
}

#[test]
fn every_command_the_registry_holds_is_listable_and_invocable_by_identifier() {
    let (session, catalogue) = match vietcell_cli::open() {
        Ok(pair) => pair,
        Err(e) => unreachable!("the session must open: {e}"),
    };
    let listed = vietcell_cli::commands(&session, &catalogue);
    let held: Vec<String> = session
        .registry()
        .specs()
        .map(|spec| spec.id.as_str().to_owned())
        .collect();

    assert!(!held.is_empty(), "the registry holds nothing to list");
    let listed_ids: Vec<&str> = listed.iter().map(|entry| entry.id.as_str()).collect();
    for id in &held {
        assert!(
            listed_ids.contains(&id.as_str()),
            "`{id}` is in the registry but the command line does not list it",
        );
    }
    assert_eq!(
        listed.len(),
        held.len(),
        "the listing and the registry disagree about how many commands exist",
    );

    // Invocable by identifier: every one is found by the name it was listed under. Running them
    // all is not the point -- some need a document in a state this test does not set up -- but
    // none may be unreachable by the identifier the listing published.
    for id in &held {
        assert!(
            session.registry().find(id).is_some(),
            "`{id}` was listed but cannot be reached by that identifier",
        );
    }
}

#[test]
fn an_unknown_identifier_fails_naming_it() {
    let (mut session, catalogue) = match vietcell_cli::open() {
        Ok(pair) => pair,
        Err(e) => unreachable!("the session must open: {e}"),
    };
    let error = match vietcell_cli::run(&mut session, &catalogue, "home.nonsense", &[]) {
        Ok(outcome) => unreachable!("an unknown command must not run: {outcome:?}"),
        Err(error) => error.0,
    };
    assert!(
        error.contains("home.nonsense"),
        "the message must name the identifier the caller got wrong: {error:?}",
    );
}

#[test]
fn a_parameter_the_command_does_not_declare_is_refused_naming_it() {
    let (mut session, catalogue) = match vietcell_cli::open() {
        Ok(pair) => pair,
        Err(e) => unreachable!("the session must open: {e}"),
    };
    let error = match vietcell_cli::run(
        &mut session,
        &catalogue,
        "cell.set",
        &["nowhere=1".to_owned()],
    ) {
        Ok(outcome) => unreachable!("an undeclared parameter must not be accepted: {outcome:?}"),
        Err(error) => error.0,
    };
    assert!(
        error.contains("nowhere"),
        "the message must name the parameter: {error:?}",
    );
}

/// An outcome carrying a warning, which no command currently produces on its own.
fn warned() -> CommandOutcome {
    CommandOutcome {
        outcome: Outcome::DoneWithWarnings {
            warnings: vec![Warning::about("Some formatting was not preserved", "B2:D4")],
        },
        ui_request: None,
        defaults: Vec::new(),
        alias: None,
        diagnostic: None,
    }
}

#[test]
fn a_warning_appears_in_both_forms_and_the_machine_form_parses() {
    let (_session, catalogue) = match vietcell_cli::open() {
        Ok(pair) => pair,
        Err(e) => unreachable!("the session must open: {e}"),
    };
    let reported = warned();

    let human = output::outcome(&reported, &catalogue, Form::Human);
    assert!(
        human.contains("B2:D4"),
        "the human form drops the warning: {human:?}",
    );

    let machine = output::outcome(&reported, &catalogue, Form::Machine);
    let parsed: serde_json::Value = match serde_json::from_str(&machine) {
        Ok(parsed) => parsed,
        Err(e) => unreachable!("the machine-readable form must parse as JSON: {e}\n{machine}"),
    };
    let warnings = parsed.get("warnings").and_then(|w| w.as_array());
    let warnings = match warnings {
        Some(warnings) => warnings,
        None => unreachable!("the machine form has no warnings array: {machine}"),
    };
    assert_eq!(
        warnings.len(),
        1,
        "the machine form drops the warning: {machine}",
    );
    assert!(
        warnings
            .first()
            .and_then(|w| w.as_str())
            .is_some_and(|w| w.contains("B2:D4")),
        "the warning lost what it was about: {machine}",
    );
    assert_eq!(
        parsed.get("status").and_then(|s| s.as_str()),
        Some("done-with-warnings"),
        "a program reads the status, and it must not read as a plain success: {machine}",
    );
}
