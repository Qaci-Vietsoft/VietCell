# Tasks

Depends on `foundation-core-and-command-model` complete, for `Session::execute`, the command
registry and the undo history; and on the cell storage of group 1 of `workbook-model-and-editing`
— tasks 1.1–1.4 and 1.6, plus the used-range tracking task 1.5 describes, whose code is in place
and which the grid uses, though its own box stays open because one of its four verification
clauses needs a save path that does not exist yet. The rest of `workbook-model-and-editing` is
not required.

## 1. Licence policy, before any of the tree is added

- [x] 1.1 Teach the licence-expression evaluator in `xtask/src/assets.rs` the pre-SPDX form where
  `/` between licence identifiers means OR, documenting in the module that it is legacy syntax
  accepted deliberately; verify `MIT/Apache-2.0`, `Apache-2.0/MIT`, `Unlicense/MIT` and
  `MIT / Apache-2.0` all satisfy the permitted list, that `GPL-3.0/MIT` still satisfies it
  because the MIT half does, that `MPL-2.0/EPL-2.0` does not, and that a slash inside an
  identifier is not mistaken for the operator.
- [x] 1.2 Split the permitted list in `licences.toml` into one for dependencies that ship and one
  for development-only dependencies, with MPL-2.0 permitted only in the second, and record why
  the distinction exists; verify the file parses and both lists are read.
- [x] 1.3 Compute the shipping and development dependency closures in `xtask/src/assets.rs`,
  resolving each dependency against the list for the closure it is in, and report which closure
  a rejected dependency was found in; verify a fixture graph where one crate is reachable only
  through a dev-dependency is checked against the development list, that the same crate reachable
  normally is checked against the shipping list and fails, and that a crate in both closures is
  held to the shipping list.
- [x] 1.4 Extend the attribution file's dependency table with a column saying whether each entry
  ships or is development-only, and regenerate it; verify `cargo xtask assets` passes and that a
  dependency whose closure changed between runs is reported rather than silently re-filed.
- [x] 1.5 Record in `docs/architecture.md` the licence policy, the two lists, the legacy-syntax
  acceptance, and that the reference project was read for its published-crate choices only, with
  no code, asset or interface wording taken; verify the provenance claim names the project, its
  licence and what was taken.

## 2. The toolkit binding and the fonts

- [x] 2.1 Declare the interface crates in the workspace manifest, pinned and with
  `default-features = false`: the immediate-mode toolkit and its application framework at one
  version, the table extras, and the interface test harness as a development dependency with its
  surface and comparison features; verify `cargo tree` reports exactly one version of the
  toolkit crate and that `cargo xtask assets` passes with the new tree recorded.
      Note: the table extras are not declared yet. Declaring a crate before anything uses it
      makes `cargo clippy -D warnings` fail on an unused dependency, so they are added by the
      task that first draws a table. Both of 2.1's verification clauses are met without them.
- [x] 2.2 Set the development build profile so the interface is usable — dependency crates
  optimised, our own crates lightly optimised, debug information off for dependencies — with a
  comment in `Cargo.toml` saying why; verify a debug build of the application starts and that the
  settings are in the repository rather than in a contributor's environment.
- [x] 2.3 Create `crates/ui` (`vietcell-ui`, layer 6) depending on the toolkit and on
  `vietcell-engine`; verify `cargo xtask layers` passes, and that building the engine and
  everything below it alone resolves no toolkit, windowing or graphics-surface crate.
- [x] 2.4 Turn the framework's bundled-font feature off and install VietCell's own font
  definitions in `crates/ui/src/fonts.rs`, embedding one interface family that covers Vietnamese
  including vowels carrying both a diacritic and a tone mark, with its licence added to the
  permitted list if it is not already there and its conditions recorded in `ATTRIBUTION.md`;
  verify the bundled-font feature is absent from the resolved tree and that `cargo xtask assets`
  passes with the font recorded.
- [x] 2.5 Add a glyph-coverage check to `xtask` reading the embedded interface font and a fixture
  of Vietnamese text covering every vowel-and-tone combination; verify the check fails when a
  combination has no glyph, names the missing character by code point, and passes for the chosen
  font.
