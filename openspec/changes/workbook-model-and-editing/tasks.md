# Tasks

## 1. Cell storage

- [x] 1.1 Create `crates/model` (`vietcell-model`, layer 2) with `cells/band.rs` holding a
  64-row band as a sparse map and `cells/sheet_cells.rs` mapping band index to a shared band;
  verify writing one value at the last grid cell leaves memory proportional to one cell and every
  other cell reading blank.
- [x] 1.2 Implement snapshot and copy-on-write in `crates/model/src/cells/snapshot.rs`; verify a
  snapshot of a million-cell sheet copies no cell data, a later edit to a covered cell leaves the
  snapshot's value intact, and only the touched band is copied.
- [x] 1.3 Add benchmarks in `crates/model/benches/cells.rs` for snapshot, one-cell edit after
  snapshot, bulk write to one band, and a visible-window scan; verify the benchmark records
  baselines and that the one-cell-edit case copies one band.
- [x] 1.4 Implement the `Cell` record (content, style id, optional attributes) and the clear
  variants in `crates/model/src/cells/cell.rs`; verify a styled empty cell reads blank yet keeps
  its fill, clear-contents keeps the style, and clear-all reclaims storage.
- [x] 1.5 Implement used-range tracking and deterministic row-major iteration in
  `crates/model/src/cells/used_range.rs`; verify the used range shrinks after clearing the
  bottom rows, extends to a far styled cell, iteration skips blanks, and two saves of an
  unchanged workbook are byte-identical.
      Used-range and iteration clauses are covered by `crates/model/tests/cell_storage.rs`;
      byte-identical saves are now covered by `crates/io/tests/exchange.rs` and
      `crates/engine/tests/files.rs` through the real XLSX save path.
- [x] 1.6 Implement the out-of-memory failure path in `crates/model/src/cells/alloc.rs`
  returning an error rather than aborting; verify a constrained-memory test reports a named
  out-of-memory failure with the document unchanged and the session usable.
- [x] 1.7 Document the band granularity, the snapshot cost model and the measured supported
  workbook size in `docs/cell-storage.md`; verify the documented granularity matches the
  constant, with a test comparing them.

## 2. Workbook structure

- [x] 2.1 Implement the workbook and sheet collection with ordering in
  `crates/model/src/workbook.rs` and sheet-name validation in
  `crates/model/src/sheet/name.rs`; verify a Vietnamese 31-character name whose UTF-8 exceeds 31
  bytes is accepted, a case-differing duplicate is rejected naming the conflict, and a reserved
  character is rejected naming the character.
- [ ] 2.2 Implement the sheet commands (add, rename, move, copy, delete, hide, tab colour) in
  `crates/engine/src/cmd/sheet.rs`; verify deleting the only visible sheet is refused, a copy
  duplicates sheet-scoped names and column widths independently, and an undone delete restores
  content, position, styles and attributes.
      The commands are implemented and registered, and three of this task's clauses are covered
      by `crates/engine/tests/sheet_commands.rs`: deleting or hiding the only visible sheet is
      refused and changes nothing; a copy carries the original's content and editing one sheet
      does not move the other; an undone delete restores the sheet at its old position with the
      whole workbook equal to what it was.
      Left open for what cannot be checked yet. A copy's independence is asserted for cells, but
      not for sheet-scoped names or column widths, because neither exists: column widths arrive
      with task 2.4 and defined names with a later change. Undo is asserted to restore content
      and position, but "styles and attributes" have nothing to assert against until 2.4 and
      group 3. Ticking now would report two clauses nobody checked as checked.
      The seven sheet operations and the new sheet.activate command now have interface paths
      in the sheet menu and tab bar, with headless control demonstrations in
      crates/ui/tests/it/reachability.rs. Their pending-absence records were removed.
      Structural commands update the active selection within the same undo step; renaming,
      hiding or deleting the selected sheet leaves a usable sheet selected. Name errors are
      translated with the conflicting name or reserved character retained as user data.
