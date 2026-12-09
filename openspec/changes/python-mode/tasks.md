# Tasks

## 1. The sandbox, before anything can run in it

- [ ] 1.1 Add the Python runtime dependency with its licences on the permitted list and its
  provenance in `ATTRIBUTION.md`; verify the provenance check lists the runtime and its components,
  and that a component with a non-permitted licence fails the check naming it.
- [ ] 1.2 Create `crates/python` (`vietcell-python`, layer 1) with the sandbox host in
  `src/host.rs`; verify the layer check reports no dependency on the model, the engine or the
  interface.
- [ ] 1.3 Implement the unconditional denials — network, filesystem, process and thread creation,
  environment variables, host interfaces — in `crates/python/src/deny.rs`; verify each attempt fails
  inside the sandbox with the cell reporting the error, and that a network-observing test confirms
  nothing left the machine.
- [ ] 1.4 Add the no-relaxation test in `crates/python/tests/no_relaxation.rs` searching the
  documented options and the command registry; verify no option or command grants Python network,
  filesystem or process access.
- [ ] 1.5 Implement and enumerate the exposed name surface in
  `crates/python/src/surface.rs` against a documented list; verify the enumeration matches the list
  and that an added name fails the test.
- [ ] 1.6 Implement per-execution limits — wall-clock time, memory ceiling, output size — in
  `crates/python/src/limits.rs`; verify a non-terminating loop stops at the time limit with the
  interface responsive, allocation beyond the ceiling stops and reports the memory limit, and
  oversized output is refused naming the limit.
- [ ] 1.7 Implement execution isolation in `crates/python/src/isolate.rs`; verify a module-level
  variable set by one execution is invisible to another, a non-volatile re-run with unchanged inputs
  gives an identical result, and the clock and random source are unavailable or fixed for a
  non-volatile execution.
- [ ] 1.8 Build the sandbox escape suite in `crates/python/tests/escape.rs` covering attempts at the
  network, the filesystem, process creation, host memory and another cell's state; verify every case
  is contained, and wire the suite into `cargo xtask ci`.
- [ ] 1.9 Document the boundary, the denials, the limits and the private vulnerability channel in
  `docs/python-mode.md` and `SECURITY.md`; verify the security documentation names sandbox escapes
  alongside filesystem containment defects, and that a fixed escape is required to add a suite case.

## 2. Consent and provenance

- [ ] 2.1 Implement the mode setting, off in a fresh profile, in
  `crates/engine/src/python/mode.rs`; verify opening, recalculating, printing and saving a
  Python-bearing workbook on a fresh installation executes nothing, as an execution-observing test
  asserts.
- [ ] 2.2 Implement the per-workbook decision in
  `crates/engine/src/python/consent.rs`; verify enabling the mode does not run an outside workbook's
  Python, allowing one workbook still asks for the next, and the decision is recorded per workbook
  rather than globally.
- [ ] 2.3 Add the content-cannot-consent test in
  `crates/engine/tests/python_no_self_consent.rs` over cells, comments, sheet names and Python
  source; verify no case enables the mode or grants consent, and each is reported as refused.
- [ ] 2.4 Implement the presence report on open in
  `crates/engine/src/python/presence.rs`; verify a workbook with Python cells reports their count and
  locations with the mode off, automation receives the same report, and the workbook inspection
  report lists them as executable content.

## 3. The Python cell

- [ ] 3.1 Implement Python cell content with declared input ranges in
  `crates/model/src/python_cell.rs`; verify the source text round-trips through a save and reopen and
  that the declared inputs are stored with the cell.
- [ ] 3.2 Implement result conversion to the value model in
  `crates/calc/src/python/convert.rs`; verify a returned number is read by another formula with no
  special handling, an unconvertible object becomes an error stating it could not be converted, and
  the documented behaviour for a rectangular sequence applies.
- [ ] 3.3 Implement input binding and the unreachability of everything else in
  `crates/calc/src/python/inputs.rs`; verify declared ranges arrive in the documented shape, an
  undeclared cell cannot be reached, and a test over the exposed surface confirms no interface exists
  to write a cell or call a command.
- [ ] 3.4 Integrate Python cells as dependency-graph nodes in
  `crates/calc/src/python/graph.rs`, with the declared inputs as the edges; verify a chain of
  formula and Python cells evaluates in dependency order in one pass, a cycle through a Python cell
  is reported naming the cells, unaffected Python cells are not executed as a counter demonstrates,
  and a declared-volatile cell runs every pass with its dependents.
- [ ] 3.5 Implement the per-recalculation total time bound and cooperative interruption in
  `crates/calc/src/python/pass.rs`; verify exceeding the total stops the pass with the remaining
  cells reporting not-run and the user told, and that an interrupted pass leaves the workbook
  consistent.
- [ ] 3.6 Implement the not-run state and its reasons in
  `crates/calc/src/python/not_run.rs`; verify the mode being off shows the not-run state rather than
  a number, a cached value is marked stale or withheld as documented and never shown as current, a
  formula reading an unrun cell reports the dependency, and automation receives the state and reason
  rather than a plain value.
- [ ] 3.7 Implement failure reporting with the source line in
  `crates/calc/src/python/error.rs`; verify a raise on the third line reports the type, message and
  line three, a timeout is distinguishable from a raised error, no partial result is written, and
  VietCell's framing is Vietnamese while the Python message is unchanged.
- [ ] 3.8 Implement the declared module list in `crates/python/src/modules.rs`; verify the permitted
  modules are enumerable, an unlisted import fails naming the module, and a workbook cannot add a
  module or a path.

## 4. Editing, auditing and platform reporting

- [ ] 4.1 Implement the Python cell editor in `crates/ui/src/python/editor.rs` using the code editor
  with Python syntax colouring from theme tokens; verify editing is one undo step, the editor is
  keyboard operable with no focus trap, and Vietnamese text in comments and strings renders with its
  tone marks.
- [ ] 4.2 Make Python source searchable and listable; verify searching formulas for a term in Python
  source finds the cell, and that automation listing reports each Python cell with its declared
  inputs and current state.
- [ ] 4.3 Implement platform availability reporting in
  `crates/engine/src/python/platform.rs`; verify a build where the sandbox cannot be enforced reports
  the mode unavailable with the reason and shows cells as not-run, and that a test compares the
  documented platform support against where the mode reports itself available.
- [ ] 4.4 Add Python cells to the workbook inspection report as executable content; verify the report
  lists them consistently with the open-time presence report.

## 5. Integration checks

- [ ] 5.1 Add an integration test in `crates/engine/tests/it/main.rs` that opens a Python-bearing
  workbook on a fresh profile, asserts nothing ran and the presence was reported, enables the mode,
  asserts it still did not run, grants the workbook decision, then recalculates and asserts the
  values, a cycle report, a timeout and a raised error each behaved as specified.
- [ ] 5.2 Verify the boundary end to end: the escape suite, the no-relaxation test, the
  content-cannot-consent test and the network-observing test all run and pass, and the exposed
  surface matches its documented list.
- [ ] 5.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  provenance check covers the Python runtime, the escape suite ran on this platform, and the layer
  check reports `crates/python` free of model, engine and interface dependencies.
