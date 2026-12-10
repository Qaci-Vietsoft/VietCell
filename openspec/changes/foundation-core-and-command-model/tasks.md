# Tasks

## 1. Workspace and enforced constraints

- [x] 1.1 Create the Cargo workspace root (`Cargo.toml`) with `[workspace.lints.rust]
  unsafe_code = "forbid"`, the denied clippy panic lints (`unwrap_used`, `expect_used`,
  `panic`, `indexing_slicing`) in `[workspace.lints.clippy]`, and `panic = "unwind"` on the
  release profile; verify `cargo clippy --workspace --all-targets -- -D warnings` passes on the
  empty workspace and that a scratch `unsafe {}` block fails to compile.
- [x] 1.2 Add `layers.toml` at the repository root assigning every planned crate its layer
  (L0 `vietcell-core`, `vietcell-i18n`, `vietcell-numfmt`, `vietcell-pdf`; L1
  `vietcell-formula`, `vietcell-functions`, `vietcell-spell`, `vietcell-python`; L2
  `vietcell-model`, `vietcell-calc`, `vietcell-io`; L3 `vietcell-chart`; L5 `vietcell-engine`,
  `vietcell-assist`; L6 `vietcell-ui`, `vietcell-agent`; L7 `apps/*`; L8 `xtask`, which is
  tooling and is assigned a layer because every workspace crate must have exactly one) with the
  forbidden-crate list for sub-UI layers; verify the file parses in the check added next.
- [x] 1.3 Implement `xtask layers` in `xtask/src/layers.rs` reading `layers.toml` and the
  workspace manifests, failing on same-layer, upward, unassigned-crate and transitive
  forbidden-dependency edges; verify with fixture manifests that each of those four violations
  fails with the offending edge named, and that the real workspace passes.
- [x] 1.4 Implement `xtask assets` in `xtask/src/assets.rs` checking that every file under
  `assets/` and every dependency licence is recorded in `ATTRIBUTION.md` against a permitted
  licence list in `licences.toml`; verify an unrecorded fixture asset and a
  not-permitted-licence fixture each fail with the file or crate named.
- [x] 1.5 Implement `xtask ci` in `xtask/src/ci.rs` running fmt, clippy, test, `layers`,
  `assets` and `lints`, reporting each as passed, failed or skipped and never
  skipped-as-passed, with `--no-skips` to make a skip a failure so a sign-off can demand that
  nothing was passed over; verify the command fails when a sub-check fails and that its output
  distinguishes a skipped check. `lints` is `xtask/src/lints.rs`, added to this task's scope
  because the `Non-test code does not panic` requirement has a scenario — a change that
  silences a panic lint instead of fixing the code "fails and names the suppression" — that no
  task implemented; it fails on an `allow` or `expect` attribute naming a guarded lint, and on
  an edit that weakens or drops one from the workspace lint table.
- [ ] 1.6 Add `.github/workflows/ci.yml` running `cargo xtask ci` on push and pull request;
  verify the workflow file is valid with `actionlint` and that a deliberately failing branch
  reports red. **Deliberately still open.** The file is written and committed, running
  `cargo xtask ci --no-skips` on ubuntu and windows runners, and its YAML parses. Upstream
  Actions has now run: the observed baseline runs were red because the translation check
  skipped. This revision passes the checks locally but has not run on Actions. `actionlint`
  and a verified deliberate failing-branch run remain outstanding; see `verification.md`.
- [x] 1.7 Write `docs/architecture.md` recording the layer table, the forbidden-dependency
  rule, the no-`unsafe` and no-panic rules, and the clean-room provenance rules; verify every
  crate named in the doc exists in `layers.toml` with a test in `xtask` that compares the two.

## 2. Core vocabulary: addresses

