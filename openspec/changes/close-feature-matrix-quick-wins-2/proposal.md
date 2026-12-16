# Proposal

## Why

`docs/feature-matrix.md` still lists four items as missing or needing a design decision
("Forecast Sheet", "Recommended PivotTables", "Smart chips", and the sheet "Background" image)
that already have working, tested command implementations and ribbon entry points. The listed
"design decisions" (heuristic vs AI for Recommended PivotTables; whether Smart chips carry live
data) are already answered by the shipped code. None of these four has an OpenSpec requirement
documenting its behavior, so there is no spec a reviewer or a future change can check the
implementation against. This change documents the four as they already behave — no behavior
change except adding tests for the two scenarios that have none today: Smart chips (no existing
tests at all) and Forecast Sheet's input-range rejection.

## What Changes

- `analysis/what-if`: add a requirement for Forecast Sheet (`analysis.forecastSheet`) describing
  the linear-trend-plus-optional-seasonality projection, its confidence interval, and its input
  limits, matching `crates/engine/src/cmd/collab_extra.rs::forecast_sheet`. The trend, the
  too-short-history rejection and the season-length-zero case already have tests in
  `crates/engine/tests/forecast_sheet_scenarios.rs`; the input-range rejection (periods,
  confidence, season length) does not yet have one, so this change adds it.
- `io/print-layout`: add a requirement for a sheet's screen-only background image
  (`page.setBackground` / `page.clearBackground`), matching
  `crates/engine/src/cmd/print.rs` — the size cap, the format check, and that it never reaches
  pagination, print or PDF output.
- `analysis/pivot-tables`: add a requirement for Recommended PivotTables (`pivot.recommend`),
  matching `crates/engine/src/cmd/pivot.rs::pivot_recommend` — a deterministic heuristic (first
  text column for rows, first numeric column summed), not an AI suggestion, that explains its
  choice in the result text.
- `model/visual-objects`: add a requirement for Smart chips (`object.insertSmartChip`), matching
  `crates/engine/src/cmd/visual_objects.rs` — a fixed set of kinds (person, file, date, place,
  stock, currency), a required label, and that a chip is a static label/target annotation with no
  live data lookup. This is the one item with no existing test; this change adds
  `scenario_insert_smart_chip_of_each_supported_kind` and
  `scenario_unsupported_chip_kind_is_rejected` (or equivalent names chosen during implementation)
  to cover it before the requirement cites them.
- `docs/feature-matrix.md`: update the four "còn thiếu" / "cần quyết định thiết kế" prose notes to
  say these are now closed by this change. Per the convention established by the already-merged
  `close-feature-matrix-quick-wins` change, the per-row **TT** status column is left untouched
  here and is only flipped after this change is reviewed and merged.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `analysis/what-if`: adds the Forecast Sheet requirement (new requirement, no existing text
  changes).
- `io/print-layout`: adds the sheet background image requirement (new requirement, no existing
  text changes).
- `analysis/pivot-tables`: adds the Recommended PivotTables requirement (new requirement, no
  existing text changes).
- `model/visual-objects`: adds the Smart chips requirement (new requirement, no existing text
  changes); implementation adds the one missing test this requirement needs.

## Impact

- Docs only, no code changes, for Background and Recommended PivotTables:
  `openspec/specs/io/print-layout/spec.md`, `openspec/specs/analysis/pivot-tables/spec.md`, plus
  `docs/feature-matrix.md`.
- For Forecast Sheet: `openspec/specs/analysis/what-if/spec.md` plus one new test added to the
  existing `crates/engine/tests/forecast_sheet_scenarios.rs` (no production-code change).
- For Smart chips: `openspec/specs/model/visual-objects/spec.md` plus new tests added to the
  existing `crates/engine/tests/visual_objects_scenarios.rs` (no production-code change).
- VS-FEAT-01/CEL rows and WBS group (from `docs/process/wbs.csv`, not edited by this change):
  `CEL-07.7` (Forecast Sheet, WBS 2.8, GA, owner HuyNV99, currently recorded `planned`),
  `CEL-05.1` (Background is part of the Page Layout group, WBS 2.6, MVP, owner HuyNV99, currently
  recorded `partial`), `CEL-03.1` (Recommended PivotTables, WBS 2.4, MVP, owner HuyNV99, currently
  recorded `planned`), `CEL-04.2` (Smart chips is part of the Smart chips/Function group, WBS 2.5,
  MVP, owner HuyNV99, currently recorded `done` for the Function half only — its own description
  already notes Smart chips as separate GA scope not covered by that `done`).
- Out of scope, owned elsewhere: updating `docs/process/wbs.csv` and `docs/process/changes.csv`
  (done only after human review, per the same convention as `close-feature-matrix-quick-wins`);
  Data Analysis / Analysis ToolPak, which remains a genuine unbuilt, undecided item per
  `docs/feature-matrix.md`'s own design-decision table.
