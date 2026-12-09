# Tasks

## 1. Theming and the drawing baseline

- [ ] 1.1 Create `crates/ui` (`vietcell-ui`, layer 6) with the colour token set, each carrying a
  light and a dark value, in `src/theme/tokens.rs`; verify the token completeness test fails when a
  token lacks either value, and that tokens are enumerable with both values.
- [ ] 1.2 Add the literal check to `xtask` forbidding colour, text-size and control-size literals
  outside the token definitions; verify a fixture literal fails the check naming the file and the
  value.
- [ ] 1.3 Implement light, dark and follow-the-system theme selection in
  `crates/ui/src/theme/mode.rs`; verify switching redraws without a restart, following the system
  tracks its preference, and the interface theme adds no undo step and leaves a saved workbook
  reported as saved.
- [ ] 1.4 Implement the enumerated drawn-pair contrast test in
  `crates/ui/tests/contrast.rs` asserting 4.5:1 for text pairs and 3:1 for glyph and boundary
  pairs in both themes; verify a lowered token value fails naming the pair, ratio and theme, and
  that a drawn combination missing from the enumeration fails a separate check.
- [ ] 1.5 Implement the separate sheet-drawn token group checked against the workbook's sheet
  background in `crates/ui/src/theme/sheet.rs`; verify sheet-drawn colours remain readable with a
  light sheet under the dark interface theme, and that their contrast is asserted against the sheet
  background.
- [ ] 1.6 Implement size and spacing tokens with system text-scale support in
  `crates/ui/src/theme/metrics.rs`; verify increased system text scale scales interface text with
  layout adapting, and that the interface at the largest supported scale with Vietnamese labels has
  no overlap and every control reachable.
- [ ] 1.7 Implement the colour-only audit in `crates/ui/tests/colour_only.rs` over state
  indicators; verify error state, staleness and validation state each carry a second channel and
  the audit's report is empty.
- [ ] 1.8 Document the token set, the contrast obligation and the sheet-token distinction in
  `docs/theming.md`; verify the documented token names match the enumerated set with a test.

## 2. Application shell

- [ ] 2.1 Implement the control-to-command catalogue as data in
  `crates/ui/src/catalogue.rs`; verify every control maps to a registered command id, a control
  without one fails the test, and commands with no placement are listed by the comparison against
  the registry.
- [ ] 2.2 Implement the ribbon from the catalogue with translated tab and group names in
  `crates/ui/src/ribbon.rs`; verify each command appears in its assigned tab and group, Vietnamese
  names do not overlap, and the per-tab fit test passes at the minimum supported width with the
  Vietnamese catalogue.
- [ ] 2.3 Implement ribbon overflow with visible, keyboard-reachable affordances in
  `crates/ui/src/ribbon/overflow.rs`; verify narrowing keeps hidden groups reachable, keyboard
  navigation reaches every group, and no command becomes unreachable.
- [ ] 2.4 Implement control enablement from the command predicates in
  `crates/ui/src/control.rs`; verify a disabled command's control is disabled with its reason
  exposed to assistive technology.
- [ ] 2.5 Implement the quick-access area with user configuration in
  `crates/ui/src/quick_access.rs` persisted to preferences; verify an added command survives a
  restart, a saved workbook contains no quick-access configuration, and reset restores exactly the
  documented defaults.
- [ ] 2.6 Implement the status bar with configurable selection aggregates, calculation mode,
  progress and zoom in `crates/ui/src/status_bar.rs`; verify aggregates over a numeric selection
  format through the active locale, manual-mode staleness is surfaced, and a long operation's
  progress and keyboard-reachable interruption appear past the documented threshold.
- [ ] 2.7 Implement sheet tabs with scrolling and a navigation list in
  `crates/ui/src/sheet_tabs.rs`; verify long Vietnamese names are shown or elided with the full
  name available on hover and to assistive technology, dragging runs the undoable sheet-move
  command, and a many-sheet workbook is navigable by keyboard.
- [ ] 2.8 Implement multiple windows over one workbook in
  `crates/ui/src/window.rs` and the arrangement command; verify an edit in one window appears in
  the other, each keeps its own selection, scroll, active sheet and zoom, and undo from either
  window reverts the shared edit.
- [ ] 2.9 Implement the settings surface with translated per-setting descriptions in
  `crates/ui/src/settings.rs`; verify a language change applies immediately and survives a
  restart, every setting states its effect, and none is stored in the workbook.
