use vietcell_engine::cmd::outcome::Warning;
use vietcell_engine::cmd::{
    CommandOutcome, Outcome, ParamKind, ParamSpec, ParamValue, ParamValues, UiRequest,
};
use vietcell_i18n::Catalogue;

#[test]
fn required_type_and_default_are_validated_before_a_body_can_run() {
    const SCHEMA: &[ParamSpec] = &[
        ParamSpec::required("amount", ParamKind::Number, "Amount"),
        ParamSpec::optional("enabled", ParamKind::Logical, "Enabled", "true"),
    ];
    for values in [
        ParamValues::new(),
        ParamValues::new().with("amount", ParamValue::Text("7".into())),
    ] {
        let mut document = 10;
        let result = values.validate(SCHEMA).map(|_| document += 1);
        assert!(result.unwrap_err().to_string().contains("amount"));
        assert_eq!(document, 10);
    }
    let values = ParamValues::new().with("amount", ParamValue::Number(7.0));
    let valid = values.validate(SCHEMA).unwrap();
    assert_eq!(valid.number("amount").unwrap().value(), 7.0);
    assert!(valid.logical("enabled").unwrap().value());
    assert_eq!(valid.defaults().len(), 1);
    assert_eq!(valid.defaults()[0].name, "enabled");
    assert_eq!(valid.defaults()[0].value, ParamValue::Logical(true));
    assert!(
        !values.has("enabled"),
        "validation does not rewrite the caller's raw input"
    );
    assert!(
        valid.number("typo").is_err(),
        "a programmer's wrong name never becomes zero"
    );
}

#[test]
fn transport_parsing_is_typed_and_rejects_unknown_duplicate_and_hostile_values() {
    let schema = [
        ParamSpec::required("n", ParamKind::Number, "Number"),
        ParamSpec::required("cell", ParamKind::Cell, "Cell"),
        ParamSpec::required("range", ParamKind::Range, "Range"),
        ParamSpec::required("text", ParamKind::Text, "Text"),
        ParamSpec::choice("direction", "Direction", &["up", "down"], Some("down")),
    ];
    let values = ParamValues::from_text(
        &schema,
        [
            ("n", "1.25"),
            ("cell", "B2"),
            ("range", "C3:A1"),
            ("text", "Äáº¯k Láº¯k"),
        ],
    )
    .unwrap();
    let valid = values.validate(&schema).unwrap();
    assert_eq!(valid.cell("cell").unwrap().value().to_string(), "B2");
    assert_eq!(valid.range("range").unwrap().value().to_string(), "A1:C3");
    assert_eq!(valid.text("text").unwrap().value(), "Äáº¯k Láº¯k");
    assert_eq!(valid.choice("direction").unwrap().value(), "down");
    for (name, value) in [
        ("n", "NaN"),
        ("n", "inf"),
        ("n", "1,25"),
        ("cell", "XFE1"),
        ("direction", "sideways"),
        ("typo", "5"),
    ] {
        assert!(
            ParamValues::from_text(&schema, [(name, value)]).is_err(),
            "{name}={value}"
        );
    }
    assert!(ParamValues::from_text(&schema, [("n", "1"), ("n", "2")]).is_err());
    assert!(
        ParamValues::new()
            .with("n", ParamValue::Number(f64::NAN))
            .validate(&schema)
            .is_err()
    );
}

#[test]
fn invalid_schemas_fail_even_if_the_caller_supplies_a_value() {
    for schema in [
        vec![ParamSpec::optional("n", ParamKind::Number, "Number", "bad")],
        vec![
            ParamSpec::required("n", ParamKind::Number, "Number"),
            ParamSpec::required("n", ParamKind::Number, "Number"),
        ],
        vec![ParamSpec::choice("n", "Choice", &[], None)],
    ] {
        assert!(
            ParamValues::new()
                .with("n", ParamValue::Number(1.0))
                .validate(&schema)
                .is_err()
        );
    }
}