- [ ] 2.3 Implement the three visibility states in `crates/model/src/sheet/visibility.rs`;
  verify the unhide list shows only hidden sheets, a very hidden sheet becomes visible by command,
  and a formula referencing a hidden sheet evaluates normally.
      The three states exist and two of the clauses are covered by
      `crates/engine/tests/sheet_commands.rs`: the unhide list offers hidden sheets and neither
      visible nor very hidden ones, and a very hidden sheet becomes visible by command, which is
      the only way back for it.
      Left open for the third clause: there is no formula engine, so "a formula referencing a
      hidden sheet evaluates normally" has nothing to evaluate. It is checkable once
      `formula-engine` lands, and the roadmap already records that this group's formula arm
      depends on it.
- [ ] 2.4 Implement run-length row and column attributes in
  `crates/model/src/sheet/dimensions.rs`; verify an untouched sheet stores no per-row or
  per-column record, hiding is distinct from the smallest height, and autofit over Vietnamese
  text with tone marks accommodates the full rendered extent.
- [ ] 2.5 Implement outline groups with collapse state in
  `crates/model/src/sheet/outline.rs`; verify collapsing and expanding a group containing an
  already-hidden row leaves that row hidden, and that exceeding the nesting depth fails naming
  the limit.
- [ ] 2.6 Implement frozen panes and splits per sheet in `crates/model/src/sheet/panes.rs`;
  verify the freeze position is retained across a sheet switch and is independent of the
  selection.
- [ ] 2.7 Implement sheet and workbook protection enforcement, with its honest wording in the
  translation catalogue, in `crates/engine/src/cmd/protect.rs`; verify an edit to a locked cell on
  a protected sheet fails with a translated reason, an unlocked cell is editable, automation is
  refused the same way, and the enabling message states it prevents accidental changes rather
  than protecting the file.

## 3. Styles and formatting

- [ ] 3.1 Implement the complete `CellFormat` record and hash-based interning in
  `crates/model/src/style/intern.rs`; verify a million cells given bold share one record, a
  second fill creates exactly one more, and the same format built by two command sequences
  resolves to one record.
- [ ] 3.2 Implement five-level format resolution returning per-attribute provenance in
  `crates/model/src/style/resolve.rs`; verify a cell format beats a column default, and that an
  automation query reports which level supplied each attribute.
- [ ] 3.3 Implement named cell styles with built-ins in `crates/model/src/style/named.rs`;
  verify editing a named style updates all fifty users, applying a fill-only style keeps a custom
  font, and the gallery lists Vietnamese names with unchanged stored identities.
- [ ] 3.4 Route whole-row and whole-column formatting to the run-length defaults in
  `crates/engine/src/cmd/format.rs`; verify a whole-column format stores one record, creates no
  per-cell records, does not expand the used range, and that a later typed value inherits it.
- [ ] 3.5 Implement font request with reported substitution in
  `crates/model/src/style/font.rs`; verify a missing family renders in a covering substitute with
  the stored name unchanged and the substitution reported, and that a Vietnamese-covering family
  is chosen so no character renders as a missing-glyph box.
- [ ] 3.6 Implement theme slots with tint in `crates/model/src/style/theme.rs`; verify a theme
  change recolours slot-based cells only, and that a tint adjusts the themed colour as specified.
- [ ] 3.7 Implement style-table compaction on save and on request in
  `crates/model/src/style/compact.rs`; verify a workbook saved after heavy formatting churn has a
  style table proportional to its distinct appearances.
- [ ] 3.8 Document the format model, the precedence order and the interning behaviour in
  `docs/styles.md`; verify the precedence order in the doc matches the resolver, with a test
  driving the doc's table.

## 4. Names and tables

- [ ] 4.1 Implement defined names with scope and validity in
  `crates/model/src/names.rs`; verify a Vietnamese name without spaces is accepted, a
  reference-shaped name is rejected with a translated explanation, and a sheet-scoped name
  shadows a workbook-scoped one on its own sheet only.
