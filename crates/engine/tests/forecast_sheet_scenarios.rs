#![cfg(test)]
//! `analysis.forecastSheet`: linear trend with confidence bands, and an optional additive
//! seasonal component layered on top of the same trend.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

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

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn put(s: &mut Session, address: &str, text: &str) {
    let o = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        o.outcome.is_complete(),
        "cell.set {address} must succeed: {o:?}"
    );
}

fn forecast_sheet(s: &Session) -> &Sheet {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    };
    match book.sheet_named("Dự báo") {
        Some(sheet) => sheet,
        None => unreachable!("forecast sheet must have been created"),
    }
}

fn number_at(sheet: &Sheet, row: u32, col: u32) -> f64 {
    let addr = CellAddr::new(row, col).unwrap();
    match sheet.cells.get(addr).cached_value() {
        Value::Number(n) => *n,
        other => unreachable!("expected a number at ({row},{col}), got {other:?}"),
    }
}

/// Scenario: a perfectly linear series forecasts exactly on the line with a zero-width band
#[test]
fn scenario_perfectly_linear_series_forecasts_on_the_line() {
    let mut s = session();
    for (i, v) in [2.0, 4.0, 6.0, 8.0, 10.0].iter().enumerate() {
        put(&mut s, &format!("A{}", i + 1), &v.to_string());
    }
    let out = s.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A5".into()))
            .with("periods", ParamValue::Number(2.0)),
    );
    assert!(
        out.outcome.is_complete(),
        "{}",
        out.format(&vi_catalogue()).text
    );

    let sheet = forecast_sheet(&s);
    // Rows 2..6 hold the five historical points; rows 7, 8 hold the two forecast points.
    assert_eq!(
        number_at(sheet, 7, 3),
        12.0,
        "first forecast point continues the line"
    );
    assert_eq!(
        number_at(sheet, 8, 3),
        14.0,
        "second forecast point continues the line"
    );
    assert!(
        (number_at(sheet, 7, 4) - 12.0).abs() < 1e-9,
        "a perfectly linear series has a zero-width confidence band"
    );
}

/// Scenario: an invalid seasonal cycle length is rejected
#[test]
fn scenario_seasonal_cycle_too_long_for_the_data_is_rejected() {
    let mut s = session();
    for (i, v) in [1.0, 2.0, 3.0, 4.0, 5.0].iter().enumerate() {
        put(&mut s, &format!("A{}", i + 1), &v.to_string());
    }
    let out = s.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A5".into()))
            .with("seasonLength", ParamValue::Number(3.0)),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("ít nhất 6"),
        "unexpected error text: {}",
        formatted.text
    );
}

fn run_forecast(s: &mut Session, season_length: f64) -> f64 {
    let out = s.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A8".into()))
            .with("periods", ParamValue::Number(4.0))
            .with("seasonLength", ParamValue::Number(season_length)),
    );
    assert!(
        out.outcome.is_complete(),
        "{}",
        out.format(&vi_catalogue()).text
    );
    let sheet = forecast_sheet(s);
    // Rows 2..10 hold the eight historical points; rows 10..14 hold the four forecast points.
    // The confidence-band width at the first forecast point is a stand-in for how much
    // unexplained variance is left after fitting: enabling a real seasonal component must
    // explain some of that variance, so the band can only get narrower, never wider.
    number_at(sheet, 10, 5) - number_at(sheet, 10, 4)
}

/// Scenario: a seasonal pattern that actually matches the data narrows the forecast's
/// confidence band, because the seasonal indices are literally the per-phase mean residual —
/// the least-squares-optimal adjustment for that phase, so in-sample error can only fall
#[test]
fn scenario_seasonal_component_narrows_the_confidence_band() {
    let series = [12.0, 9.0, 13.0, 6.0, 12.0, 9.0, 13.0, 6.0];

    let mut without = session();
    for (i, v) in series.iter().enumerate() {
        put(&mut without, &format!("A{}", i + 1), &v.to_string());
    }
    let width_without_season = run_forecast(&mut without, 0.0);

    let mut with = session();
    for (i, v) in series.iter().enumerate() {
        put(&mut with, &format!("A{}", i + 1), &v.to_string());
    }
    let width_with_season = run_forecast(&mut with, 4.0);

    assert!(
        width_with_season < width_without_season,
        "seasonal band ({width_with_season}) must be narrower than the plain linear band \
         ({width_without_season})"
    );
}

/// Scenario: periods, confidence and season length outside their documented ranges are rejected
#[test]
fn scenario_out_of_range_inputs_are_rejected() {
    let seed = |s: &mut Session| {
        for (i, v) in [1.0, 2.0, 3.0, 4.0, 5.0].iter().enumerate() {
            put(s, &format!("A{}", i + 1), &v.to_string());
        }
    };

    let mut periods_too_low = session();
    seed(&mut periods_too_low);
    let out = periods_too_low.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A5".into()))
            .with("periods", ParamValue::Number(0.0)),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("từ 1 đến 1000"),
        "unexpected error text: {}",
        formatted.text
    );

    let mut periods_too_high = session();
    seed(&mut periods_too_high);
    let out = periods_too_high.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A5".into()))
            .with("periods", ParamValue::Number(1001.0)),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.format(&vi_catalogue()).text.contains("từ 1 đến 1000"),
        "unexpected error text: {}",
        out.format(&vi_catalogue()).text
    );

    let mut confidence_out_of_range = session();
    seed(&mut confidence_out_of_range);
    let out = confidence_out_of_range.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A5".into()))
            .with("confidence", ParamValue::Number(1.0)),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("khoảng (0, 1)"),
        "unexpected error text: {}",
        formatted.text
    );

    let mut season_too_long = session();
    seed(&mut season_too_long);
    let out = season_too_long.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A5".into()))
            .with("seasonLength", ParamValue::Number(367.0)),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("từ 0 đến 366"),
        "unexpected error text: {}",
        formatted.text
    );
}

/// Scenario: disabling seasonality (the default) behaves exactly as it did before this field
/// existed -- a flat trend's forecast does not pick up a seasonal offset it was never asked for
#[test]
fn scenario_season_length_zero_is_unchanged_from_plain_linear_forecast() {
    let mut s = session();
    for (i, v) in [5.0, 5.0, 5.0, 5.0, 5.0].iter().enumerate() {
        put(&mut s, &format!("A{}", i + 1), &v.to_string());
    }
    let out = s.execute(
        "analysis.forecastSheet",
        ParamValues::new()
            .with("values", ParamValue::Text("A1:A5".into()))
            .with("periods", ParamValue::Number(1.0)),
    );
    assert!(
        out.outcome.is_complete(),
        "{}",
        out.format(&vi_catalogue()).text
    );
    let sheet = forecast_sheet(&s);
    assert_eq!(number_at(sheet, 7, 3), 5.0);
}
