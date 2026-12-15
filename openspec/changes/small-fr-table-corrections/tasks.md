# Tasks

## 1. io/foreign-format-import — xls/xlsb/ods named in requirement

- [x] 1.1 Confirm `file.formats` already names xls, xlsb and ods and marks xlsb read-only
      (`crates/engine/src/cmd/file.rs::formats`) — verified against
      `crates/engine/tests/files.rs::format_listing_matches_import_only_save_refusals`, which
      already passes. No code change needed; the spec delta documents existing behavior.

## 2. localization/locale-data — workbook time zone

- [x] 2.1 Confirm `workbook.settings` already stores a time zone defaulting to Asia/Ho_Chi_Minh,
      independent of locale and recalculation mode (`crates/engine/src/cmd/collab_extra.rs::workbook_settings`).
- [x] 2.2 Give `workbook.settings` a read path: report current locale/timezone/recalculation via
      `Outcome::DoneWithContext` instead of bare `Outcome::Done`, so a scenario can verify the
      stored value without a private-struct peek. Added the `vi-VN` translation for the new
      message.
- [x] 2.3 Add `crates/engine/tests/workbook_settings_scenarios.rs` (new file) covering: default
      time zone, setting the time zone without disturbing locale/recalculation, setting
      recalculation without disturbing the time zone, and an empty time zone being refused.
      Verify: `cargo test -p vietcell-engine --test workbook_settings_scenarios` (4/4 passing).
- [x] 2.4 Verify the existing UI reachability test for this command still passes with the changed
      `Outcome` variant: `crates/ui/tests/it/files.rs::reaches_workbook_settings` (passing).

## 3. engine/editing-operations — AutoSum

- [x] 3.1 Confirm `home.autoSum` already exists, is already bound in the Home ribbon, and already
      sums a numeric run above a single target cell or a selected range
      (`crates/engine/src/cmd/formula.rs::auto_sum`).
- [x] 3.2 Add the missing direction: when the column above the target is empty, fall back to the
      numeric run in the row to its left, matching the spec's two-direction requirement.
- [x] 3.3 Update the failure message and its `vi-VN` translation to name both directions
      (`"Enter numbers above or to the left of the AutoSum cell, or select a range"`).
- [x] 3.4 Add `autosum_on_a_single_cell_falls_back_to_the_row_to_the_left` and
      `autosum_on_a_single_cell_with_nothing_adjacent_reports_in_vietnamese` to
      `crates/engine/tests/formulas.rs`. Verify: `cargo test -p vietcell-engine --test formulas`
      (21/21 passing, no regressions).

## 4. model/defined-names-and-tables — named LAMBDA call syntax

- [x] 4.1 Confirm the behavior already works end to end through the pinned `gridcraft-formula`/
      `gridcraft-calc` backend — a name defined as `LAMBDA(...)` is already callable with
      function syntax, and an existing test already demonstrates the happy path
      (`crates/engine/tests/formulas.rs::defined_name_validation_and_named_lambdas_use_the_pinned_parser`).
      No code change needed for the happy path; only the spec and the two error-path tests below
      were missing.
- [x] 4.2 Add `calling_a_named_lambda_with_the_wrong_argument_count_errors_without_panicking` and
      `calling_a_name_that_is_not_a_lambda_reports_unknown_name` to
      `crates/engine/tests/formulas.rs`, confirming a formula error value rather than a panic or
      silent wrong answer. Verify: `cargo test -p vietcell-engine --test formulas` (21/21 passing).

## 5. Workspace-wide verification

- [x] 5.1 `cargo check --workspace` clean.
- [x] 5.2 `cargo xtask reachability` unchanged (223/240 reachable; no new gaps — none of these
      four items touch command registration).
- [x] 5.3 `cargo xtask lints` clean.
- [x] 5.4 `cargo xtask i18n-report` shows no new untranslated strings from this change (the
      pre-existing, unrelated backlog in `ribbon.rs`/`shell.rs` is untouched).
- [x] 5.5 `openspec validate small-fr-table-corrections --strict` passes.

## Workflow follow-up

- Update `docs/feature-matrix.md`'s TT column and `docs/process/wbs.csv`'s evidence for
  CEL-01.1, CEL-01.4, CEL-02.6 and CEL-06.3 once this change is reviewed, noting that the
  underlying behavior for three of the four rows (CEL-01.1, CEL-01.4's time zone part, CEL-06.3)
  predates this change — only the spec text and tests were missing, plus the AutoSum row-to-left
  fallback and the `workbook.settings` read path are the only genuinely new behavior.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
