# Tasks

## 1. Engine

- [x] 1.1 Change `check_cell_write` (`crates/engine/src/cmd/controls.rs`) to return
      `Result<Vec<Warning>, Outcome>`: Stop still returns `Err`, Warning and Information both
      return `Ok(warnings)` with distinct wording instead of silently discarding the violation.
- [x] 1.2 Update `cell.set` (`crates/engine/src/cmd/workbook.rs`) to surface those warnings as
      `Outcome::DoneWithWarnings` rather than a plain `Outcome::Done`.
- [x] 1.3 Confirm the two spell-check replace-word call sites
      (`crates/engine/src/cmd/spelling_a11y.rs`) still compile and still only act on the `Err`
      (Stop) case unchanged — intentionally out of scope per the proposal.
- [x] 1.4 Add the two new `vi-VN` translations (Warning wording, Information wording).
- [x] 1.5 Create `crates/engine/tests/validation_error_style_scenarios.rs` (new file) covering
      Stop refusing the write, Warning keeping the value and reporting it, Information keeping
      the value with its own wording, and a matching value producing no warning at all. Verify:
      `cargo test -p vietcell-engine --test validation_error_style_scenarios` (4/4 passing).

## 2. Regression check

- [x] 2.1 `cargo test -p vietcell-engine --test formulas` (21/21 passing, unaffected).
- [x] 2.2 `cargo test -p vietcell-engine --test home` (9/9 passing, unaffected).
- [x] 2.3 `cargo test -p vietcell-engine --test spelling_a11y_scenarios` (7/8 passing; the one
      failure, `scenario_unavailable_dictionary_is_reported_honestly_in_vietnamese`, is confirmed
      pre-existing and unrelated by reproducing it on the commit before this change).
- [x] 2.4 `cargo test -p vietcell-ui --test it data::` (10/11 passing; the one failure,
      `reaches_data_subtotal`, is a known pre-existing flake unrelated to validation).

## 3. Workspace-wide verification

- [x] 3.1 `cargo check --workspace` clean.
- [x] 3.2 `cargo xtask reachability` / `lints` / `boundary` unchanged.
- [x] 3.3 `openspec validate fix-validation-warning-and-info-styles --strict` passes.

## Workflow follow-up

- Update `docs/feature-matrix.md` and `docs/process/wbs.csv` for CEL-07.4 once reviewed.
- Decide, in a future change, whether the spell-check batch replace commands should also
  surface per-cell validation notices.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
