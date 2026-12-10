# Tasks

## 1. Filesystem sandbox

- [ ] 1.1 Implement the immutable sandbox configuration with separate read and write roots in
  `crates/engine/src/sandbox/config.rs`, parsed before any other start-up work; verify a read-only
  configuration refuses a write naming the missing write root, a save inside a read root but
  outside every write root is refused naming the attempted path and the roots, and the active
  configuration is reportable.
- [ ] 1.2 Implement the single path resolution function handling relative segments, symbolic links,
  platform aliases, long-path forms, unusual encodings and case-insensitive filesystems in
  `crates/engine/src/sandbox/resolve.rs`; verify parent-directory traversal out of a root is
  refused naming the resolved path, a link whose target lies outside is refused naming the target,
  and a case-only evasion attempt is refused on the resolved path.
- [ ] 1.3 Implement containment enforcement at use — opening relative to a directory handle under a
  root where the platform supports it, and re-verifying resolved identity otherwise — in
  `crates/engine/src/sandbox/open.rs`; verify a path replaced by an outward link between validation
  and use fails rather than following the link.
- [ ] 1.4 Implement the containment refusal error distinct from not-found in
  `crates/engine/src/sandbox/error.rs`; verify the refusal names the attempted path, the resolved
  path and the configured roots, reads in the interface language for human output and in the
  documented structured form for machine output, and is reported identically by the command line and
  the agent interface.
- [ ] 1.5 Add the no-widening test in `crates/engine/tests/sandbox_immutable.rs`; verify no
  registered command, parameter, protocol message or run-time environment read changes the roots,
  workbook content instructing a widening changes nothing and is returned as data, and the
  documentation states that a restart is the only way.
- [ ] 1.6 Route every automated temporary, atomic-save intermediate, recovery record and export
  through the write roots in `crates/engine/src/sandbox/paths.rs`; verify an automated save's
  intermediate is created inside the target's write root, no file creation during a full save and
  export lies outside the roots, and an unwritable write root fails before any work naming the root.
- [ ] 1.7 Build the adversarial containment suite in
  `crates/engine/tests/sandbox_adversarial.rs` covering traversal, links, aliases, case
  differences, unusual encodings, very long paths and each platform's own path forms; verify every
  case is refused or resolved to a contained path, and that the suite runs per platform in
  continuous integration.
- [ ] 1.8 Document the sandbox, the resolution rules, the refusal form and the private
  vulnerability-reporting channel in `docs/sandbox.md` and `SECURITY.md`; verify the documented
  channel is named and that a fixed containment defect is required to add a suite case that fails
  without the fix.

## 2. Command line

- [ ] 2.1 Create `apps/vietcell-cli` (layer 7) with the generic command executor driven by the
  registry in `src/exec.rs`; verify any registered command runs by id with parameters against a
  named workbook and reports its outcome, and that listing shows every registered command with its
  parameters.
- [ ] 2.2 Add the headless-completeness check in
  `crates/engine/tests/headless_completeness.rs` comparing the interface's control catalogue
  against what the command line can execute; verify an interface-reachable command missing here
  fails the check naming it.
- [ ] 2.3 Implement the named subcommands — inspect, convert, evaluate, print, run, list commands,
  list functions, export, render — in `apps/vietcell-cli/src/cmd/`; verify a lossy conversion lists
  what was not carried, a self-contained formula evaluates without a workbook, inspecting a file
  with unsupported features reports the open warnings with locations, and rendering writes an image
  reporting its dimensions and warnings.
- [ ] 2.4 Implement the human and structured output renderers over one result type in
  `apps/vietcell-cli/src/out.rs`; verify structured output states the outcome variant and lists
  each warning with its location, the documented schema matches the emitted structure by test, and
  human text is Vietnamese under a Vietnamese interface while structured field names and outcome
  identifiers are unchanged.
- [ ] 2.5 Implement the documented exit codes in `apps/vietcell-cli/src/exit.rs`; verify
  success-with-warnings differs from clean success, a corrupt file, an unsupported format and an
  encrypted file each produce their own code and message, and the documented codes match the
  implemented ones by test.
- [ ] 2.6 Implement warning reporting independent of the quiet flag in
  `apps/vietcell-cli/src/warn.rs`; verify a quiet conversion suppresses progress yet reports its
  warnings, redirected standard output still leaves warnings on standard error, and a partial
  outcome appears in both output forms and in the exit code.
- [ ] 2.7 Implement explicit locale and language options in
  `apps/vietcell-cli/src/locale.rs`; verify printing a range under vi-VN formats by Vietnamese
  conventions and names the locale used, and that the same command with explicit locale and
  language produces identical output on two differently-configured machines.