- [ ] 2.10 Implement outcome rendering for every variant in
  `crates/ui/src/outcome.rs`; verify warnings appear in a reviewable, dismissible and re-openable
  surface with locations, an unsupported outcome reads as a refusal in the interface language, and
  the rendering test asserts a distinct presentation per variant.

## 3. Grid view

- [ ] 3.1 Implement the viewport query and virtualized rendering in
  `crates/ui/src/grid/render.rs`, drawing only visible rows and columns plus the documented
  overscan; verify measured per-frame cell work is comparable between a hundred-cell and a
  million-cell sheet, scrolling to the last grid cell renders within budget, and display text comes
  from the formatting path for the visible window only.
- [ ] 3.2 Implement area-based selection in `crates/ui/src/grid/selection.rs`; verify the active
  cell cycles within a selection without changing it, an additive second range yields two areas that
  commands affect together, and a whole-column selection is stored as one area with aggregates
  computed over the used range.
- [ ] 3.3 Implement the documented keyboard movement set in
  `crates/ui/src/grid/keys.rs`; verify jump-to-edge lands on the last contiguous non-empty cell,
  every movement extends with the modifier, and the keyboard reference matches the implemented
  bindings by test.
- [ ] 3.4 Implement bound-stopping scroll and navigation in
  `crates/ui/src/grid/bounds.rs`; verify moving up from the first row changes nothing and announces
  the limit, and a large scroll gesture at the last row keeps the view there.
- [ ] 3.5 Implement row and column resizing, autofit and hiding by pointer and keyboard in
  `crates/ui/src/grid/resize.rs`; verify a multi-column drag resizes all selected in one undo step,
  autofit accommodates Vietnamese tone-mark height with no clipping, and the exact-size command is
  completable from the keyboard.
- [ ] 3.6 Implement frozen panes and splits rendering and navigation in
  `crates/ui/src/grid/panes.rs`; verify a frozen header stays visible and column-aligned,
  navigation scrolls the active cell into view accounting for frozen panes, and split panes scroll
  independently.
- [ ] 3.7 Implement zoom per window in `crates/ui/src/grid/zoom.rs`; verify stored row heights and
  column widths are unchanged after a zoom and save, fit-to-selection clamps to the documented
  limits, and text at minimum zoom meets contrast and the documented minimum size.
- [ ] 3.8 Implement the documented overlay draw order in
  `crates/ui/src/grid/overlay.rs`; verify a selected cell's outline stays visible beneath a
  floating object, and that the overlay-order test on a cell carrying every overlay kind matches the
  documented order.
- [ ] 3.9 Add the grid benchmark in `crates/ui/benches/grid.rs` on the documented workbook and
  reference machine; verify it records frame time, fails past the documented budget, the hostile
  sheet corpus renders without panicking, and a megabyte-text cell elides within budget.
- [ ] 3.10 Document the virtualization model, the keyboard bindings, the overlay order and the frame
  budget in `docs/grid.md`; verify the documented budget matches the benchmark's threshold with a
  test.

## 4. Formula entry

- [ ] 4.1 Implement the in-cell editor and the formula bar over shared state in
  `crates/ui/src/entry/mod.rs`; verify the two show the same in-progress text with the caret
  preserved across a focus move, cancelling restores the previous content with no undo step, and
  committing runs the cell-entry command and reports its outcome including a parse failure.
- [ ] 4.2 Implement formula-bar growth and scrolling in
  `crates/ui/src/entry/bar.rs`; verify a multi-line formula grows the bar to the documented maximum
  then scrolls with the caret in view, line height increases for a taller interface font, and
  Vietnamese stacked tone marks are fully visible.
- [ ] 4.3 Implement reference colouring and on-sheet outlining in
  `crates/ui/src/entry/refs.rs` using theme tokens; verify each reference shares a colour with its
  outlined range, outlines carry a second distinguishing channel, and colours follow the theme while
  meeting contrast on the sheet.
- [ ] 4.4 Implement point-and-click and keyboard reference insertion with anchor cycling in
  `crates/ui/src/entry/point.rs`; verify clicking after an operator inserts the reference, keyboard
  pointing updates it live and commits, pointing inside a text literal inserts nothing, and the
  anchor-cycling binding cycles the four combinations.
- [ ] 4.5 Implement function autocomplete and the argument hint in
  `crates/ui/src/entry/complete.rs`; verify a two-letter prefix offers matching functions with
  Vietnamese descriptions, the hint tracks the caret's argument, the hint shows the vi-VN semicolon
  separator, and continuing to type or dismissing leaves the text unchanged.