- [x] 2.6 Draw the interface's own glyphs — close, expand, resize handles — as shapes in
  `crates/ui/src/glyphs.rs` rather than as emoji characters; verify a test asserts no interface
  glyph is drawn as text, so a host with no emoji font cannot render them as boxes.
- [x] 2.7 Record the toolkit decision in `docs/architecture.md`: which crates, which features and
  why each, that they are confined to layer 6 and above, and the nine internal shared libraries
  of the reference project that are deliberately not reused; verify every crate the document
  names is in the workspace manifest, with a test comparing the two.

## 3. The interface test harness, before there is interface to test

- [x] 3.1 Add the harness wiring in `crates/ui/tests/it/main.rs` so a test can construct the
  interface, send keyboard and pointer input, and read what was drawn with no display present;
  verify a test that types into a cell and reads the result passes with the display unset.
- [x] 3.2 Add accessibility-tree assertions in `crates/ui/tests/it/accessibility.rs` reading each
  control's role, name, state and whether it is editable; verify a control with no accessible
  name fails and is named, and that names come from the translation system by asserting the
  Vietnamese catalogue's string appears when the interface language is Vietnamese.
- [x] 3.3 Add drawn-output comparison for a small number of cases, with the recordings stored
  under `crates/ui/tests/recorded/` and a documented way to re-record; verify an altered drawing
  fails the comparison, names the case, and leaves both the recorded and the produced image
  available.
- [x] 3.4 Record in `docs/interface-testing.md` which behaviours are asserted on the accessibility
  tree, which on drawn output and why the first is preferred, and what a contributor must check by
  hand because no automated test covers it; verify every behaviour the document lists as
  hand-checked has no automated test, with a test comparing the two.

## 4. The minimal interface

Each task below implements a subset of a requirement that already exists; no new requirement is
added. Every action goes through `Session::execute` — a task that writes engine state directly
is not done, however it looks on screen.

- [x] 4.1 Implement the window and frame loop in `crates/ui/src/shell.rs`, holding a session and
  drawing one workbook, satisfying the subset of `ui/application-shell`'s "Every control runs a
  registered command and nothing else"; verify a test asserts the shell holds no path that
  mutates the document other than through `Session::execute`.
- [x] 4.2 Implement the grid in `crates/ui/src/grid.rs` drawing only the visible window over the
  cell store, satisfying the subset of `ui/grid-view`'s "Only the visible window is rendered";
  verify a test on a sheet with a value at the last cell reports the number of cells read for one
  frame as proportional to the viewport, not to the sheet.
- [x] 4.3 Implement single-cell selection and the arrow-key, Home, End and page movements in
  `crates/ui/src/grid/selection.rs`, satisfying the subset of `ui/grid-view`'s "Keyboard
  navigation covers the documented movement set" and its "Scrolling at the grid's bounds stops
  rather than wrapping"; verify movement at each of the four bounds stops rather than wrapping,
  and that every movement is reachable by keyboard alone.
- [x] 4.4 Implement in-place editing and the formula bar in `crates/ui/src/editor.rs`, both
  showing and committing the same text through one command, satisfying the subset of
  `ui/formula-entry`'s "A cell is editable in place and in the formula bar, consistently"; verify
  a value typed in either place appears in the other and in the cell, and that committing goes
  through `Session::execute`.
- [x] 4.5 Implement undo and redo as interface paths to the existing history commands in
  `crates/ui/src/shell/history.rs`; verify typing a value then undoing restores the previous cell
  content and selection, redo reapplies it, and both are reachable by keyboard and by a control.
- [x] 4.6 Implement the colour and metric tokens the shell needs in `crates/ui/src/theme.rs`,
  satisfying the subset of `ui/theming`'s "Every interface colour comes from a named token" and
  its contrast requirement for the pairs used; verify a test asserts no colour literal outside
  the token module and that every foreground-on-background pair the shell draws meets 4.5:1 for
  text and 3:1 for glyphs.