- [ ] 2.8 Implement terminal progress and cooperative interruption in
  `apps/vietcell-cli/src/progress.rs`; verify an interrupted long conversion stops, reports what
  completed, leaves no partial output file and exits with the documented code, and that piped output
  emits no progress text and is unaffected.
- [ ] 2.9 Add the untrusted-content test in `apps/vietcell-cli/tests/inert_content.rs`; verify
  instruction-phrased cell text causes no action when inspected, converted or printed, and that a
  file named like a command-line option is treated as a path.
- [ ] 2.10 Document the subcommands, the output schema with its version, and the exit codes in
  `docs/cli.md`; verify the documented schema and codes match the implementation by test.

## 3. Agent interface

- [ ] 3.1 Create `crates/agent` (`vietcell-agent`, layer 6) serving the documented tool protocol
  over standard input and output in `src/server.rs`; verify it responds to a request written to its
  input, has no listening socket while running, and exits cleanly on input close without leaving a
  partially written file.
- [ ] 3.2 Implement tool derivation from the registry and its parameter declarations in
  `crates/agent/src/tools.rs`; verify a newly registered command is offered without separate
  registration, discovery returns commands with parameters, types, required state and enablement,
  and a test asserts the offered surface equals the registry plus the documented protocol-level
  tools.
- [ ] 3.3 Implement outcome reporting with structurally distinct variants in
  `crates/agent/src/outcome.rs`; verify an unsupported outcome carries no success payload, a partial
  outcome lists what was not done with locations, and warnings travel with a successful result.
- [ ] 3.4 Implement bounded, located reading tools in `crates/agent/src/read.rs`; verify an
  oversized range request returns the first portion stating truncation and how to request the rest,
  a formula range returns formulas, computed values and display text, and returned content sits in
  fields documented as untrusted data.
- [ ] 3.5 Add the untrusted-content tests in `crates/agent/tests/inert_content.rs`; verify a cell
  instructing a read outside the sandbox returns text with nothing read, a comment instructing the
  sandbox be disabled changes no setting, and the documentation tells client authors that returned
  content is untrusted.
- [ ] 3.6 Route every write through the same command path as the interface in
  `crates/agent/src/write.rs`; verify a validation-violating write fails naming rule and cell, a
  locked cell on a protected sheet is refused with the protection reason, and an agent write is
  reverted by an undo in the graphical interface on the same session.
- [ ] 3.7 Expose undo grouping and the stop action in `crates/agent/src/group.rs`; verify ten
  grouped commands undo as one, a client disconnecting with a group open has it rolled back so undo
  works again, and a failing command inside a group reverts the group and reports the failure.
- [ ] 3.8 Implement the mandatory sandbox roots at start-up in
  `crates/agent/src/main_args.rs`; verify starting without a read root or without a write root exits
  with the documented error naming the missing option and serves no request, and that a test asserts
  no documented option disables the sandbox.
- [ ] 3.9 Implement the protocol limits and hostile-input handling in
  `crates/agent/src/limits.rs`; verify the hostile protocol corpus is each rejected with the server
  staying responsive and nothing panicking, an oversized response is truncated with a statement or
  refused naming the limit, and a panicking command is restored by the engine guard with the server
  continuing.
- [ ] 3.10 Document the agent interface, its tool derivation, its outcome shapes and the untrusted
  -content obligation in `docs/agent-interface.md`; verify the documented protocol-level tool list
  matches the implementation by test.

## 4. Scripts and recording

- [ ] 4.1 Implement the script data format with command id, parameters and an optional repeat count
  in `crates/engine/src/script/format.rs`; verify a script reads as a list of command ids with
  parameters, an unregistered id fails loading naming the entry before anything executes, and a test
  asserts the format offers no way to execute code or a process.
- [ ] 4.2 Implement recording in `crates/engine/src/script/record.rs`; verify a formatting and
  editing session records those commands with parameters in order, the stop command is absent from a
  recording made while stopping a run, and a failed command is omitted or marked as failed rather
  than recorded as a plain success.
- [ ] 4.3 Implement replay inside one undo group with rollback in
  `crates/engine/src/script/replay.rs`; verify a thirty-entry script undoes in one step, a failure
  at the twelfth entry reverts the first eleven naming entry twelve, and continue-on-failure
  proceeds listing every failure with a partial outcome rather than a success.
