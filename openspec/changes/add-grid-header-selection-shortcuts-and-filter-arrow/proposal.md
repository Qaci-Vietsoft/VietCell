# Proposal

## Why

The user tested the real exe and reported three concrete gaps: clicking a column or row
header (A, B, C... / 1, 2, 3...) does not select the whole column or row; Ctrl+B and similar
formatting shortcuts do nothing; and a Table's columns have no filter dropdown the way Excel
and Google Sheets draw one automatically. Reading the code confirmed all three:

- `ui/grid-view` already claims "whole-row and whole-column selection" and has a scenario about
  it (`Whole-column selection is bounded work`), but the grid painted the A/B/C and 1/2/3
  headers with no `ui.interact()` at all -- nothing could ever click them.
- The command registry's `CommandSpec.shortcut` field (`Shortcut::control("B")` for Bold) is
  pure metadata: nothing in the shell ever reads it to fire the command on a key press. Ctrl+Z
  and Ctrl+Y work because `shell/history.rs::shortcut` is a separate, hand-written dispatcher;
  Bold/Italic/Underline had no equivalent.
- A Table's header row had no filter affordance drawn at all, even though `data.sort` and
  `data.filterBy` already exist and work -- a user had to know those commands existed and open
  a dialog, rather than clicking the header the way Excel trains every user to.

## What Changes

- Column and row headers are now interactive: a click selects the whole column or row (full
  height / full width). A shift-click is also wired to extend the selection to span every
  column or row between the anchor and the clicked one, reusing the same `selection.set`
  mechanism the tested plain click already goes through -- but it has no automated test of its
  own: `egui_kittest`'s cross-backend `Queryable::click()` has no way to hold a modifier down
  during the click, and this proposal does not add the lower-level raw-event plumbing that
  would. Noted as a real gap, not silently dropped.
- Ctrl+B, Ctrl+I and Ctrl+U now run `home.bold`, `home.italic` and `home.underline` on the
  active selection, the same as clicking their ribbon buttons. They do not fire while a cell's
  text is being edited, consistent with every other shell-level shortcut.
- Every column of a Table's header row draws a small triangle (a vector shape, not a Unicode
  glyph -- see the caught bug below). Clicking it opens a menu to sort the table ascending or
  descending by that column, or clear a filter on it.
- Caught while building the triangle: the first attempt drew it as the Unicode character "⚠"
  and a test run panicked with a missing-glyph error from the bundled interface font. The same
  mistake as the status-bar fix earlier this session, now avoided in the filter arrow by
  drawing a vector polygon instead of relying on font glyph coverage at all.

Not **BREAKING**: new interactive affordances and shortcuts; no existing command, parameter or
file format changes.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `ui/grid-view`: "Selection supports a cell, ranges and several areas" gains the scenario that
  was missing a control -- clicking a header actually does the whole-column/whole-row selection
  the requirement already named.
- `ui/application-shell`: adds a requirement that the shell's own keyboard shortcuts cover basic
  formatting (Bold/Italic/Underline), not only navigation and file operations.
- `model/defined-names-and-tables`: adds a requirement that a table's header row offers a
  filter/sort control per column, discoverable without reading documentation.

## Out of scope

- A full Excel-style filter dropdown (checkbox list of unique values, search box, colour
  filters). The triangle's menu covers sort ascending/descending and clearing a column's filter;
  value-checklist filtering stays reachable through the existing `data.filterBy` dialog. Building
  the full checklist needs its own persisted draft-selection state and is a larger, separate
  piece of work.
- Extending the same shift-click-to-extend gesture to the filter arrow or other new controls.
- Any other shortcut beyond Ctrl+B/I/U (e.g. Ctrl+1 for Format Cells) -- these three were the
  concrete example given; more can follow as their own small change once confirmed wanted.

## Impact

- `crates/ui/src/grid.rs`: new `Action` variants (`SelectColumn`, `ExtendColumn`, `SelectRow`,
  `ExtendRow`, `SortColumn`, `ClearColumnFilter`); header click handling; the table filter arrow.
- `crates/ui/src/shell.rs`: handlers for the new actions; Ctrl+B/I/U dispatch.
- `crates/i18n/locales/vi-VN.toml`: three new translation entries (column/row/filter labels).
- `crates/ui/tests/it/grid_selection.rs`, `keyboard_shortcuts.rs`, `table_filter_arrow.rs` (new
  files).
- `docs/feature-matrix.md`: these were usability gaps inside already-"done" rows (CEL-10.x grid
  view, CEL-03.2 Table), not new FR rows: update their notes after review, not their status.
