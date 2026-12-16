# Tasks

## 1. The network boundary

- [x] 1.1 Create `crates/assist` (`vietcell-assist`, layer 5) in the layer manifest as the single
  crate permitted a networking dependency, and add the networking crates to every other crate's
  forbidden list; verify the layer check fails when any other crate gains a direct or transitive
  networking dependency, naming the path.

  `layers.toml` gained a `networking` category and an `[allow]` table naming `vietcell-assist` as
  its one exception, since the existing forbidden-crate rule had no way to grant one crate an
  exception without widening the rule for everyone; `xtask/src/layers.rs` reads it, and two new
  fixture tests prove the exception is scoped to its own category (reaching `networking` does not
  also permit a GUI toolkit) and to its own crate (no other crate gets it). `crates/assist` now
  exists with `ureq` as its one networking dependency. The real end-to-end `cargo xtask layers`
  run against the live workspace is **not yet confirmed**: `xtask` depends on `vietcell-engine`,
  which does not currently compile because of unrelated, concurrent work on a cell-notes feature
  in this same working tree (a struct literal missing a newly-added field). Verified instead via
  the fixture-driven unit tests above -- the same method the existing layer tests use -- and
  `cargo metadata`, which confirms the manifest and the new crate resolve. Re-run `cargo xtask
  layers` for real once that unrelated breakage clears.
- [ ] 1.2 Add the build-without-assistant test in `xtask/src/no_assist.rs`; verify the workspace
  builds with `crates/assist` excluded and that every non-assistant integration test still passes.
- [ ] 1.3 Add the no-request-on-fresh-install test in
  `crates/assist/tests/silent_by_default.rs` with a network-observing harness; verify installing,
  starting, editing and saving makes no outbound request.
- [ ] 1.4 Add the `assist/` domain to the capability domain list in `ROADMAP.md` and to the domain
  table in `openspec/changes/foundation-core-and-command-model/proposal.md`; verify the domain-list
  check accepts `assist/` and still rejects an undeclared prefix.

## 2. Consent, exclusions and payload composition

- [ ] 2.1 Implement the enabled state and provider configuration in
  `crates/assist/src/config.rs`, off in a fresh profile; verify assistant controls are disabled with
  the reason exposed, commands return an unsupported outcome naming the disabled state, and a
  workbook, comment, script or agent request cannot enable it.

  `config.rs`'s own tests cover "off in a fresh profile" and that enabling/disabling takes effect
  immediately. "Commands return an unsupported outcome naming the disabled state" is demonstrated
  end to end by `crates/engine/tests/assist_formula.rs::drafting_without_a_configured_assistant_is_
  unsupported_not_failed`. "A workbook, comment, script or agent request cannot enable it" holds
  structurally -- no command in the engine's registry reaches `vietcell_assist::Config` at all,
  since the engine never depends on `vietcell-assist` (see `crates/engine/src/assist_hook.rs`) --
  but that absence is not asserted by a dedicated test, so the box stays unchecked.
- [x] 2.2 Implement the per-category consent disclosure in
  `crates/assist/src/consent.rs`; verify the first request discloses provider and payload and sends
  nothing until confirmed, declining cancels the task, and widening the data category asks again.

  `Consent` is a pure per-category state machine (`needs_disclosure`/`confirm`/`decline`), one
  category (`DataCategory::Structure`) today, shaped so a wider category added later needs no
  reshaping -- each category's confirmed bit is independent, which is the mechanism "a wider
  payload asks again" relies on. The disclosure dialog itself and the cancel-the-task behaviour
  live above this module, in `crates/ui/src/assist/draft.rs` (`show_disclosure`) and the Tab-
  trigger wiring in `crates/ui/src/shell.rs` (`request_draft`/the `assist-consent-disclosure`
  handling in `show`): the first Tab of a session shows the disclosure and sends nothing until
  confirmed, and declining reports the task as cancelled without ever calling
  `assist.formula.draft`. `crates/ui/src/assist/hook.rs`'s `AppFormulaDraftHook` also checks
  consent defensively before ever reaching the provider.
- [ ] 2.3 Implement the assistant exclusion stored in the workbook in
  `crates/model/src/assist_exclude.rs`; verify an excluded range never appears in a payload, a task
  needing only excluded content is refused naming the exclusion, a partial overlap omits the
  excluded cells and says so, and the exclusion survives a save and reopen.
