#![cfg(test)]
//! `workbook.settings`: locale, time zone and recalculation mode, read and written through the
//! same command.

use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    }
}

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(r) => r,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    let open = s.execute("file.new", ParamValues::new());
    assert!(
        open.outcome.is_complete(),
        "file.new must succeed: {open:?}"
    );
    s
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let o = s.execute(id, params);
    assert!(
        o.outcome.is_complete(),
        "{id} must succeed: {}",
        o.format(&vi_catalogue()).text
    );
    o
}

fn settings_text(o: &CommandOutcome) -> String {
    o.format(&vi_catalogue()).text
}

/// Scenario: time zone defaults to Asia/Ho_Chi_Minh
#[test]
fn scenario_time_zone_defaults_to_asia_ho_chi_minh() {
    let mut s = session();
    let out = run_ok(&mut s, "workbook.settings", ParamValues::new());
    assert!(
        settings_text(&out).contains("Asia/Ho_Chi_Minh"),
        "unexpected settings text: {}",
        settings_text(&out)
    );
}

/// Scenario: setting the time zone leaves locale and recalculation mode alone
#[test]
fn scenario_setting_time_zone_leaves_locale_and_recalculation_alone() {
    let mut s = session();
    run_ok(
        &mut s,
        "workbook.settings",
        ParamValues::new().with("recalculation", ParamValue::Text("manual".into())),
    );
    let out = run_ok(
        &mut s,
        "workbook.settings",
        ParamValues::new().with("timezone", ParamValue::Text("Asia/Bangkok".into())),
    );
    let text = settings_text(&out);
    assert!(text.contains("Asia/Bangkok"), "unexpected text: {text}");
    assert!(
        text.contains("manual"),
        "recalculation must still read manual: {text}"
    );
}

/// Scenario: changing locale or recalculation mode leaves the time zone alone
#[test]
fn scenario_changing_recalculation_leaves_time_zone_alone() {
    let mut s = session();
    run_ok(
        &mut s,
        "workbook.settings",
        ParamValues::new().with("timezone", ParamValue::Text("Asia/Bangkok".into())),
    );
    let out = run_ok(
        &mut s,
        "workbook.settings",
        ParamValues::new().with("recalculation", ParamValue::Text("manual".into())),
    );
    let text = settings_text(&out);
    assert!(
        text.contains("Asia/Bangkok"),
        "time zone must survive: {text}"
    );
    assert!(text.contains("manual"), "unexpected text: {text}");
}

/// Scenario: an empty time zone is refused
#[test]
fn scenario_empty_time_zone_is_refused() {
    let mut s = session();
    let before = run_ok(&mut s, "workbook.settings", ParamValues::new());
    let before_text = settings_text(&before);

    let out = s.execute(
        "workbook.settings",
        ParamValues::new().with("timezone", ParamValue::Text("".into())),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Múi giờ không được để trống"),
        "unexpected error text: {}",
        formatted.text
    );

    let after = run_ok(&mut s, "workbook.settings", ParamValues::new());
    assert_eq!(
        settings_text(&after),
        before_text,
        "a refused empty time zone must not have changed the stored settings"
    );
}
