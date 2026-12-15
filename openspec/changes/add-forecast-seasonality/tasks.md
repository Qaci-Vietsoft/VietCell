# Tasks

## 1. Engine: seasonal component

- [x] 1.1 Add the `seasonLength` optional parameter to `FORECAST_PARAMS`, defaulting to `0`
      (no seasonality, reproducing prior behaviour exactly).
- [x] 1.2 Validate `seasonLength` is finite and in `[0, 366]`; refuse an explicit cycle the data
      cannot support (fewer than two full cycles) naming how many values it needs.
- [x] 1.3 Compute additive seasonal indices from the per-phase mean of the linear-trend
      residuals, centred to zero, and apply them to both the in-sample SSE/SE calculation and
      every forecast point at its own phase.

## 2. Tests

- [x] 2.1 Create `crates/engine/tests/forecast_sheet_scenarios.rs` (the command had none):
      perfectly-linear-series exact forecast with zero-width band, unsupported seasonal cycle
      rejected, seasonal component narrows the confidence band relative to the same data without
      it, and `seasonLength = 0` unchanged from plain linear. Verify:
      `cargo test -p vietcell-engine --test forecast_sheet_scenarios` (4/4 passing).
- [x] 2.2 Confirm the existing UI reachability test is unaffected:
      `cargo test -p vietcell-ui --test it bigfeatures::reaches_analysis_forecast_sheet`
      (passing).

## 3. Workspace-wide verification

- [x] 3.1 `cargo check --workspace` clean.
- [x] 3.2 `cargo xtask reachability` / `lints` unchanged.
- [x] 3.3 `openspec validate add-forecast-seasonality --strict` passes.

## Workflow follow-up

- Update `docs/feature-matrix.md` and `docs/process/wbs.csv` for CEL-07.7 once reviewed, noting
  the linear-trend half predates this change.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
