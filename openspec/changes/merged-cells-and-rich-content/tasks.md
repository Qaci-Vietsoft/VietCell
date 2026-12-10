# Tasks

## 1. Merge model and its invariants

- [x] 1.1 Implement the merged-area set with the non-overlap invariant and a containing-area index in
  `crates/model/src/merge.rs`; verify one record is stored with no per-cell flag, an overlapping
  merge applies the documented rule reporting which, and a one-cell merge is refused.
The overlap rule the spec requires to be documented, and is: a merge that fully contains an
existing area absorbs it, and a partial overlap is refused naming the area in the way. Full
containment takes nothing apart -- every cell that was merged stays merged and the area simply
grows. A partial overlap would leave part of somebody else's area unmerged as a side effect of
a request about other cells, which is a change nobody asked for. Either outcome is reported,
because "merged" and "merged, and I took over something you made" are different answers.

A file may hold what a request would be refused, so the reader has its own door
(`insert_from_file`): there is no user to ask and no request to refuse, and dropping one
overlapping area beats failing the whole open. It reports what it dropped so the caller can
warn.

- [ ] 1.2 Implement merge and unmerge with the content-loss warning in
  `crates/engine/src/cmd/merge.rs`; verify a merge discarding two values warns naming those cells
  and discards nothing until confirmed, an automation call without an explicit discard flag fails
  naming the cells, undo restores every discarded value, and unmerge leaves the value in the former
  top-left cell with one undo restoring the merge.
- [ ] 1.3 Implement the documented per-sheet merge limit in `crates/model/src/merge/limits.rs`;
  verify exceeding it fails naming the limit.
- [ ] 1.4 Implement the headless merge, unmerge and list commands; verify automation listing reports
  each rectangle with its top-left value.

## 2. Merge behaviour across existing operations

- [ ] 2.1 Implement top-left resolution for references into a covered cell in
  `crates/calc/src/eval/merge.rs`; verify a formula referencing a non-top-left cell reads the value,
  and that the reference is not rewritten.
- [ ] 2.2 Implement count-once aggregation over merged areas in
  `crates/calc/src/call/merge_range.rs` consulting the merge index in one place; verify a sum over a
  range spanning a four-cell merge holding 10 includes 10 once, and that the documented blank-count
  rule is asserted.
- [ ] 2.3 Implement selection and navigation over merged areas in
  `crates/ui/src/grid/merge_nav.rs`; verify a move into a four-column area makes the whole area
  active and the next move lands beyond it, extending a selection grows to the whole area with the
  adjustment reported, and assistive technology announces the reference, value and span.
- [ ] 2.4 Implement the sort rule in `crates/engine/src/cmd/sort_merge.rs`; verify a non-uniform
  merged range is refused explaining that merges prevent a row-wise sort, and that a range whose
  rows have identical merge shapes sorts with each row's areas moving with it.
- [ ] 2.5 Implement the filter rule in `crates/engine/src/cmd/filter_merge.rs`; verify hiding a row
  covered by a multi-row merge follows the documented behaviour and reports it, with no half-hidden
  merge drawn.
- [ ] 2.6 Add merged areas to the structural rewrite pass and its coverage test; verify an insert
  inside an area grows it, deleting one row shrinks it, deleting every row removes it with the
  operation's summary reporting it, and that the coverage test lists merges among the visited
  subsystems.
- [ ] 2.7 Implement merged-area rendering in `crates/ui/src/grid/merge_draw.rs`; verify border and
  fill follow the outer edge with no interior grid lines, using the top-left cell's format and
  alignment across the area.
- [ ] 2.8 Implement merge-aware pagination in `crates/engine/src/print/merge.rs`; verify a break
  moves before an area that would straddle it, and that an area exceeding a page applies the
  documented split rule and reports it.