- [ ] 4.2 Implement name definitions as reference, constant or formula, with broken names kept
  in `crates/model/src/names/define.rs`; verify a constant name evaluates in a formula, deleting
  a referenced sheet leaves the name present and broken with formulas reporting the unknown-name
  error, and renaming a name in use rewrites every formula in one undo step.
- [ ] 4.3 Implement the table record with header and totals rows in
  `crates/model/src/table.rs`; verify duplicate header labels are disambiguated with the changes
  reported, Vietnamese labels with spaces are stored as typed, and a totals column aggregates and
  updates as rows are added.
- [ ] 4.4 Implement table auto-expansion in `crates/engine/src/cmd/table_grow.rs`, grouped with
  the triggering edit and declinable; verify typing below a table grows it with banding and column
  formulas, one undo reverts both, and declining through the offered control leaves the range
  unchanged.
- [ ] 4.5 Implement table-local insert and delete in `crates/engine/src/cmd/table_rows.rs`;
  verify inserting a table row does not shift data to the right of the table, and that deleting
  the last data row keeps the table with an empty data area.
- [ ] 4.6 Implement table styles with banding and emphasis toggles in
  `crates/model/src/table/style.rs`; verify banding re-flows after a mid-table insertion, an
  explicit cell fill overrides banding without disturbing it, and the gallery lists Vietnamese
  names.
- [ ] 4.7 Implement the name and table management commands with headless listing in
  `crates/engine/src/cmd/names.rs`; verify automation listing reports scope, definition and
  broken state, and that creating a table over a range with headers takes those labels as column
  names.

## 5. Conditional formatting and validation

- [x] 5.1 Implement the conditional rule record, priority and stop-if-true in
  `crates/model/src/cf.rs`; verify two rules setting different attributes combine, two setting the
  same attribute resolve by priority, and a stop-if-true match prevents lower-priority rules.
- [ ] 5.2 Implement the comparison, text, blank, error, date-period, rank, average, duplicate and
  formula rule kinds in `crates/model/src/cf/kinds.rs`; verify a formula rule's relative
  reference is adjusted per cell, text containment is case-insensitive and diacritic-sensitive by
  default, and a current-month rule's matches change when the system date moves.
- [ ] 5.3 Implement data bars, colour scales and icon sets as overlay-only effects in
  `crates/model/src/cf/visual.rs`; verify bar length is proportional across the range, negatives
  draw from a visible axis, and that the value stays readable unless bar-only was chosen
  explicitly.
- [ ] 5.4 Implement the conditional rule commands with headless listing and reordering in
  `crates/engine/src/cmd/cf.rs`; verify listing reports kind, ranges, priority and effects, and
  that reordering changes the displayed result on overlapping cells.
- [ ] 5.5 Implement validation rules and the single write choke point `write_cells` in
  `crates/model/src/validation.rs` and `crates/engine/src/write.rs`; verify a blocking rule
  refuses typed entry keeping the previous value, a warning rule allows a confirmed override, and
  a list rule sourced from Vietnamese labels offers and accepts only those.
- [ ] 5.6 Implement authored versus generated validation messages in
  `crates/model/src/validation/message.rs`; verify an authored Vietnamese message shows unchanged
  under an English interface, and a generated message follows the interface language and names
  the constraint.
- [ ] 5.7 Route paste, fill and automation writes through `write_cells` and implement the explicit
  reported bypass; verify a paste over validated cells reports the rejected cells without storing
  them, an automation write is refused naming the rule and cell, and a bypassing command reports
  that validation was bypassed.
- [ ] 5.8 Implement the invalid-data report command in
  `crates/engine/src/cmd/validation_report.rs`; verify pre-existing violations are all reported
  without changing values, and that conforming data reports no violations distinctly from failing.

## 6. Annotations

- [ ] 6.1 Implement notes with independent position and size in
  `crates/model/src/annotation/note.rs`; verify a note leaves value, format and formula results
  unchanged, its indicator is a corner shape announced to assistive technology rather than colour
  alone, and Vietnamese text round-trips.
- [ ] 6.2 Implement comment threads with ordered entries, authors and timestamps in
  `crates/model/src/annotation/thread.rs`; verify two replies yield three ordered entries,
  resolving retains and allows reopening, and timestamps format through locale conventions using
  calendar arithmetic.