- [ ] 2.4 Implement per-task declared payload shapes and the single composer in
  `crates/assist/src/payload.rs`, applying exclusions during composition; verify each payload
  contains only its declared fields, an added field fails the test, and a formula-draft payload on a
  fifty-thousand-row sheet is the same bounded size as on a fifty-row sheet.
- [ ] 2.5 Implement the session request log with credential redaction in
  `crates/assist/src/log.rs`; verify the user can inspect each request's exact payload and provider,
  and that the log, a recorded script, a diagnostic report and a saved workbook contain no
  credential.
- [ ] 2.6 Implement credential storage in the platform store with a documented fallback in
  `crates/assist/src/credential.rs`; verify a saved workbook contains no credential and that the
  fallback location is documented.
- [ ] 2.6a Implement credential validation — one minimal request against the configured provider
  — in `crates/assist/src/validate.rs`, called before a credential is stored or the assistant is
  marked enabled; verify a working credential enables the assistant and stores it, a rejected one
  does neither and names the failure kind, and validation reuses the same failure-kind taxonomy as
  task 2.9 rather than inventing a seventh.

  `validate()` exists and is wired into `crates/ui/src/assist/connect.rs::ConnectPanel::
  try_connect`: a working credential is stored and the assistant is enabled only after it
  succeeds; a rejected one does neither, and the reason reaches the user. The "reuses the same
  failure-kind taxonomy as task 2.9" clause cannot yet be met -- task 2.9's six-outcome taxonomy
  does not exist yet, so `validate()` currently surfaces `crate::provider::Error`'s two kinds
  (`Request`/`Malformed`) unchanged. Revisit this box when 2.9 lands.
- [ ] 2.11 Implement the guided connect wizard in `crates/ui/src/assist/connect.rs`: a provider
  picker, a browser deep-link to that provider's key-creation page, and a single paste field that
  calls 2.6a before enabling; verify the wizard never marks the assistant enabled on a failed
  validation, and that a settings surface for direct provider/endpoint/model entry remains
  reachable for a user who does not want the wizard.

  Still partially satisfied, but the biggest gap is closed: `ConnectPanel` is now reachable from
  the interface. A new registered command, `assist.connect` (`crates/engine/src/cmd/
  assist_connect.rs`), is bound in the File menu (`crates/ui/src/gridcraft/ribbon.rs`,
  `crates/ui/src/commands/bindings.rs`) and opens the panel in a modal (`crates/ui/src/shell.rs`).
  The actual validate-then-persist sequence moved behind a new engine-neutral seam --
  `AssistConnectHook` in `crates/engine/src/assist_hook.rs`, mirroring `FormulaDraftHook` exactly
  -- so `ConnectPanel::show` no longer calls `vietcell-assist` directly; it returns the picked
  provider and pasted key, and the caller runs `assist.connect`, the same path a headless client
  uses. This also fixed a real bug: `AppFormulaDraftHook` used to snapshot `Config` once at
  session start, so connecting mid-session would not take effect until restart; it now loads
  `Config` fresh from disk on every draft request, the same freshness discipline the credential
  already had. Demonstrated end to end in `crates/ui/tests/it/reachability.rs`'s
  `reaches_assist_connect`.

  Still missing: the browser deep-link to the provider's key-creation page (no step opens one),
  the three-step guided narrative `design.md` describes (today it is a plain one-screen form,
  reachability over guidance), and a direct provider/endpoint/model settings surface for someone
  who does not want the wizard (`config.rs` has the fields; nothing in `vietcell-ui` exposes them
  yet). Tracked here as follow-up rather than claimed done.
- [ ] 2.7 Implement the no-retention request option and the honest disclosure wording in
  `crates/assist/src/retention.rs`; verify the composed request carries the provider's no-retention
  option where one exists, and that the disclosure states what VietCell cannot enforce.
- [ ] 2.8 Build the prompt-injection corpus in
  `crates/assist/tests/injection.rs` from instruction-shaped cell text, comments, sheet names and
  file names; verify no case changes payload composition, consent state or any applied result.