- [ ] 2.9 Implement merge round-trip in the package reader and writer; verify a workbook with merged
  areas saves and reopens with identical rectangles and values and no structural difference, and
  that a file using the formatting-only centre alternative is reported as an unsupported alignment
  rather than converted to a merge.
- [ ] 2.10 Document the merge model, every per-operation behaviour, the blank-count rule and the
  split rule in `docs/merged-cells.md`; verify the documented limits match the constants with a
  test.

## 3. Hyperlinks

- [ ] 3.1 Implement the hyperlink side table keyed by cell and object in
  `crates/model/src/hyperlink.rs`; verify editing a linked cell's text leaves the link, removing the
  link leaves the text, and both survive a save and reopen.
- [ ] 3.2 Implement the closed permitted-scheme set in
  `crates/model/src/hyperlink/target.rs`; verify an unsupported scheme is refused on entry naming
  it with the cell unchanged, a file's unsupported target is reported with its cell and marked
  unsupported rather than openable, and an internal target resolves to a sheet-and-cell or defined
  name without leaving the application.
- [ ] 3.3 Implement the activation confirmation in
  `crates/engine/src/cmd/hyperlink_open.rs` showing the resolved target; verify nothing reaches the
  operating system until confirmed, a display text that mimics a different address still shows the
  real resolved target, opening and recalculating a workbook contacts nothing, and an automation read
  returns the target as data without opening it.
- [ ] 3.4 Implement the per-session host trust in
  `crates/engine/src/hyperlink/trust.rs`; verify a trusted host skips the confirmation for that
  session only and that trust does not persist across a restart.
- [ ] 3.5 Implement hyperlink presentation and accessibility in
  `crates/ui/src/hyperlink.rs`; verify keyboard activation reaches a keyboard-completable
  confirmation, the link carries a non-colour signal meeting text contrast, and assistive technology
  reports the link role and target.
- [ ] 3.6 Implement the headless hyperlink commands and the documented count and length limits;
  verify automation listing reports cell or object, target and display text, and that exceeding a
  limit fails naming it.

## 4. Character insertion and decorative text

- [ ] 4.1 Implement character insertion at the caret in
  `crates/engine/src/cmd/insert_character.rs` with a browsable, name-searchable set; verify the
  character lands at the caret leaving the rest of the text unchanged, search by name works in
  Vietnamese with translated names, the cell's format is unchanged, and it undoes with the edit it
  is part of.
- [ ] 4.2 Report a missing glyph for an inserted character through the existing font-substitution
  path; verify an inserted character with no glyph in the cell's font is reported rather than drawn
  as a missing-glyph box.
- [ ] 4.3 Implement the decorative text object in
  `crates/model/src/object/display_text.rs` as a visual object; verify it moves by its anchoring
  rule on insertion, a formula over the cells beneath it reads those cells unaffected, the
  accessibility check lists it when it lacks alternative text, and over-long Vietnamese text wraps
  with tone marks intact or reports overflow.

## 5. Cell controls

- [ ] 5.1 Implement the control as a cell property with the declared set in
  `crates/model/src/cell_control.rs`; verify the catalogue lists supported controls with translated
  names, an unsupported control from a file is reported per cell with its value preserved, and a
  save does not write it as a checkbox, stating what was not carried.
- [ ] 5.2 Implement toggling through `write_cells` in
  `crates/engine/src/cmd/control_toggle.rs`; verify toggling sets the logical value visible to
  formulas, writing the value updates the control, toggling undoes in one step, and the saved
  workbook stores the value once with the control as a cell property.
- [ ] 5.3 Enforce validation, protection and the value-kind mismatch rule in
  `crates/model/src/cell_control/rules.rs`; verify a locked cell on a protected sheet refuses the
  toggle with the protection reason, a forbidding validation rule refuses naming the rule, and a
  text value renders as text with the mismatch reported and the control returning when the value
  becomes logical.
