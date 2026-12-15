# Proposal

## Why

`docs/feature-matrix.md` lists Forecast Sheet (CEL-07.7) as "Chưa có" (not built). Investigating
found `analysis.forecastSheet` already exists and already does linear-trend forecasting with
confidence bands — the gap is narrower than the matrix suggests: it has no seasonal component,
which is the specific decision already made for this feature ("Linear trend + seasonal, kiểu
Excel FORECAST.ETS"). This change adds that missing half and gives the whole command its first
engine-level test coverage, which it also had none of.

App: VietCell. CEL-07.7 (WBS 2.8 Data — Forecast Sheet). PIC: HuyNV99. Nhánh đề nghị:
`add-forecast-seasonality`.

## What Changes

- `analysis.forecastSheet` accepts a new optional `seasonLength` parameter (0 = none, the
  existing behaviour unchanged). When set to 2 or more, an additive seasonal component is
  estimated from the per-phase mean of the detrended residuals, centred to zero so it never
  shifts the trend, and added to both the historical fit (for the confidence band) and the
  forecast.
- An explicit `seasonLength` that the data cannot support (fewer than two full cycles) is
  refused with a message naming how many values the cycle needs.
- Engine test coverage for the whole command: a perfectly linear series lands exactly on the
  trend line with a zero-width band, an unsupported seasonal cycle is refused, a seasonal
  pattern measurably narrows the confidence band relative to the same data without it, and
  disabling seasonality (the default) is unchanged from before this change.

Not **BREAKING**: `seasonLength` defaults to 0, which reproduces the exact prior behaviour.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `analysis/what-if`: adds a Forecast Sheet requirement (linear trend with an optional additive
  seasonal component), grouped here because it is implemented alongside Goal Seek, Scenario
  Manager, Data Table and Solver in the same command module and is, like them, a what-if
  analysis tool projecting values rather than a data-cleanup or pivot operation.

## Out of scope

- Automatic seasonal-period detection (autocorrelation-based, as Excel's FORECAST.ETS does
  internally) — `seasonLength` is an explicit parameter here, which is honest about what the
  command does and does not infer, and is a smaller, lower-risk piece of work than detection.
- Multiplicative seasonality, damped trend, or any other ETS variant beyond additive trend +
  additive season.
- Data Analysis / Analysis ToolPak (CEL-07.6's own sub-item) — out of scope per the earlier
  decision to treat it as its own future change.

## Impact

- `crates/engine/src/cmd/collab_extra.rs::forecast_sheet` and `FORECAST_PARAMS`.
- `crates/i18n/locales/vi-VN.toml` (one new message for the unsupported-cycle-length error).
- `crates/engine/tests/forecast_sheet_scenarios.rs` (new file; the command had no engine test
  file before this change).
- `docs/feature-matrix.md` / `docs/process/wbs.csv`: update CEL-07.7's status after review.
