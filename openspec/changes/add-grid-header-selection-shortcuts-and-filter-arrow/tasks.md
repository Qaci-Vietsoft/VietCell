# Tasks

## 1. Column and row header selection

- [x] 1.1 Add `Action::SelectColumn`/`ExtendColumn`/`SelectRow`/`ExtendRow` to
      `crates/ui/src/grid.rs`, and wire `ui.interact()` on the column/row header cells (they had
      none before -- only painted, never interactive).
- [x] 1.2 Add `select_column`/`extend_column`/`select_row`/`extend_row` to
      `crates/ui/src/shell.rs`, mirroring the existing `select`/`extend` (cell) pattern through
      `selection.set`.
- [x] 1.3 Add `crates/ui/tests/it/grid_selection.rs` (new file): clicking a column header
      selects the full column (A1:A{MAX_ROW}, etc.), clicking a row header selects the full row.
      Verify: `cargo test -p vietcell-ui --test it grid_selection::` (2/2 passing).
- [x] 1.4 Shift-click extend is implemented but has no automated test: `egui_kittest`'s
      `Queryable::click()` has no modifier parameter. Documented as a known gap in the proposal
      rather than silently untested.

## 2. Formatting keyboard shortcuts

- [x] 2.1 Add Ctrl+B/I/U dispatch to `crates/ui/src/shell.rs`'s existing keyboard-event match
      (alongside Ctrl+F/H/K/N), gated the same way as those: skipped while a cell's text has
      focus.
- [x] 2.2 Add `crates/ui/tests/it/keyboard_shortcuts.rs` (new file): Ctrl+B/I/U each toggle their
      style, and none fire during cell text-edit mode. Verify:
      `cargo test -p vietcell-ui --test it keyboard_shortcuts::` (4/4 passing).

## 3. Table header filter arrow

- [x] 3.1 Draw a vector triangle (not a Unicode glyph) on each column of a table's header row in
      `crates/ui/src/grid.rs`, reusing `data.sort` and `data.filterBy`, both of which already
      existed and worked -- only the visible control was missing.
- [x] 3.2 Discovered and avoided mid-task: the status-bar fix earlier this session hit a
      missing-glyph panic from using "⚠" as text; this triangle is drawn as
      `egui::Shape::convex_polygon` from the start instead of risking the same bug with a
      different glyph.
- [x] 3.3 Add `crates/ui/tests/it/table_filter_arrow.rs` (new file): every column of a table's
      header row draws a queryable filter button, and using it to sort ascending reorders the
      table body. Verify: `cargo test -p vietcell-ui --test it table_filter_arrow::` (2/2
      passing).

## 4. Regression check

- [x] 4.1 `cargo test -p vietcell-ui --test it bigfeatures::` (17/17 passing, unaffected).
- [x] 4.2 `cargo test -p vietcell-ui --test it table_design::` (11/11 passing, unaffected by the
      header/filter-arrow changes to the same rendering area).
- [x] 4.3 `cargo test -p vietcell-ui --test it history::` (2/2 passing; confirms the shared
      keyboard-event match in `shell.rs` still dispatches Ctrl+Z/Y correctly after adding
      Ctrl+B/I/U next to it).
- [x] 4.4 Pre-existing, unrelated failures confirmed by reproducing them with today's change
      stashed out: `home::` (11 tests), `axis_format::` (3 tests), `insert::` (5 tests). None
      reference column/row headers, keyboard shortcuts, or tables.

## 5. Workspace-wide verification

- [x] 5.1 `cargo check --workspace` clean.
- [x] 5.2 `cargo xtask reachability` / `lints` / `boundary` unchanged (these are grid-internal
      `Action` variants dispatching to already-registered, already-reachable commands, not new
      registry entries).
- [x] 5.3 `openspec validate add-grid-header-selection-shortcuts-and-filter-arrow --strict`
      passes.

## Workflow follow-up

- Ask the user to confirm these three fixes land as expected in the real exe, and to report
  any further concrete repro steps for the remaining "giao diện" / "màu sắc" feedback.
- Consider, as a separate future change: raw-event-based modifier click testing (closing the
  shift-click-extend test gap), a full checklist-based filter dropdown, and additional
  shortcuts (Ctrl+1 for Format Cells, etc.) if confirmed wanted.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
