# Foundation verification — 10 December 2026

Local branch: `feat/command-registry-and-session`, based on merged upstream `2bd6222`.
Progress at this verification: **43/44 tasks**. This is not foundation sign-off or a release.

## Results

| Check | Observed result |
|---|---|
| `cargo xtask ci --no-skips` | Exit 0; 8 passed, 0 failed, 0 skipped: fmt, clippy, test, layers, assets, lints, boundary, i18n-report |
| Workspace tests | 428 unit/integration cases plus 2 doctests passed; 430 total |
| Vietnamese | 54 declared source keys; `vi-VN` 100%, 0 missing; malformed, omitted and misnamed placeholders are rejected |
| `cargo build -p vietcell-engine -p vietcell-core -p vietcell-i18n` | Passed without the UI |
| `cargo tree -p vietcell-engine -p vietcell-core -p vietcell-i18n --target all --edges normal --prefix none` | Inspected the all-target dependency union: no GUI, windowing, graphics-surface or dialog crate |
| `python tools/check-vietsoft-design.py --source <supplied-design-directory>` | 46 colour pairs passed; supplied token file identity and recorded values matched |
| `openspec validate --all --strict --json` | 69 items passed, 0 failed: 17 changes plus 52 main specs |
| Spec-book / feature-matrix checks | Generated book current; all 71 cited capabilities exist; none uncited |
| `git diff --check` | Passed |

Test counts by target: core 220 unit + 15 integration; engine 42 unit + 6 command-contract +
11 session-contract + 4 scripted-acceptance; i18n 32 unit; xtask 98 unit; engine/i18n one doctest each.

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
   this revision still needs PR/main verification on GitHub Actions. `actionlint` 1.7.12 passed after verification of the release archive checksum.
   Hosted positive and documented negative-case evidence remain to be recorded. Do not substitute local results
   for upstream Windows/Ubuntu verification.
2. **Tasks 6.6 and 7.1 are complete.** Dispatch catches command/enablement panics, restores
   its checkpoint and rolls back the outermost target group when one was open. The final script
   is exercised under both date systems, including exact restoration of initial fixture bytes,
   canonical/aliased failure names, translated diagnostics and subsequent successful editing.
   Nested groups, other documents and a panicking grouped caller are covered too.

The implementation decision is whole-group rollback on failure. It was recorded while acting
on the PIC's instruction to build all requested features and make routine technical choices.
The change delta, main session spec, design, task and history documentation now agree.

## Handoff

The latest Claude instruction about VietSoft references is addressed in
`docs/vietsoft-integration.md`, with a reproducible source-identity/colour snapshot. It records
the font format issue, native UI mapping, launcher responsibilities and missing wire contracts.
The supplied Windows launcher did not expose an observable window after attempted launch;
the macOS reference was not run. Neither binary has been certified by this work.

Next verify the hosted workflow, then proceed to cell storage and the runnable shell. The
48-row PIC feature scope is recorded in `docs/reference/cel-demo-scope.json`; source claims
such as "available upstream" are not completion claims for this greenfield implementation.