- [x] 4.7 Implement the status area in `crates/ui/src/shell/status.rs` reporting a command's
  outcome, satisfying the subset of `ui/application-shell`'s "The shell reports outcomes,
  including partial and unsupported ones"; verify a command returning `Partial` shows what was
  not done, one returning `Unsupported` says so, and a test asserts neither renders with the
  wording used for success.
- [x] 4.8 Add the Vietnamese catalogue entries for every string this group introduces to
  `crates/i18n/locales/vi-VN.toml`; verify `cargo xtask i18n-report` shows vi-VN at 100% for the
  keys that now exist and that the hard-coded-literal check passes.

## 5. The applications

- [x] 5.1 Create `apps/vietcell` (layer 7) wiring the shell to the framework, with the window
  title, the icon and the platform file access; verify it starts, opens an empty workbook, and
  that `cargo xtask layers` places it at layer 7 with no crate depending on it.
      Platform file access is not wired, and cannot be here: no command opens or saves a file
      until `file-formats-print-and-export`, so there would be nothing for a dialog to call. The
      toolkit's native dialog crate is also on the forbidden list in `layers.toml`, so how the
      platform is asked for a path is a decision that change has to make. Both verification
      clauses are met without it. The icon is drawn in code from the brand colours rather than
      taken from the shared design package, whose redistribution terms are unrecorded.
- [x] 5.2 Create `apps/vietcell-cli` (layer 7) exposing the registry generically, satisfying the
  subset of `automation/command-line`'s "The command line exposes the whole command registry";
  verify every command the registry holds is listable and invocable by identifier, and that an
  unknown identifier fails naming it.
- [x] 5.3 Implement machine-readable and human-readable output in
  `apps/vietcell-cli/src/output.rs`, satisfying the subset of `automation/command-line`'s "Output
  is available in a human and a machine-readable form" and its "Warnings are never silently
  dropped"; verify a command producing a warning shows it in both forms and that the
  machine-readable form parses.
- [x] 5.4 Add an integration test at `apps/vietcell-cli/tests/it/main.rs` performing the same
  operations as the interface — write a value, read it back, undo, redo — entirely headless;
  verify the resulting document is identical to the one the interface produces for the same
  sequence, compared cell by cell.

## 6. Reachability, enforced

- [x] 6.1 Implement the binding table in `crates/ui/src/commands/bindings.rs` mapping each
  command identifier to the control that reaches it and the translation key of its label, and
  build the shell's controls from it rather than alongside it; verify removing an entry removes
  the control, so the table cannot be accurate while the interface is wrong.
- [x] 6.2 Add the recorded-absence file `reachability.toml` at the repository root, each entry
  naming a command, a surface and a reason; verify it parses and that an entry missing its reason
  is rejected.
- [x] 6.3 Implement `xtask reachability` in `xtask/src/reachability.rs` comparing the registry,
  the binding table and the absence records, reporting each command as reachable and
  demonstrated, bound but undemonstrated, or deliberately absent; verify a command with no path
  and no record fails naming the command and the surface, a recorded absence passes and is
  reported as absent rather than reachable, a command both bound and recorded absent fails as
  stale, and a record naming a command no longer in the registry fails as an orphan.
- [x] 6.4 Extend the check to reject a binding whose label is a literal rather than a translation
  key, and to reject a command reachable only by typing its identifier; verify each case fails
  with a message saying why it does not count as a path, and that a command whose only path is a
  documented keyboard shortcut passes with its path kind reported.
- [x] 6.5 Require a demonstration test per binding, discovered by naming convention in
  `crates/ui/tests/it/reachability.rs`, each activating the control and asserting the document
  changed; verify a binding with no such test is reported as undemonstrated, distinctly from
  reachable and from absent, and that renaming a control fails its test rather than silently
  unbinding the command.
- [x] 6.6 Add `reachability` to `cargo xtask ci` so it runs with the other checks and is reported
  as passed, failed or skipped; verify the check command fails when a command is unreachable and
  that `--no-skips` treats a reachability check that could not run as a failure.
- [x] 6.7 Record in `docs/architecture.md` the reachability rule, the three statuses, where the
  binding table and the absence records live, and that the command line and agent surfaces are
  satisfied by construction while the interface needs a binding; verify the documented command
  invocation runs as written.