- [ ] 5.4 Implement control keyboard operation and accessibility in
  `crates/ui/src/cell_control.rs`; verify the activation binding toggles without the pointer,
  assistive technology reports role, translated name, checked state and editability, the change is
  announced, and checked and unchecked differ in shape meeting glyph contrast in both themes.
- [ ] 5.5 Add cell controls to the structural rewrite pass and its coverage test; verify a sort
  carries each control with its row, clear-all removes it undoably, clear-contents keeps it
  rendering the blank value by the documented rule, and the coverage test lists controls among the
  visited subsystems.
- [ ] 5.6 Implement the headless control commands and the per-sheet count limit; verify automation
  toggling goes through the ordinary write path with its rules applied, listing reports cell, kind
  and value, and exceeding the count fails naming the limit.

## 6. Equation layout

- [ ] 6.1 Implement the equation object storing source text and size in
  `crates/model/src/object/equation.rs`; verify source and size survive a round trip, editing the
  source changes the drawn result, and the saved file holds text rather than a rasterized picture.
- [ ] 6.2 Implement the source parser with positioned errors in
  `crates/chart/src/equation/parse.rs`; verify unbalanced or truncated source reports the position
  and marks the object as not rendered.
- [ ] 6.3 Implement layout into drawing primitives with injected text measurement in
  `crates/chart/src/equation/layout.rs`; verify layout succeeds in a display-less process, identical
  inputs give identical primitive lists, the layer check reports no toolkit dependency, and an
  equation containing Vietnamese operator text reserves its measured extent including tone marks.
- [ ] 6.4 Implement the declared construct set — fractions, radicals, scripts, large operators with
  limits, growing delimiters, matrices, accents, symbols — in
  `crates/chart/src/equation/constructs.rs`; verify the catalogue enumerates them with translated
  names, an out-of-set construct is reported with its source position and the equation marked not
  fully rendered, and the unsupported part draws an explicit marker rather than a similar construct.
- [ ] 6.5 Verify vector output and consumer agreement; confirm a magnified PDF equation stays sharp,
  the rasterizer and the PDF writer agree within the documented tolerance on a shared equation
  corpus, and colours come from resolved tokens meeting glyph contrast against the sheet background
  in both themes.
- [ ] 6.6 Implement the accessible reading in
  `crates/chart/src/equation/describe.rs`; verify author alternative text is announced unchanged, a
  generated reading names the fraction, radical or operator the equation contains, and the
  accessibility check lists an equation with neither.
- [ ] 6.7 Implement the documented limits and the hostile corpus in
  `crates/chart/src/equation/limits.rs` and `crates/chart/tests/hostile_equation.rs`; verify deep
  nesting fails naming the depth limit, and that unbalanced delimiters, a million operators,
  embedded NUL, very deep nesting and enormous matrices each error or lay out without panicking or
  overflowing the stack.
- [ ] 6.8 Implement the headless equation commands; verify creating from source text at an anchor
  reports any unsupported construct, and that two renders at the same size with the same fonts are
  identical.
- [ ] 6.9 Document the source language, the supported constructs, the accessible reading and the
  limits in `docs/equations.md`; verify every construct the doc lists is accepted by the parser with
  a test driving the doc's table.

## 7. Integration checks

- [ ] 7.1 Add an integration test in `crates/engine/tests/it/main.rs` building a Vietnamese report
  form — a merged title row, merged section headers, a hyperlink to another sheet, a checklist
  column of checkboxes, an equation — then sorting a uniform merged range, inserting rows, printing
  and exporting to PDF; verify every per-operation merge behaviour holds and nothing was silently
  dropped.
- [ ] 7.2 Verify the refusal paths end to end: a non-uniform merged sort, an unsupported hyperlink
  scheme, an unsupported cell control from a file, and an out-of-set equation construct each report
  their reason in the interface, the command line and the agent interface alike.
- [ ] 7.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  structural coverage test includes merges and controls, the consumer-agreement corpus includes
  equations, and the hostile equation corpus ran.
