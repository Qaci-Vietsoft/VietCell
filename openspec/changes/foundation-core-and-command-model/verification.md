# Foundation verification — 10 December 2026

Local branch: `feat/command-registry-and-session`, based on merged upstream `2bd6222`.
Progress at this verification: **41/44 tasks**. This is not foundation sign-off or a release.

## Results

| Check | Observed result |
|---|---|
| `cargo xtask ci --no-skips` | Exit 0; 8 passed, 0 failed, 0 skipped: fmt, clippy, test, layers, assets, lints, boundary, i18n-report |
| Workspace tests | 424 unit/integration cases plus 2 doctests passed; 426 total |
| Vietnamese | 52 declared source keys; `vi-VN` 100%, 0 missing; malformed, omitted and misnamed placeholders are rejected |
| `cargo build -p vietcell-engine -p vietcell-core -p vietcell-i18n` | Passed without the UI |
| `cargo tree -p vietcell-engine -p vietcell-core -p vietcell-i18n --target all --edges normal --prefix none` | Inspected the all-target dependency union: no GUI, windowing, graphics-surface or dialog crate |
| `python tools/check-vietsoft-design.py --source <supplied-design-directory>` | 46 colour pairs passed; supplied token file identity and recorded values matched |
| `openspec validate --all --strict --json` | 69 items passed, 0 failed: 17 changes plus 52 main specs |
| Spec-book / feature-matrix checks | Generated book current; all 71 cited capabilities exist; none uncited |
| `git diff --check` | Passed |

Test counts by target: core 220 unit + 15 integration; engine 42 unit + 6 command-contract +
11 session-contract; i18n 32 unit; xtask 98 unit; engine/i18n one doctest each.

The production engine owns no cell storage. Integration tests use an explicit test-only model
adapter to exercise copy-on-write content, independent documents, selections, undo/redo, nested
groups, failures, retention and close decisions. They do not certify a workbook model, file I/O,
GUI, font rendering or an actual launcher connection.

The new boundary gate rejects mutation-capability calls/references outside `cmd/`, including
qualified paths and raw identifiers. Private session/document fields enforce external read-only
access. This is a repository architecture check, not a sandbox for malicious Rust code.

## What is still open

1. **Task 1.6 — workflow verification.** The upstream runs observed before this work were red
   because `i18n-report` had no inputs under `--no-skips`. The new local result is green, but
   this revision still needs PR/main verification on GitHub Actions. `actionlint` and the
   deliberate failing-branch verification remain outstanding. Do not substitute local results
   for upstream Windows/Ubuntu verification.
2. **Task 6.6 — escaped panic recovery.** The current execution path has not yet added
   `catch_unwind`. Do not claim that a panicking plugin/command is contained. The PIC was asked
   to resolve the explicit-group conflict: restore the pre-command snapshot and keep the group
   open, or roll back the whole group and close it. The recommendation is whole-group rollback.
3. **Task 7.1 — final scripted integration.** The required panic-containing script under both
   date systems depends on that decision and the guard. It has not been added or counted as a
   passing test. Existing passing tests are not a substitute for this scenario.

The conflicting statements are in `specs/engine/session-and-history/spec.md`: a panicking
command must restore the pre-command content/selection/history, while a failed group must
restore its pre-group state. For an explicit group containing prior edits these are different
states. Resolve and document the transaction boundary before adding a test that asserts one.

## Handoff

The latest Claude instruction about VietSoft references is addressed in
`docs/vietsoft-integration.md`, with a reproducible source-identity/colour snapshot. It records
the font format issue, native UI mapping, launcher responsibilities and missing wire contracts.
The supplied Windows launcher did not expose an observable window after attempted launch;
the macOS reference was not run. Neither binary has been certified by this work.

After the PIC chooses panic/group behaviour: reconcile the affected session requirement/task,
implement the guard and final two-epoch script, refresh the catalogue and this record, then run
the same checks and verify Actions before closing the foundation. The runnable shell remains a
later change after the cell-storage prerequisite. No release or launcher protocol was invented.
