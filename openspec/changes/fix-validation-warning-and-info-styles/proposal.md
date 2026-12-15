# Proposal

## Why

`docs/feature-matrix.md` flags Data Validation (CEL-07.4) as having only 2 of its 3 documented
warning levels. Looking at the code found the levels were in fact already fully declared end to
end (`ErrorStyle::Stop | Warning | Information`, parseable from `data.validation`'s `mode`
choice) — but `check_cell_write`, the function every cell write calls through, only ever
consulted `blocks_on_stop()`: when a rule did not block, the write silently succeeded with no
sign the value failed the rule at all. Warning and Information were, in effect, the same thing
as having no rule.

App: VietCell. CEL-07.4 (WBS 2.8 Data — Data Validation). PIC: HuyNV99. Nhánh đề nghị:
`fix-validation-warning-and-info-styles`.

## What Changes

- `check_cell_write` now returns `Result<Vec<Warning>, Outcome>` instead of `Result<(), Outcome>`:
  Stop still refuses the write outright; Warning and Information both let it through and return
  a warning naming the cell, with their own distinct wording.
- `cell.set` (`crates/engine/src/cmd/workbook.rs`) surfaces those warnings as
  `Outcome::DoneWithWarnings` instead of discarding them as a plain `Outcome::Done`.
- The two spell-check replace-word call sites (`crates/engine/src/cmd/spelling_a11y.rs`) keep
  their existing behaviour: they still refuse on Stop, and still do not individually surface a
  Warning/Information notice per replaced cell in a batch operation — that stays explicitly out
  of scope below rather than silently changing a second command's behaviour in the same patch.

Not **BREAKING**: a write that previously silently succeeded past a Warning/Information rule
still succeeds; it now also carries a warning, which is additive to the `Outcome`.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/conditional-formatting-and-validation`: "Validation rules restrict what a cell
  accepts" is modified to state the three error styles and that Warning/Information both report
  the violation rather than allowing it silently.

## Out of scope

- Surfacing per-cell Warning/Information notices during the spell-check batch replace commands —
  those still only honour Stop. A future change can decide whether a batch operation should
  collect and report every cell's validation notice, or whether that is too noisy for a
  multi-cell operation; that is a product decision, not something to default into this fix.
- Any UI change to how a Warning is displayed (e.g. a Yes/No confirm dialog versus a passive
  notice) — the engine now reports the distinction; building separate UI affordances for the two
  styles is unscoped UI work.

## Impact

- `crates/engine/src/cmd/controls.rs::check_cell_write`.
- `crates/engine/src/cmd/workbook.rs::set`.
- `crates/i18n/locales/vi-VN.toml`: two new messages.
- `crates/engine/tests/validation_error_style_scenarios.rs` (new file).
- `docs/feature-matrix.md` / `docs/process/wbs.csv`: update CEL-07.4's status after review.