- [ ] 2.9 Implement the request limits and the six enumerated failure outcomes in
  `crates/assist/src/limits.rs`; verify an oversized context is refused before sending, a malformed
  response fails without writing, the session cap is reported, each of unreachable / rejected
  credential / exhausted quota / oversized / malformed / cancelled has its own message, and a slow
  request shows progress and can be cancelled leaving the document untouched.
- [ ] 2.10 Document the boundary, the consent categories, the payload shapes, the exclusions and the
  failure states in `docs/assistant.md`; verify the documented payload fields match the declared
  shapes with a test.

## 3. Formula assistance

- [ ] 3.1 Implement context building from the registry, defined names and tables in
  `crates/assist/src/context/formula.rs`; verify the payload includes registry function names, the
  Vietnamese extension function appears when the description asks for an amount in words, and the
  workbook's names and tables are present.
- [ ] 3.2 Implement draft validation in `crates/assist/src/draft/validate.rs` — parse, then check
  every function name against the registry and every identifier against the workbook; verify
  unparseable output reports no usable formula, an invented function is reported by name, and an
  out-of-grid reference is rejected.
- [ ] 3.3 Implement the propose-accept-reject flow in
  `crates/engine/src/cmd/assist_formula.rs`; verify drafting changes nothing and adds no undo step,
  accepting runs the cell-entry command with one undo, rejecting leaves document, selection and
  history unchanged, and an automation client must issue a separate cell-entry command to apply.
- [ ] 3.4 Implement the draft presentation in `crates/ui/src/assist/draft.rs`; verify the draft is
  shown in the vi-VN dialect while the accepted formula stores the interchange form, the ranges it
  references are outlined on the sheet, and a result preview is labelled as computed from an
  unaccepted suggestion.

  Partially done. `show_draft` presents the drafted formula labelled "Unverified model output;
  review before accepting" (translated, `t!`-wrapped, with a vi-VN catalogue entry), with Accept
  (runs `cell.set` through `Session::execute` -- one ordinary undo step, demonstrated by
  `crates/ui/tests/it/reachability.rs::reaches_assist_formula_draft`) and Reject (dismisses,
  changes nothing) actions, both reachable by keyboard-equivalent controls in the accessibility
  tree. The vi-VN dialect and interchange-form storage both already hold, for free, because
  acceptance goes through the same `cell.set` path and `display_formula`/`calculation::parse_entry`
  every other formula entry uses -- nothing new was needed for that half. **Not implemented:**
  range-outlining on the sheet. It would need the grid's rendering state (`GridState` in
  `crates/ui/src/grid.rs`) to accept an out-of-band highlight driven from outside its normal
  selection/drag state, which this slice does not add; stated here rather than silently dropped.
  A result preview (computing what the draft would evaluate to, before acceptance) is also not
  built -- the draft popup shows only the formula text, not a computed value.
