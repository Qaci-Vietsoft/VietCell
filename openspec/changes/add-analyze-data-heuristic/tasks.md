# Tasks

## 1. Engine

- [x] 1.1 Add `home.analyzeData` to `crates/engine/src/cmd/collab_extra.rs`: column
      classification (numeric vs. text by sampling, reusing the same scan shape as
      `pivot_recommend`), per-numeric-column summary, chart suggestion, PivotTable suggestion.
      Registered `Undo::ViewOnly` since it never mutates the workbook.
- [x] 1.2 Add the `vi-VN` translation for the command's label ("Analyze data" → "Phân tích dữ
      liệu").
- [x] 1.3 Create `crates/engine/tests/analyze_data_scenarios.rs` (new file) covering: text +
      numeric summary and column-chart suggestion, two numeric columns suggesting a line chart,
      no numeric column reported as a warning, header-only range refused, and no edit made to
      the workbook. Verify: `cargo test -p vietcell-engine --test analyze_data_scenarios`
      (5/5 passing).

## 2. Interface

- [x] 2.1 Add an "Analysis" group to the Home ribbon tab in `crates/ui/src/gridcraft/ribbon.rs`,
      with an Analyze Data button following the Recommended PivotTables pattern: run directly
      against the active selection, or open the parameter dialog when there is none.
- [x] 2.2 Add the binding entry in `crates/ui/src/commands/bindings.rs`.
- [x] 2.3 Add `reaches_home_analyze_data` to `crates/ui/tests/it/bigfeatures.rs`. Verify:
      `cargo test -p vietcell-ui --test it bigfeatures::` (17/17 passing).

## 3. Workspace-wide verification

- [x] 3.1 `cargo check --workspace` clean.
- [x] 3.2 `cargo xtask reachability` clean (224/241 reachable; the one new command bound and
      demonstrated).
- [x] 3.3 `cargo xtask lints` / `boundary` clean.
- [x] 3.4 `openspec validate add-analyze-data-heuristic --strict` passes.

## Workflow follow-up

- Update `docs/feature-matrix.md` and `docs/process/wbs.csv` for CEL-02.7 once reviewed.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