- [x] 2.1 Create `crates/core` (`vietcell-core`) with `addr.rs` defining `CellAddr`,
  `RangeAddr` and `SheetRef` with bounds-checked constructors (1,048,576 × 16,384); verify unit
  tests reject row 0, column `XFE` and row 1,048,577 with an out-of-bounds error naming the
  component.
- [x] 2.2 Implement A1 parsing and printing in `crates/core/src/addr/a1.rs`, normalizing
  lowercase columns and preserving the four anchor combinations; verify round-trip tests for
  `A1`, `Z1`, `AA1`, `AZ1`, `BA1`, `XFD1048576`, `$A1`, `A$1`, `$A$1`, and that `A1` and `$A$1`
  compare unequal while resolving to the same cell.
- [x] 2.3 Implement R1C1 parsing, printing and base-relative resolution in
  `crates/core/src/addr/r1c1.rs`; verify `R[-1]C[2]` from base `C3` resolves to row 2 column 5
  as relative, `R2C5` ignores the base as absolute, A1↔R1C1 conversion preserves anchoring, and
  `R[-5]C1` from base `A2` fails out of bounds.
- [x] 2.4 Implement range normalization and whole-row/whole-column ranges in
  `crates/core/src/addr/range.rs`; verify `C9:A1` equals `A1:C9`, `B:D` covers columns 2–4 over
  every row, and `3:7` covers rows 3–7 over every column.
- [x] 2.5 Implement sheet-qualified reference parsing and printing in
  `crates/core/src/addr/sheet_ref.rs`, quoting names that need it and doubling embedded
  apostrophes, including sheet ranges; verify a Vietnamese sheet name with diacritics
  round-trips byte-identically, a name containing an apostrophe prints doubled and reparses, and
  an unqualified reference resolves against the context's active sheet.
- [x] 2.6 Add the hostile-input sweep for addresses in `crates/core/tests/it/main.rs`
  (empty string, only `$`, 40,000-character column runs, mixed notations, embedded NUL,
  unbalanced quotes); verify every input returns an error and none panics.

## 3. Core vocabulary: values, errors and serials

- [x] 3.1 Implement `Value` and `CellError` in `crates/core/src/value.rs` with the ten error
  members and one interchange-text function; verify text round-trips for every member, that the
  text is identical regardless of locale, and that an unknown error text maps to the
  wrong-value-type error with a warning rather than a new variant.
- [x] 3.2 Implement error propagation helpers in `crates/core/src/value/propagate.rs`; verify a
  broken-reference operand yields that error from arithmetic, that the first error in evaluation
  order wins when two operands are errors, and that an error-inspecting operation does not
  propagate.
- [x] 3.3 Implement coercion to number, text and logical in `crates/core/src/coerce.rs`, taking
  the locale's numeric conventions as input; verify blank coerces to 0, dot-grouped
  comma-decimal Vietnamese text coerces to the right number, non-numeric Vietnamese text yields
  the wrong-value-type error, and a number coerces to its general form rather than any cell
  format.
- [x] 3.4 Implement cross-kind comparison and ordering in `crates/core/src/ord.rs`, with
  case-insensitive equality and pluggable locale collation; verify numbers sort before text,
  Vietnamese names differing only in case compare equal, and vi-VN collation orders `D` before
  `Đ` using the Da Nang / Can Tho / Dak Lak case from the spec.
- [x] 3.5 Implement date and time serials over `chrono` in `crates/core/src/serial.rs` for the
  1900 and 1904 systems, with the serial-60 interchange shim isolated and named as such; verify
  serial 45,000 is 2023-03-15 under 1900 and four years and a day later under 1904, that a 0.5
  fraction is noon, that serial 60 round-trips and serial 61 is 1900-03-01, and that the 1904
  path cannot reach the shim.
- [x] 3.6 Implement typed entry resolution in `crates/core/src/typed_input.rs` taking the data
  locale; verify a vi-VN `31/12/2026` becomes the right serial with a day-month-year format, an
  ambiguous `03/04/2026` reads as 3 April, a leading apostrophe forces text and keeps a leading
  zero, and a leading equals sign is reported as a formula rather than parsed here.