- [ ] 6.3 Implement the user-controlled author name in `crates/engine/src/settings/author.rs`;
  verify the configured name is recorded with no other identifying detail, and that clearing it
  produces an anonymous entry.
- [ ] 6.4 Include annotation anchors in the structural rewrite pass; verify an inserted row moves
  a note to the cell's new position, a sort carries comments with their rows, and an undone row
  deletion restores a comment's entries, authors and timestamps.
- [ ] 6.5 Implement the annotation commands with headless listing and replying in
  `crates/engine/src/cmd/annotation.rs`; verify automation listing reports cell, kind, entries,
  authors, timestamps and resolved state, and that an automation reply appends with the
  configured name.
- [ ] 6.6 Add a test asserting annotation text is inert in
  `crates/engine/tests/annotation_inert.rs`; verify instruction-phrased comment text causes no
  action when displayed or read by the agent interface, and that a web address in a note is not
  fetched until explicitly opened.

## 7. Editing operations

- [ ] 7.1 Implement the clipboard payload and the cut marker in
  `crates/engine/src/clipboard.rs`; verify a cut then escape leaves the source unchanged, a cut
  and paste moves referring formulas to the new location, and a copied comment thread arrives with
  the paste.
- [ ] 7.2 Implement reference adjustment on paste in `crates/engine/src/cmd/paste.rs` using the
  transform from `crates/formula` (created by `formula-engine`, so this task lands with that
  change; paste of values and formats lands here independently); verify a relative reference keeps its offset, an absolute one does
  not move, and an off-grid reference becomes a reference error with the paste warning about it.
- [ ] 7.3 Implement the paste-special variants, transpose, arithmetic operations and skip-blanks
  in `crates/engine/src/cmd/paste_special.rs`; verify values-only drops formulas, transpose turns
  a row into a column, add combines with destination values, and skip-blanks leaves destinations
  under blanks unchanged.
- [ ] 7.4 Implement paste outcome reporting in `crates/engine/src/cmd/paste/outcome.rs`; verify a
  shape mismatch fails writing nothing and explaining the mismatch, and a paste spanning locked
  cells reports a partial outcome naming them.
- [ ] 7.5 Implement fill with series detection and custom lists in
  `crates/engine/src/cmd/fill.rs`; verify two seeds of 2 and 4 continue 6, 8, 10, consecutive
  month-start dates continue by month under locale calendar arithmetic, a Vietnamese custom list
  extends and wraps, and fill-without-formatting keeps destination formats.
- [ ] 7.6 Implement the single workbook-wide rewrite pass in `crates/engine/src/structural.rs`,
  visiting formulas, conditional ranges, validation ranges, tables, name definitions and annotation
  anchors — this change owns which subsystems are visited, while the per-formula transform comes
  from `formula-engine`, so the formula-visiting arm lands with that change; verify deleting a referenced row errors only
  that formula while others stay correct, an insert grows a covering conditional range, and a
  column insert undoes in one step.
- [ ] 7.7 Add a test in `crates/engine/tests/structural_coverage.rs` asserting every
  range-holding subsystem is visited by the rewrite pass; verify adding a new range-holding
  subsystem without registering it fails the test.