- [ ] 4.6 Implement name and structured-column completion with automatic bracketing in
  `crates/ui/src/entry/complete_names.rs`; verify a Vietnamese column label completes with the
  required bracketing, and defined names are offered with their scope indicated.
- [ ] 4.7 Implement error marking at the reported position in
  `crates/ui/src/entry/error.rs`; verify a missing parenthesis is marked at the reported position
  with a translated explanation and the text retained, the ambiguous vi-VN comma names the expected
  separator, and the cell's content and history are untouched.
- [ ] 4.8 Implement entry accessibility in `crates/ui/src/entry/a11y.rs`; verify the suggestion
  list is announced with navigable items exposing name and description, a parse error is announced
  through a live region, and successive cancel presses close the list, cancel editing and return
  focus to the grid.

## 5. Dialogs and panes

- [ ] 5.1 Implement the dialog request-render-re-execute loop in
  `crates/ui/src/dialog/mod.rs`; verify a parameterless menu invocation returns a request changing
  nothing, confirming re-executes with the collected parameters, cancelling changes nothing, and a
  fully-parameterized automation call returns no request.
- [ ] 5.2 Implement field derivation from command parameter declarations in
  `crates/ui/src/dialog/derive.rs`; verify a newly added parameter appears with its translated
  label and default, a type-violating value is reported with the engine's own message before
  execution, and optional parameters show their documented defaults.
- [ ] 5.3 Implement document-scoped modality in `crates/ui/src/dialog/modality.rs`; verify another
  window on a different document stays interactive, a range field accepts an on-sheet selection
  while open, and a close request proceeds through the normal unsaved-changes decision.
- [ ] 5.4 Implement dialog keyboard operability in
  `crates/ui/src/dialog/keys.rs`; verify a dialog is completable with the keyboard alone, focus
  returns to the originating control on cancel, and traversal cycles within the dialog rather than
  escaping to the sheet.
- [ ] 5.5 Implement dialog accessibility exposure in
  `crates/ui/src/dialog/a11y.rs`; verify the dialog's role and translated title and each field's
  role, name, value and state are exposed, field errors are associated and announced, and every
  field's accessible name begins with its visible label.
- [ ] 5.6 Implement task panes with docking, resizing and persisted state in
  `crates/ui/src/pane.rs`; verify a pane stays open across edits and reflects new state, its side
  and size survive a restart, and its controls appear in the control-to-command test.
- [ ] 5.7 Implement progress reporting and interruption for long operations in
  `crates/ui/src/progress.rs`; verify progress appears past the documented threshold with the
  interface responsive, interruption states what completed and what did not with the document in the
  engine's consistent state, and the affordance is keyboard-activatable.

## 6. Accessibility verification

- [ ] 6.1 Implement the keyboard-coverage check in `crates/ui/tests/a11y_keyboard.rs` walking the
  control catalogue; verify every registered control has an activation path and a control added
  without one fails the check.
- [ ] 6.2 Implement the focus-consistency check in `crates/ui/tests/a11y_focus.rs`; verify the
  accessibility tree's focused element changes with navigation, and that a surface indicating its
  current item by drawing only fails the check naming the surface.
- [ ] 6.3 Implement the no-focus-trap check in `crates/ui/tests/a11y_trap.rs` entering every
  focusable surface and applying its documented escape binding; verify focus returns to the
  containing surface in every case, including an editor with a suggestion list and an open dialog.
- [ ] 6.4 Implement the name-begins-with-label check in `crates/ui/tests/a11y_names.rs`; verify
  every control's accessible name begins with its visible label, icon-only buttons take their
  translated tooltip, and names are Vietnamese under a Vietnamese interface.
- [ ] 6.5 Implement state exposure in `crates/ui/src/a11y/state.rs`; verify a toggle button, a
  selected slicer item and a locked cell each report their state and editability.
- [ ] 6.6 Implement grid table semantics and announcement coalescing in
  `crates/ui/src/grid/a11y.rs`; verify the active cell's reference, value and header text are
  announced on move, a formula cell exposes both result and formula, selection extent is announced
  with its row and column counts, and rapid navigation coalesces by the documented rule.
- [ ] 6.7 Implement live-region announcements with urgency levels in
  `crates/ui/src/a11y/live.rs`; verify warnings announce their presence and count, a validation
  refusal is announced as well as shown, and routine progress uses the documented non-interruptive
  urgency.
