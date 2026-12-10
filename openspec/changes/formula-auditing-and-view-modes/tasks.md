# Tasks

## 1. Graph queries and tracing

- [ ] 1.1 Add bounded `precedents` and `dependents` read queries to the dependency graph in
  `crates/calc/src/graph/query.rs`, translating a range-node dependent to the formula that holds it;
  verify a dependent reached through a range node is reported as the formula, not the node.
- [ ] 1.2 Implement the trace result as a list with levels in
  `crates/engine/src/audit/trace.rs`; verify precedents for a three-range formula list exactly those
  ranges as asserted against the graph, cross-sheet dependents are listed with sheet and reference,
  stepping a level adds the next level and states the level reached, and a formula holding a
  reference error reports the broken reference rather than a plausible range.
- [ ] 1.3 Enforce the read-only posture in `crates/engine/src/audit/mod.rs`; verify tracing and
  clearing leave the document unchanged with no undo step, and a saved workbook holds no trace marks.
- [ ] 1.4 Implement trace overlay drawing in `crates/ui/src/audit/marks.rs` in the documented
  overlay order; verify precedent and dependent marks differ by shape or label, each meets glyph
  contrast in both themes, and assistive technology reports the traced references as a list.
- [ ] 1.5 Implement the trace bound in `crates/engine/src/audit/limits.rs`; verify a fan-out beyond
  the documented limit reports the limit and lists the first findings rather than marking the sheet
  exhaustively.
- [ ] 1.6 Implement the headless trace command; verify automation receives the precedent and
  dependent lists with levels and that nothing is changed.

## 2. Show formulas and the watch list

- [ ] 2.1 Implement the show-formulas mode per window in
  `crates/ui/src/audit/show_formulas.rs`; verify turning it on and off restores the previous display
  with no cell or column width changed, formulas display in the vi-VN dialect under that data
  locale, and a second window on the same workbook still shows values.
- [ ] 2.2 Implement the watch list as session state in
  `crates/engine/src/audit/watch.rs`; verify a watched cell updates after an edit on another sheet,
  a saved workbook contains no watch list, and a watched cell whose row was deleted reports the cell
  as gone rather than a stale value.
- [ ] 2.3 Implement the watch list surface in `crates/ui/src/audit/watch_panel.rs`; verify rows are
  keyboard reachable exposing reference, value and formula, and a value change is announced at the
  non-interruptive urgency.
- [ ] 2.4 Implement the headless watch commands; verify automation can add, list and remove watched
  cells and read their current values and formulas.

## 3. The formula check

- [ ] 3.1 Implement the rule framework with a kind and a translated reason per finding in
  `crates/engine/src/audit/check/mod.rs`; verify each finding carries its cell, kind and reason, and
  that the reason is Vietnamese under a Vietnamese interface.
- [ ] 3.2 Implement the inconsistent-with-neighbours rule in
  `crates/engine/src/audit/check/inconsistent.rs`; verify one differing formula in a column of
  identical formulas is reported with the inconsistency as the reason.
- [ ] 3.3 Implement the omitted-adjacent-numbers rule in
  `crates/engine/src/audit/check/omitted.rs`; verify a sum stopping one row short of the numbers
  above it is reported with the omitted cells named.
- [ ] 3.4 Implement the reference-to-empty, number-stored-as-text and result-is-error rules in
  `crates/engine/src/audit/check/rules.rs`; verify each produces a finding with its own reason on a
  fixture exercising all three.
- [ ] 3.5 Enforce the never-edits property; verify running the check over a workbook changes no
  cell, format or setting and adds no undo step.
- [ ] 3.6 Implement per-cell dismissal stored in the workbook in
  `crates/model/src/audit_dismiss.rs`; verify a dismissed finding is not reported again and the
  dismissal survives a save and reopen.
- [ ] 3.7 Implement the check's scope, bound and interruption in
  `crates/engine/src/audit/check/run.rs`; verify a million-formula workbook can be interrupted,
  reports which scope was scanned, leaves no marks, and that exceeding the finding limit is reported.
- [ ] 3.8 Implement the headless check command; verify automation receives each finding with cell,
  kind and reason and that nothing is changed.

## 4. Step evaluation

- [ ] 4.1 Implement the step walker over the parse tree in
  `crates/engine/src/audit/step.rs` evaluating through the ordinary evaluator and discarding
  results; verify each step names the sub-expression and its value, ending at the formula's result.
- [ ] 4.2 Enforce the no-side-effect property; verify abandoning a walk part-way leaves document,
  selection and history unchanged, and that no recalculation of other cells is triggered.
