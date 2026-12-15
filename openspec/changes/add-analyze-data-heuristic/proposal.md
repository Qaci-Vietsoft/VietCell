# Proposal

## Why

`docs/feature-matrix.md` lists Analyze Data (CEL-02.7, Home tab — Microsoft's Analyze Data /
Copilot, Google's Explore) as having no requirement at all ("Analyze Data... chưa đặc tả"),
and no command existed for it. Unlike Recommended PivotTables and Forecast Sheet, which already
had working code waiting for a spec, this one is genuinely new. The product decision already
made for it is a fixed-rule heuristic, not an AI call: no provider, no consent flow, no hedging
about correctness, because there is nothing probabilistic to hedge.

App: VietCell. CEL-02.7 (WBS 2.3 Home — Analyze Data). PIC: HuyNV99. Nhánh đề nghị:
`add-analyze-data-heuristic`.

## What Changes

- New command `home.analyzeData`: scans a data range's columns the same way
  `pivot.recommend` already does (numeric vs. text, by sampling cell values), then reports a
  short summary of each numeric column (sum, average, min, max), one suggested chart shape and
  one suggested PivotTable shape, as one line of Vietnamese text.
- Bound in the Home ribbon tab, in a new "Analysis" group, following the same pattern as
  Recommended PivotTables: run directly against the active selection when one exists, otherwise
  open the parameter dialog.
- Read-only (`Undo::ViewOnly`): it inspects the workbook and reports; it never edits a cell.

Not **BREAKING**: an entirely new command and control.

## Capabilities

### New Capabilities

- `analysis/data-insights`: fixed-rule heuristics that read a data range and report a summary
  and suggestions, without calling an AI provider — distinct from `analysis/data-tools` (which
  changes data) and from `assist/*` (which is AI-backed and must hedge).

### Modified Capabilities

(none)

## Out of scope

- Any AI-backed variant of this feature — the decision already made is heuristic-only; an AI
  version would belong in `assist/` with its own consent and hedging requirements.
- Descriptive Statistics / Analysis ToolPak (`analysis.describe` and the rest of CEL-07.6) —
  unrelated existing command, already covers a different FR row, not touched here.
- Actually inserting the suggested chart or PivotTable — this command only reports the
  suggestion as text; acting on it means running `pivot.create` or `chart.insert` separately,
  the same way Google Sheets' Explore panel suggests and a separate click inserts.

## Impact

- `crates/engine/src/cmd/collab_extra.rs`: new `analyze_data` function, `ANALYZE_PARAMS`, and a
  `home.analyzeData` registry entry.
- `crates/engine/tests/analyze_data_scenarios.rs` (new file).
- `crates/ui/src/gridcraft/ribbon.rs`: new "Analysis" group in the Home tab.
- `crates/ui/src/commands/bindings.rs`: new binding entry.
- `crates/ui/tests/it/bigfeatures.rs`: new reachability test.
- `crates/i18n/locales/vi-VN.toml`: two new translation entries.
- `docs/feature-matrix.md` / `docs/process/wbs.csv`: update CEL-02.7's status after review.