## 7. Integration checks

- [x] 7.1 Re-check `ROADMAP.md` and `docs/feature-matrix.md` against what was actually built.
  Both were updated when this change was proposed — the roadmap places it after
  `foundation-core-and-command-model` and group 1 of `workbook-model-and-editing` and records
  that changes 9 and 10 now extend these crates rather than create them, and the matrix lists
  the two new capabilities. Verify the dependency table contradicts no task list, checked against
  each change's tasks, and that `python tools/check-feature-matrix.py --check` passes.
- [x] 7.2 Run `cargo xtask ci --no-skips` and record in this change what passed, what was skipped
  and why; verify the layer, provenance, lint, reachability and glyph-coverage checks all report
  passed rather than skipped.
- [x] 7.3 Confirm the engine remains usable without the interface by building `vietcell-engine`
  and everything below it alone; verify `cargo tree` for that subset contains no crate on the
  forbidden list, and that `apps/vietcell-cli` performs every operation the interface offers.
- [x] 7.4 Record in the change the dependency count that ships and the count including the test
  harness, with the audit's findings and what each was decided to be; verify the recorded counts
  match what `cargo xtask assets` reports.

## Verification

Recorded here because tasks 7.2 and 7.4 ask for it in the change rather than in a commit message.

### What the checks report

`cargo xtask ci --no-skips`: **10 passed, 0 failed, 0 skipped** — fmt, clippy, test, layers,
assets, glyphs, lints, boundary, reachability, i18n-report. Nothing is skipped, so the layer,
provenance, lint, reachability and glyph-coverage checks all report passed rather than skipped,
which is what task 7.2 requires. `openspec validate --all --strict` passes 69 items;
`python tools/check-feature-matrix.py --check` cites 71 of 71 capabilities with none uncited and
none non-existent; `python tools/build-spec-book.py --check` reports SPEC.md current.

### The engine without the interface

`cargo build -p vietcell-engine` succeeds on its own. `cargo tree --all-features` for
`vietcell-core`, `vietcell-i18n`, `vietcell-model` and `vietcell-engine` contains no interface
toolkit, windowing, graphics-surface or native-dialog crate: zero matches in all four.

`apps/vietcell-cli` reaches all ten registered commands by identifier, where the interface binds
six and records four as deliberately absent. The parity test runs the same sequence — write
1.234,5 to A1, undo, redo — through the command line and through typed keystrokes and compares
the two documents cell by cell over the used range and then whole.

### Dependencies, against what the audit predicted

| | audit, before the work | measured now |
|---|---|---|
| total | 394 | 375 |
| ships | 378 | 357 |
| development only | 16 | 18 |

Smaller than predicted, for three reasons: the table extras of the toolkit family are not
declared yet, because a crate declared before anything uses it fails clippy as an unused
dependency; the closure is now computed rather than assumed, with normal and build edges from
product crates forming the shipping closure and the repository tool plus dev-dependencies the
development one; and `vietcell-cli` added `serde_json` as a development dependency, to parse its
own machine-readable output in a test with something that did not write it.

The audit's three licence findings and what each became:

1. **The pre-SPDX slash form.** `MIT/Apache-2.0` and `Unlicense/MIT` appear in the tree and the
   expression evaluator did not accept them. Task 1.1 taught it that a slash between recognised
   identifiers means OR, leaving a slash inside a custom identifier alone. Two further defects
   surfaced while using it: the version-conflict check compared licence spellings rather than
   meaning, and a crate resolving at two versions with genuinely different licences had only one
   row to record them in. Both fixed; the four `objc2-*` crates now carry a row per version.
2. **`colored` is MPL-2.0, reached only through a dev-dependency.** The permitted list is split,
   MPL-2.0 permitted for development and not for shipping. `ATTRIBUTION.md` records `colored` in
   the development closure, and the check fails if it ever moves.
3. **The interface font needs its licence permitted.** `OFL-1.1` is on the shipping list, and the
   two Be Vietnam Pro files are recorded with their origin, the pinned upstream commit and the
   redistribution conditions.