- [ ] 4.3 Implement volatile-function reporting in
  `crates/engine/src/audit/step/volatile.rs`; verify a step over a volatile function states that the
  value may differ from the cell's current value.
- [ ] 4.4 Implement erroring-sub-expression handling and the step cap; verify an erroring step shows
  the error and continues or stops as documented, and exceeding the documented step count reports the
  cap.
- [ ] 4.5 Implement the headless step command; verify automation receives the per-step expression and
  value sequence without the interface.

## 5. View modes

- [ ] 5.1 Implement the three display modes per window per sheet in
  `crates/ui/src/view/modes.rs`; verify the page mode draws margins, headers, footers and page
  boundaries from the sheet's print settings, cycling all three changes nothing and adds no undo
  step, two windows keep their own modes, and returning to a sheet restores its last mode in that
  window.
- [ ] 5.2 Draw page geometry from `paginate` in `crates/ui/src/view/page_geometry.rs`; verify a test
  compares the mode's drawn page rectangles against the pagination report for the same settings.
- [ ] 5.3 Implement break dragging through the page-break command in
  `crates/ui/src/view/break_drag.rs`; verify a drag runs the command with pagination reflecting it
  and one undo reverting it, a drag needing a scale change states the resulting scale and applies
  only on confirmation, and manual and automatic breaks differ by shape or pattern with the
  difference reported to assistive technology.
- [ ] 5.4 Implement named views stored in the workbook in
  `crates/model/src/named_view.rs`; verify restoring changes no cell value or formula and leaves a
  saved document reported as saved, a view created with print settings excluded leaves them alone on
  restore, views survive a save and reopen and are listed, and a view whose sheet was deleted reports
  the missing sheet while restoring what it can.
- [ ] 5.5 Implement the personal filter view in
  `crates/engine/src/prefs/personal_view.rs`; verify the saved workbook holds the sheet's own filter
  state rather than the personal one, the interface indicates when a personal view is active, the
  view does not travel with the file, and a personal sort leaves the stored row order unchanged with
  leaving the view restoring the displayed order.
- [ ] 5.6 Implement the gridlines, headings and formula-bar toggles per window in
  `crates/ui/src/view/toggles.rs`; verify hiding gridlines on screen does not change whether they
  print, toggles are per window, and each is keyboard reachable with its new state announced.
- [ ] 5.7 Implement the headless view commands; verify automation can set and read the mode, list
  named views with the settings they capture, and that pagination queried in all three modes gives
  identical page counts and ranges.

## 6. Workbook inspection

- [ ] 6.1 Implement the content report by model traversal in
  `crates/engine/src/inspect/counts.rs`; verify each count matches an independent traversal, the
  report changes nothing, and automation receives the figures as structured data.
- [ ] 6.2 Implement the hidden-and-missed report in
  `crates/engine/src/inspect/hidden.rs`; verify hidden and very hidden sheets are listed and
  distinguished, a cell whose font colour matches its fill is listed, and an object anchored outside
  the used range is listed with its anchor.
- [ ] 6.3 Implement the identifying-and-external report in
  `crates/engine/src/inspect/identity.rs`; verify comment author names are listed with their
  threads, external hyperlink targets are listed with their cells, and retained unmodelled parts are
  named.
- [ ] 6.4 Implement selective removal in `crates/engine/src/cmd/inspect_remove.rs`; verify closing
  the report removes nothing, removing author names while keeping comments clears the names and
  reports what was removed, removal undoes in one step, and saving or exporting never strips
  anything on its own.
- [ ] 6.5 Implement the report bound and the honest scope statement in
  `crates/engine/src/inspect/bounds.rs`; verify a very large workbook reports what it skipped, the
  report states it covers modelled content and named retained parts and is not a certification, and
  two runs on an unchanged workbook give identical figures.
- [ ] 6.6 Document auditing, the check rules, the view modes and the inspection scope in
  `docs/auditing.md`; verify the documented limits match the constants with a test.

## 7. Integration checks

- [ ] 7.1 Add an integration test in `crates/engine/tests/it/main.rs` over a workbook with a
  deliberately inconsistent formula, an omitted-range sum, a hidden sheet, invisible text, an
  external hyperlink and two comment authors: trace, show formulas, run the check, step a nested
  formula, switch through the view modes, then inspect; verify every finding is reported, nothing
  was modified, and no undo step was added by any of it.
- [ ] 7.2 Verify the trace agrees with the engine: for a corpus of formulas, assert the traced
  precedents and dependents equal the dependency graph's own edges.
- [ ] 7.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  page-geometry comparison test, the trace-equals-graph test and the accessibility checks over the
  new surfaces all ran.