- [x] 3.7 Extend the hostile-input sweep in `crates/core/tests/it/main.rs` with values and
  serials (infinities, NaN, serials beyond the calendar range, 1 MiB text cells, lone surrogates
  in input bytes); verify each returns a value or an error and none panics.
- [x] 3.8 Document the value model, the error set and the serial-60 compatibility rule in
  `docs/value-model.md`; verify every error member named in the doc exists, with a test that
  compares the doc's table to the enum.

## 4. Translation system

- [x] 4.1 Create `crates/i18n` (`vietcell-i18n`) with the `t!` macro and a catalogue loader
  keyed on English source text, falling back to the key on a miss; verify a missing translation
  returns the English text and that lookup never returns an empty string or an identifier.
- [x] 4.2 Implement named placeholder substitution in `crates/i18n/src/format.rs`; verify a
  translation may reorder `{count}` and `{sheet}` relative to English, and that a translation
  naming an undefined placeholder is reported and falls back to English for that string.
- [x] 4.3 Add the Vietnamese catalogue at `crates/i18n/locales/vi-VN.toml` covering every key
  this change introduces; verify the coverage check reports vi-VN at 100% for the keys that
  exist so far. **Landed incrementally during group 6**, once real command labels and session
  messages existed: 52 keys, vi-VN 100%, no empty-scope pass. Declarations use `t!("key")` and
  presentation looks them up in the user's catalogue. Remaining panic diagnostics must land
  with their translations before task 6.6 is complete; task 4.4's gate checks new keys.
- [x] 4.4 Implement `xtask i18n-report` in `xtask/src/i18n.rs` extracting `t!` keys from the
  source, reporting per-language coverage and listing missing keys, plus a check that fails on a
  user-facing literal string presented outside `t!`; verify a fixture with a hard-coded label
  fails and names the string and its location. **Known consequence:** with no `t!` call site, no
  catalogue and no user-facing crate yet, the check honestly reports *skipped*, so
  `cargo xtask ci --no-skips` — which is what `.github/workflows/ci.yml` runs — originally failed
  until task 4.3 supplied real keys and their catalogue. That was the accurate state rather
  than a defect to work around: making the check pass on an empty scope would be the
  "skipped reported as passed" outcome the specification forbids. Task 7.2 requires this check
  to report passed, which is what closes it.
- [x] 4.5 Document the translation workflow, the English-as-key rule and the interchange-text
  exclusions (function names, error text, address notation) in `docs/localization.md`; verify
  the documented `xtask i18n-report` invocation runs as written.

## 5. Command registry

- [x] 5.1 Create `crates/engine` (`vietcell-engine`) with `cmd/spec.rs` defining `CommandSpec`
  (id, label key, menu, shortcut, parameter schema, enabled predicate, undoable, recordable,
  run) and `cmd/registry.rs` holding the enumerable registry; verify a test asserts every
  registered id is unique and that the registry can be listed with labels and parameters.
- [x] 5.2 Implement the `Param` value type and schema validation in `crates/engine/src/cmd/
  params.rs` with infallible typed accessors after validation; verify a missing required
  parameter fails naming it with the document unchanged, an omitted optional parameter applies
  its documented default and reports which default was used, and a wrong-typed parameter fails
  at the boundary before `run`.
- [x] 5.3 Implement `CommandOutcome` in `crates/engine/src/cmd/outcome.rs` with `Done`,
  `DoneWithWarnings`, `Partial`, `Unsupported`, `Failed` and the optional dialog request; verify
  a test asserts `Unsupported` and `Partial` cannot be rendered as success by the shared
  formatter used by the command line and the agent interface.