- [ ] 6.8 Implement generated descriptions for drawn content from primitive text runs in
  `crates/ui/src/a11y/describe.rs`; verify a chart without alternative text exposes a description
  including type, title, axis labels and series names, an author's Vietnamese alternative text is
  used unchanged, and a data-bar cell exposes its value and position within the rule's range.
- [ ] 6.9 Wire every accessibility check into `cargo xtask ci` and capture the accessibility tree
  alongside every screenshot in `crates/ui/src/capture.rs`; verify the repository check reports each
  accessibility check as passed, failed or skipped, a removed accessible name fails the naming
  check, and a capture produces both artefacts.
- [ ] 6.10 Document the accessibility obligations, the checks, the coalescing rule and the known
  platform gaps in `docs/accessibility.md`; verify the documented gap list matches the reported
  limitations with a test, and that an affected surface states its limitation rather than silently
  doing nothing.

## 7. Desktop and browser applications

- [ ] 7.1 Create `apps/vietcell` (layer 7) with the platform trait implementation for file access,
  printing, the native menu bar where the platform expects one, and font loading; verify the
  application launches, opens a workbook and saves it.
- [ ] 7.2 Add the no-behavioural-fork check to `xtask` failing on target-conditional behaviour in
  `crates/ui` or below; verify a fixture conditional branch that changes engine behaviour by target
  fails the check.
- [ ] 7.3 Create `apps/vietcell-web` (layer 7) with the browser platform implementation; verify the
  browser and desktop builds share the engine, model, calculation and interface crates, and that the
  same workbook recalculates to identical values in both.
- [ ] 7.4 Implement browser file opening and saving in
  `apps/vietcell-web/src/files.rs`; verify a dropped workbook opens with the desktop build's
  warnings, saving produces bytes from the same writer, and a Vietnamese filename round-trips.
- [ ] 7.5 Implement browser font provision in `apps/vietcell-web/src/fonts.rs`; verify Vietnamese
  renders correctly on a system with no Vietnamese-capable font, and that a failed font load is
  reported rather than rendering missing-glyph boxes.
- [ ] 7.6 Implement unsupported-capability reporting through the platform trait in
  `crates/ui/src/platform.rs`; verify an unavailable command returns an unsupported outcome naming
  the limitation, its control is disabled with the reason exposed, and the documented browser
  limitation list matches the commands reporting unsupported there by test.
- [ ] 7.7 Implement browser printing and PDF export in
  `apps/vietcell-web/src/print.rs`; verify PDF output is byte-identical to the desktop build's for
  the same settings, and that the printing path states VietCell applies page setup while the browser
  chooses the printer.
- [ ] 7.8 Implement unload warning and browser-local recovery in
  `apps/vietcell-web/src/recover.rs`; verify closing with unsaved changes triggers the browser
  confirmation, reopening lists recoverable work with its last-record time, and a workbook too large
  for local storage is reported as unrecoverable rather than silently skipped.
- [ ] 7.9 Add cross-build performance benchmarks in `apps/vietcell-web/benches/` and
  `apps/vietcell/benches/`; verify figures are recorded for both builds on the documented workbook,
  the documentation states the measured differences, and exceeding the browser budget fails the
  benchmark.
- [ ] 7.10 Run the accessibility checks against the browser build; verify each is reported as
  passed, failed or skipped, and that any platform-caused gap is listed in the accessibility
  documentation with the platform it affects.

## 8. Integration checks

- [ ] 8.1 Add an end-to-end interface test in `crates/ui/tests/it/main.rs` driving the application
  by keyboard only through a realistic Vietnamese session — open, navigate, enter formulas with
  semicolon separators, format, chart, filter, print-preview and save; verify every step succeeds
  without the pointer and no focus trap is encountered.
- [ ] 8.2 Verify the headless-completeness guarantee: the control-to-command test passes, the
  registry comparison lists no control without a command, and every command the ribbon exposes is
  also executable from the command line, asserted in
  `crates/engine/tests/headless_completeness.rs` (created by
  `automation-cli-mcp-and-sandbox` task 2.2, which supplies the command line this check compares
  against; the control catalogue half of it is this change's).
- [ ] 8.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  contrast test, the colour-only audit, every accessibility check, the literal checks, the grid
  benchmark and the no-fork check all ran, and that the layer check still reports no crate below
  layer 6 carrying a toolkit dependency.