- [ ] 4.4 Implement stepping with per-entry reporting in
  `crates/engine/src/script/step.rs`; verify each step reports the entry, its outcome and the
  resulting selection, an abandoned stepped run rolls back its open group restoring undo, and
  stepping is available to an automation client with the same reports.
- [ ] 4.5 Implement the stop command's exclusion from scripts in
  `crates/engine/src/script/guard.rs`; verify stopping a long replay rolls back its changes
  restoring undo, and that a script naming the stop command fails to load naming that entry.
- [ ] 4.6 Implement script storage in the documented readable text format with sandboxed path
  resolution in `crates/engine/src/script/store.rs`; verify a changed script shows its entry
  changes in a diff, an entry naming a file outside the roots is refused with the containment error
  and reported by the replay, and Vietnamese text parameters round-trip with diacritics intact.
- [ ] 4.7 Implement recorded-locale handling in
  `crates/engine/src/script/locale.rs`; verify a vi-VN recording replays to matching results on a
  differently-configured machine reporting the locale used, and that an override states which locale
  was used.
- [ ] 4.8 Implement the script limits and hostile-file handling in
  `crates/engine/src/script/limits.rs`; verify an over-count script fails loading naming the limit
  before any entry runs, the hostile script corpus is each rejected without panicking, and exceeding
  the run time limit stops and names the limit with the documented rollback or partial outcome.
- [ ] 4.9 Document the script format, recording, replay, stepping and the limits in
  `docs/scripts.md`; verify the documented limits match the constants by test.

## 5. Control channel

This group writes into `apps/vietcell`, the desktop application created by
`ui-shell-and-accessibility` task 7.1, and so lands after that change. Groups 1 to 4 do not
depend on it.

- [ ] 5.1 Implement the default-off, per-run enabling option in
  `apps/vietcell/src/control/enable.rs`; verify a normal start has no listening channel, the
  enabling option activates it for that run only, and the application indicates while it is active.
- [ ] 5.2 Implement local-only binding with remote refusal in
  `apps/vietcell/src/control/bind.rs`; verify the process binds only to a local address and that a
  connection attempt from another machine is refused and logged.
- [ ] 5.3 Implement per-run token authorization in
  `apps/vietcell/src/control/auth.rs`; verify an unauthorized connection's method is refused
  disclosing nothing about the session, and that a previous run's token is not accepted after a
  restart.
- [ ] 5.4 Implement the channel's registry-driven methods plus the documented state and capture
  methods in `apps/vietcell/src/control/methods.rs`; verify any registered command executes in the
  live application returning its outcome, a test asserts the method list equals the registry plus
  the documented extras, and a screenshot request makes the same frame's accessibility tree
  available.
- [ ] 5.5 Apply the sandbox to channel-driven file operations in
  `apps/vietcell/src/control/files.rs`; verify a channel-driven save outside the write roots is
  refused with the containment error, and that the active configuration is reportable to a channel
  client.
- [ ] 5.6 Implement faithful outcome and warning return in
  `apps/vietcell/src/control/result.rs`; verify a partial outcome states what was not done and an
  unsupported outcome is distinguishable from both failure and success.
- [ ] 5.7 Implement between-frame request servicing with a documented budget and the channel limits
  in `apps/vietcell/src/control/pump.rs`; verify the hostile channel corpus is each rejected with
  the application staying interactive and nothing panicking, frame time stays within the documented
  budget while a request is processed, and an oversized message or excess connection count is
  refused naming the limit.
- [ ] 5.8 Implement protocol versioning in `apps/vietcell/src/control/version.rs`; verify an
  incompatible client is refused with a message naming both versions, and that the documented method
  list matches the implemented one by test.
- [ ] 5.9 Document the control channel, its four controls, its methods and its protocol version in
  `docs/control-channel.md`; verify the documented methods match the implementation by test.

## 6. Integration checks

- [ ] 6.1 Add an end-to-end automation test in `crates/agent/tests/it/main.rs` driving a full
  Vietnamese workflow through the agent interface — open a legacy-encoded file, build a table and a
  pivot table, enter formulas, chart, export to PDF, save — inside a sandbox; verify every outcome
  variant encountered is reported faithfully and no file is written outside the write roots.
- [ ] 6.2 Add a command-line batch test converting a directory of workbooks; verify each file's
  warnings are reported, the exit code reflects the worst outcome, an interrupted run leaves no
  partial output, and the structured output parses against the documented schema.
- [ ] 6.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  adversarial containment suite ran on this platform, the headless-completeness check passed, the
  surface-equals-registry tests for both interfaces ran, and the hostile protocol, script and
  channel corpora all ran.