- [x] 5.4 Implement `Session::execute` in `crates/engine/src/session/execute.rs` doing lookup,
  enablement check, parameter validation then `run`; verify executing a disabled command fails
  with its reason and leaves the document unchanged, and that a programmatic call with full
  parameters never produces a dialog request.
- [x] 5.5 Add the deprecation-alias table in `crates/engine/src/cmd/registry.rs` mapping retired
  ids to current ones; verify an aliased id executes the current command and reports the alias
  in the result.
- [x] 5.6 Add a boundary check to `xtask` that fails when document state is mutated outside the
  command layer; verify a fixture call site outside `cmd/` fails the check and is named.
- [x] 5.7 Document the command contract, the id naming rule and the outcome variants in
  `docs/commands.md`; verify the doc's example invocation runs through `Session::execute` in a
  doc test.

## 6. Session, documents and history

- [x] 6.1 Implement `Session` with multiple documents, an active document and per-document
  selection in `crates/engine/src/session/mod.rs`; verify an edit in one document is unaffected
  by undo in another, that changing the selection leaves a saved document reported as saved, and
  that a two-area selection applies a command to both areas.
- [x] 6.2 Implement copy-on-write document snapshots and the undo/redo stacks in
  `crates/engine/src/history.rs`; verify undo restores content and selection as they were before
  the command, redo reapplies it, a new change clears redo, and undo with empty history is
  disabled rather than failing.
- [x] 6.3 Implement undo groups (`grouped`, `group_begin`, `group_end`, `group_rollback`) in
  `crates/engine/src/history/group.rs`; verify twenty grouped edits undo as one step, that undo
  and redo are disabled while a group is open, and that a failure at the tenth edit reverts all
  ten and leaves no undo step.
- [x] 6.4 Implement `abort_groups` and the `automate.stopAction` command in
  `crates/engine/src/cmd/automate.rs`, marked non-recordable; verify an abandoned open group is
  rolled back so undo works again, the user-facing message is translated, and a recording made
  while stopping does not contain the stop command.
- [x] 6.5 Implement the history retention budget (step limit plus estimated retained content,
  newest step always undoable) in `crates/engine/src/history/budget.rs`; verify the oldest step
  is trimmed at the step limit and that one step larger than the whole budget stays undoable
  while older steps are trimmed.
- [x] 6.6 Implement the never-crash guard with `catch_unwind` around `run` in
  `crates/engine/src/session/execute.rs`, restoring document, selection and history from the
  pre-run snapshot; verify a command that panics mid-edit leaves all three unchanged and returns
  `Failed` naming the command, that the next command still runs, and that a group opened before
  the panic is rolled back and closed completely while its prior history remains usable.
- [x] 6.7 Implement the modified flag and the close decision in
  `crates/engine/src/session/lifecycle.rs`; verify a successful save clears the flag, an
  interface close on a modified document asks in the interface language and discards nothing,
  and an automation close without an explicit discard choice fails saying the choice is
  required.
- [x] 6.8 Document the history model, the group semantics and the stated budget figures in
  `docs/history.md`; verify the figures in the doc match the constants, with a test comparing
  them.

## 7. Integration checks

- [x] 7.1 Add an integration test at `crates/engine/tests/it/main.rs` driving a scripted session
  end to end (open, typed entry in vi-VN, grouped edits, a panicking command, undo back to
  empty) and asserting the document is byte-identical to its initial state; verify it passes
  under both the 1900 and 1904 date systems.
- [x] 7.2 Run `cargo xtask ci` and record in the change what passed, what was skipped and why;
  verify the layer check, the provenance check, the translation check and the boundary check all
  report passed, not skipped.
- [x] 7.3 Confirm no crate below layer 6 resolves a GUI, windowing, graphics-surface or dialog
  dependency by building the engine and everything below it alone; verify `cargo tree` for that
  subset contains no crate on the forbidden list.

Verification for the completed tasks, known limits and the remaining panic/group decision are
recorded in [verification.md](verification.md). The change remains open.