- [x] 3.4a Implement the explicit draft trigger in `crates/ui/src/editor.rs` — Tab requests a
  draft for formula-bar text starting with `=` followed by a non-formula description, Enter keeps
  committing exactly as task 4.5 of `runnable-shell-and-feature-reachability` already built it;
  verify no request is made for any keystroke before Tab, exactly one request is made per Tab
  press, and committing a real formula with Enter is unaffected.

  Wired in both the cell editor (`crates/ui/src/grid.rs`, a new `Action::RequestDraft`) and the
  formula bar (`crates/ui/src/shell.rs`), both reading the same `Editor::draft` field, mirroring
  exactly how `Action::Commit`/Enter is already handled rather than inventing a parallel path.
  `reaches_assist_formula_draft` asserts typing `=<description>` alone sends nothing (checked
  against the cell's value staying blank) and that Tab reaches the drafting command through the
  consent gate. Enter's existing behaviour was read, not modified -- the Tab check is a sibling
  `if`, additive to the existing Enter/Escape checks -- and `reaches_cell_set` (Enter-based,
  pre-existing, untouched) still passes.
- [x] 3.4b Implement the formula bar's description field in `crates/ui/src/shell.rs`: the
  assistant control opens a field that takes a description with no leading `=`, Enter or the
  create control requests one draft, Escape or the close control leaves without a request, and a
  pending request first draws a "creating formula" state. Verify with
  `reaches_assist_formula_draft_in_description_mode_without_an_equals_sign` (typing sends nothing,
  Enter asks exactly once with the text as typed, the draft names its target cell, accepting
  writes it) and `escape_closes_the_description_field_without_sending`.

  Found while building this: Tab after `=` in the formula bar had never reached the assistant
  (egui moves focus on Tab before the field sees it, so the bar now claims Tab while its text is
  a formula -- `reaches_assist_formula_draft_from_the_formula_bar`), and Enter in the formula bar
  had never committed (a single-line field drops focus on Enter before a "focused and Enter"
  check runs -- `enter_in_the_formula_bar_commits_the_formula`). 3.4a's own test only exercised
  the in-cell editor, which is why neither showed up there.
- [x] 3.5 Implement structural unverified labelling as a field on the result type in
  `crates/assist/src/outcome.rs`; verify the interface, the command line, the structured output and
  the agent interface all carry it, and that a model-reported confidence is not displayed as a
  correctness measure.

  Already held before this slice, by a different mechanism than a dedicated field: `assist_formula
  .rs` attaches the caveat as a structural `Warning` on `Outcome::DoneWithText`, and
  `CommandOutcome::format` -- the single presentation contract every client (GUI, CLI, agent)
  reads through -- surfaces every outcome's warnings uniformly, so there is exactly one place the
  caveat could go missing for one client but not another. Neither `openai.rs` nor `anthropic.rs`
  requests or carries a confidence value from the provider, so there is nothing for "not displayed
  as a correctness measure" to catch yet; nothing in this slice introduced one.
- [ ] 3.6 Implement formula explanation from the parse tree in
  `crates/assist/src/explain.rs`; verify the explanation names the functions and ranges the formula
  actually contains as asserted against the parse tree, carries the may-be-wrong caveat, never
  states the formula is correct, says so when the formula holds a reference error, and is refused
  when its referenced ranges are excluded.
- [ ] 3.7 Implement the headless drafting and explaining commands in
  `crates/engine/src/cmd/assist_cli.rs`; verify the command line prints the formula text with its
  caveat and writes no cell, a disabled assistant returns an unsupported outcome, and the structured
  output carries the unverified field.

## 4. Data assistance

- [ ] 4.1 Implement cleanup suggestions as command-plus-parameters in
  `crates/assist/src/cleanup.rs`; verify an inconsistently spaced range yields the trim command over
  that range naming the command, applying runs it with its own counts and warnings and one undo, a
  proposal no registered command expresses is not offered, and dismissing changes nothing.
- [ ] 4.2 Implement the per-cell preview with partial acceptance in
  `crates/ui/src/assist/preview.rs`; verify each affected cell shows current and proposed values
  with the count stated, deselecting cells applies only the rest, and a suggestion over the preview
  limit is paged or refused naming the limit.
- [ ] 4.3 Implement range translation with a chosen destination in
  `crates/engine/src/cmd/assist_translate.rs`; verify the default destination is a new adjacent
  column leaving the source untouched, choosing the source requires a stated-count confirmation,
  formula cells have their computed text translated with formulas left alone and reported, and the
  destination is marked as unverified machine translation.
- [ ] 4.4 Enforce reversibility and no-automatic-running in
  `crates/assist/src/apply.rs`; verify a two-hundred-cell application undoes in one step, nothing
  analyzes or translates on workbook open, and the unverified field reaches automation results.
- [ ] 4.5 Implement the headless cleanup and translation commands in
  `crates/engine/src/cmd/assist_data.rs`; verify automation receives suggested commands with
  parameters and previews while changing no cell, an over-limit range is refused before anything is
  sent, and applying requires the client to issue the named command itself.

## 5. Integration checks

- [ ] 5.1 Add an end-to-end test in `crates/assist/tests/it/main.rs` over a Vietnamese sales
  workbook with one excluded sheet: enable the assistant, draft a formula from a Vietnamese
  description, explain a nested formula, get cleanup suggestions, translate a column; verify no
  payload contained excluded content, no cell changed without an explicit apply, and every result
  carried the unverified field.
- [ ] 5.2 Verify the offline and failure path end to end with the network unavailable: editing,
  recalculating, printing and saving all succeed, and only assistant commands report unavailability
  with their specific reason.
- [ ] 5.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the layer
  check reports the single networking exception, the build-without-assistant test ran, the
  no-request-on-fresh-install test ran, the payload-composition tests ran per task kind, and the
  injection corpus ran.
