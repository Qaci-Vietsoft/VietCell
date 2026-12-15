# Tasks

## 1. Fix

- [x] 1.1 Add `theme::ERROR_BACKGROUND` and register it in the existing contrast test's
      background list; verify `cargo test -p vietcell-ui --lib theme::` passes (every text
      colour is legible on it, not just `ERROR`).
- [x] 1.2 Draw a failed outcome inside a filled `egui::Frame` with a bold leading mark in
      `crates/ui/src/shell/status.rs`, leaving success/partial/unsupported rendering unchanged.
- [x] 1.3 Discovered and fixed mid-task: the first attempt used `"⚠"` as the mark and a test run
      panicked with a missing-glyph error from the bundled font. Replaced it with a plain `"!"`.
- [x] 1.4 Add `a_failure_draws_a_warning_mark_that_no_other_outcome_draws` to
      `crates/ui/tests/it/status.rs`, asserting the mark appears for `Failed` and does not
      appear for `Done`, `Partial` or `Unsupported`. Verify:
      `cargo test -p vietcell-ui --test it status::` (5/5 passing).

## 2. Workspace-wide verification

- [x] 2.1 `cargo check --workspace` clean.
- [x] 2.2 `cargo xtask reachability` / `lints` unchanged.
- [x] 2.3 `openspec validate fix-failure-visibility-in-status-bar --strict` passes.

## Workflow follow-up

- Ask the user for concrete repro steps (screenshots, which command, what happened) for the
  other usability complaints ("giao diện", "màu sắc khó dùng") before scoping further changes —
  this one was actionable without them because the cause was visible directly in the code; the
  others were not.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
