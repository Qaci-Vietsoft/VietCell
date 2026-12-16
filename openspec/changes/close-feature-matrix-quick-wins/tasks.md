# Tasks

## 1. analysis/data-tools — Advanced Filter and Column stats

- [x] 1.1 Confirm `data.advancedFilter` already implements criteria-row OR / within-row AND,
      in-place and copy-to-destination modes, and unique-rows restriction
      (`crates/engine/src/cmd/filter_outline.rs::cmd_advanced_filter`), already covered by
      `crates/engine/tests/filter_outline_scenarios.rs`. No code change needed; the spec delta
      documents existing behavior.
- [x] 1.2 Confirm `data.columnStats` already computes total/non-empty/numeric/unique counts and
      numeric min/max/mean (`crates/engine/src/cmd/data_cleanup.rs::column_stats`) — no prior
      test existed. Add `scenario_column_stats_reports_counts_and_numeric_aggregates` and
      `scenario_column_stats_on_a_blank_range_reports_zero_not_an_error` to
      `crates/engine/tests/flash_fill_t2c_scenarios.rs`. Verify:
      `cargo test -p vietcell-engine --test flash_fill_t2c_scenarios` (14/14 passing).

## 2. analysis/pivot-tables — PivotChart follows refresh

- [x] 2.1 Confirm `pivot.insertChart` and the reshape-on-refresh behavior already work end to end
      (`crates/engine/src/cmd/pivot.rs::pivot_insert_chart`, and the "Update any linked
      PivotCharts" block in the refresh path), already covered by
      `crates/engine/tests/pivot_scenarios.rs::scenario_pivot_chart_follows_refresh` and
      `scenario_chart_for_a_deleted_pivot_is_rejected`. No code change needed; the spec delta
      documents existing behavior.

## 3. io/spreadsheet-package — built-in templates

- [x] 3.1 Confirm `file.fromTemplate`'s gradebook and class-roster templates already rename the
      sheet, style the header row and pre-fill a sample row
      (`crates/engine/src/cmd/templates.rs::create`), already covered by
      `crates/engine/tests/files.rs`. No code change needed; the spec delta documents existing
      behavior.

## 4. model/conditional-formatting-and-validation — third warning level and bounded kinds

- [x] 4.1 Confirm the Information error style and the Integer/Decimal/Date/Time/Length/Custom
      validation kinds (added this session) already behave as the modified requirement
      describes (`crates/engine/src/cmd/controls.rs::check_cell_write`), already covered by
      `crates/engine/tests/validation_error_style_scenarios.rs::scenario_info_keeps_the_value_with_informational_wording`
      and `crates/engine/tests/validation_bounded_kinds.rs::scenario_integer_rule_rejects_a_fraction_and_an_out_of_range_whole_number`.
      No code change needed; the spec delta documents existing behavior.

## 5. Workspace-wide verification

- [x] 5.1 `cargo check --workspace` clean.
- [x] 5.2 `cargo test -p vietcell-engine --test flash_fill_t2c_scenarios` passes (14/14, including
      the two new Column stats scenarios).
- [x] 5.3 `openspec validate close-feature-matrix-quick-wins --strict` passes.

## Workflow follow-up

- Update `docs/feature-matrix.md`'s TT column and `docs/process/wbs.csv`'s evidence for CEL-07.2,
  CEL-08.1, CEL-03.4, CEL-01.1 and CEL-07.4 once this change is reviewed, noting that the
  underlying behavior for four of the five rows predates this change — only Column stats got a
  genuinely new test; the rest only needed spec text.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