- [x] 7.8 Implement multi-key sort with locale collation and sort-by options in
  `crates/engine/src/cmd/sort.rs`; verify keys apply in order with ties broken by the next,
  Vietnamese names order by vi-VN collation with the locale reported, and a single-column
  selection inside a wider block prompts to expand and reports the narrower effect when declined.

  `data.sort` takes keys as `B:asc,C:desc` -- column letters, because that is what the person
  reading the sheet sees -- and `expand` as `ask` / `yes` / `no`, three states rather than a
  flag: a one-column selection inside a wider block has no safe default, so `ask` refuses and
  says how to answer, `yes` widens to the block, and `no` sorts the column alone *and warns
  that its cells no longer line up with their rows*. The collation used is reported with every
  result, and text the Vietnamese table does not cover is reported separately, because the two
  orders differ in ways nobody can check by eye.

  The first collation test written here was **vacuous and was replaced**: it asserted `Đinh`
  sorts after `Dương`, which is true under code-point order too (U+0110 is far above ASCII D),
  so swapping the Vietnamese collation for the code-point one left it passing. The test now
  uses `Ánh` and `Ước`, which Vietnamese order places among the a's and u's while code-point
  order puts them last; planting the wrong collation now fails it. Interface binding is
  recorded as owed by `ui-shell-and-accessibility` in `reachability.toml` -- the key list and
  the expand prompt are that change's surface to build, and a button with no dialog would have
  to guess both answers.

  Sort-by-colour and custom lists are *not* here: they need the conditional-format and
  validation state that `model/conditional-formatting-and-validation` has yet to build, and
  guessing their shape now would be building against a type that does not exist.
- [ ] 7.9 Implement autofilter with the criteria kinds in
  `crates/engine/src/cmd/filter.rs`; verify clearing a filter restores every row with data
  unchanged, a value list is offered in locale collation order, and automation can read the active
  criteria and the hidden-row count.
- [x] 7.10 Implement find and replace with scope and option handling in
  `crates/engine/src/cmd/find.rs`; verify ignore-diacritics changes which Vietnamese spellings
  match, replace-all of two hundred cells undoes in one step, and searching formulas finds a
  function name in cells whose displayed value lacks it.

  Two commands: `edit.findAll` reports every matching address (and can search what cells
  *store* rather than what they show, which is how `SUM` is found in a cell displaying
  `1.234.567`), and `edit.replace` rewrites in one batch, so two hundred cells are one undo
  step. `edit.find` is left alone: moving the selection to the next match is a different
  question from listing them all, and it already has its binding.

  **Replace rewrites text cells only.** A formula whose *displayed* value matches is counted
  and reported, never edited: substituting inside `=SUM(A1:A2)` would change what the cell
  computes rather than how it reads. Same for numbers and dates. When everything that matched
  was of that kind the outcome is `Partial`, not a success with nothing done.
  
  The accent-insensitive substitution walks the original string while building its search key
  character by character, rather than cutting at positions measured in the key. Both the
  need for that and the test for it were found by planting: a cut measured in key characters
  passes on `Hà Nội` (key and text are the same length) and fails on the decomposed spelling
  `Ha\u{0300} No\u{0302}\u{0323}i`, where two characters contribute one key character and the
  short cut leaves a combining mark attached to the replacement. The first version of the test
  used only the precomposed form and did not catch the planted bug; the decomposed case does.

  This task also surfaced a defect in `Session::execute`, fixed here: the recalculation pass
  rebuilt every complete outcome as `Outcome::done_with(warnings)`, which discarded the text of
  a `DoneWithText`. Any undoable command whose answer is text -- a replace count, here -- was
  reporting "done" with nothing to show. `ViewOnly` commands skipped that path, which is why
  `assist.formula.draft` never exposed it.

  Scope is a range parameter; `edit.findAll` also takes `searchFormulas`. **Not** here:
  find/replace across all sheets, and replacing within formula source. Both want a surface
  that can show which sheet a hit is on before anything is rewritten.
- [ ] 7.11 Document the editing commands, the paste-special matrix and the clipboard payload in
  `docs/editing.md`; verify every variant the doc lists exists in the registry, with a test
  comparing the doc's table to the command parameters.

## 8. Integration checks

- [ ] 8.1 Add an integration test in `crates/engine/tests/it/main.rs` building a workbook from
  commands only — sheets with Vietnamese names, a styled table with Vietnamese headers that
  auto-expands, conditional rules, validation, comments — then sorting, filtering, inserting rows
  and undoing every step; verify the workbook returns byte-identical to empty.
- [ ] 8.2 Verify the history promise end to end: a long edit session stays within the documented
  retention budget while the newest step remains undoable, measured in
  `crates/engine/tests/history_budget.rs`.
- [ ] 8.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the layer
  check still reports `crates/model` free of interface dependencies.