#[test]
fn shared_formatter_never_calls_partial_unsupported_or_a_dialog_successful() {
    let catalogue = Catalogue::source();
    let outcomes = [
        Outcome::Done,
        Outcome::done_with(vec![Warning::plain("Some formatting was not preserved")]),
        Outcome::Partial {
            done: "A1".into(),
            not_done: "B2".into(),
            warnings: vec![],
        },
        Outcome::Unsupported {
            what: "Not implemented",
        },
        Outcome::failed("Cannot run"),
    ];
    for (i, outcome) in outcomes.into_iter().enumerate() {
        let result = CommandOutcome::from(outcome).format(&catalogue);
        assert_eq!(result.is_success, i < 2);
        assert_eq!(result.exit_code == 0, i < 2);
    }
    let mut request = CommandOutcome::from(Outcome::Done);
    request.ui_request = Some(UiRequest::Dialog {
        command: "cell.set".into(),
        title: "Set cell",
        params: vec![],
    });
    let waiting = request.format(&catalogue);
    assert!(!waiting.is_success);
    assert_eq!(waiting.status, "input-required");
    assert_ne!(waiting.exit_code, 0);
}

#[test]
fn formatter_translates_explanations_and_preserves_machine_ids_addresses_and_defaults() {
    let catalogue = Catalogue::load("vi-VN", r#"
        "Not supported: {reason}" = "ChÆ°a há»— trá»£: {reason}"
        "Not implemented" = "ChÆ°a triá»ƒn khai"
        "Default applied: {name} = {value}" = "DÃ¹ng máº·c Ä‘á»‹nh: {name} = {value}"
        "Deprecated command {retired}; used {current}" = "Lá»‡nh cÅ© {retired}; Ä‘Ã£ dÃ¹ng {current}"
    "#).unwrap();
    let mut result = CommandOutcome::from(Outcome::Unsupported {
        what: "Not implemented",
    });
    result.defaults = ParamValues::new()
        .validate(&[ParamSpec::optional(
            "range",
            ParamKind::Range,
            "Range",
            "A1:B2",
        )])
        .unwrap()
        .defaults()
        .to_vec();
    result.alias = Some(vietcell_engine::cmd::outcome::AliasUse {
        retired: "old.set".into(),
        current: "cell.set".into(),
    });
    let formatted = result.format(&catalogue);
    assert_eq!(formatted.status, "unsupported");
    assert_eq!(formatted.text, "ChÆ°a há»— trá»£: ChÆ°a triá»ƒn khai");
    assert!(formatted.warnings[0].contains("range = A1:B2"));
    assert!(formatted.warnings[1].contains("old.set"));
    assert!(formatted.warnings[1].contains("cell.set"));
}

#[test]
fn aliases_cannot_shadow_commands_form_chains_or_dangle() {
    let mut registry = vietcell_engine::cmd::Registry::new();
    assert!(registry.add_alias("old.set", "cell.set").is_err());
    let spec = vietcell_engine::cmd::CommandSpec {
        id: vietcell_engine::cmd::CommandId::new("cell.set").unwrap(),
        label: "Set cell",
        description: "Set cell",
        menu: None,
        shortcut: None,
        params: &[],
        enabled: vietcell_engine::cmd::spec::always,
        undo: vietcell_engine::cmd::Undo::Undoable,
        recording: vietcell_engine::cmd::Recording::Recordable,
        run: |_, _| Outcome::Done,
    };
    registry.register(spec.clone()).unwrap();
    registry.add_alias("old.set", "cell.set").unwrap();
    assert!(registry.add_alias("cell.set", "cell.set").is_err());
    assert!(registry.add_alias("older.set", "old.set").is_err());
    assert!(registry.add_alias("bad id", "cell.set").is_err());
    let mut collision = spec;
    collision.id = vietcell_engine::cmd::CommandId::new("old.set").unwrap();
    assert!(registry.register(collision).is_err());
    assert_eq!(registry.len(), 1);
}
