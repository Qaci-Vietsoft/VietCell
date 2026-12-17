# Test report

Date: 2026-12-17. Revision: `upstream/main` at `f4b89a6` plus the working-tree changes listed below.
OS: Windows 11 (x86_64), Rust stable, debug profile. Command:
`cargo test --workspace --no-fail-fast -- --test-threads=4` (log kept locally, not committed).

> These are **agent-run checks**, not independent QA. Under `AGENTS.md` the fixes still need a
> recorded human G1 approval, an independent testing agent's scenario tests on the built
> revision, and a human review before merge. Nothing here is acceptance evidence.

## Totals

| | Baseline (before QA) | Final |
|---|---|---|
| Tests run (workspace) | 1661 | 1727 |
| Passed | 1611 | **1677** |
| Failed | 50 | **49** |
| Ignored (NOT RUN) | 0 | 1 (live AI evaluation, needs `VIETCELL_LIVE_AI_KEY`) |
| New failures compared with baseline | — | **0** |

The 49 failures are the same tests that failed at baseline, minus the model test that was fixed:

| Binary | Failing | Cause | Bug |
|---|---|---|---|
| engine `comments_protection_scenarios` | 7 | protection not enforced and not saved | KNOWN-01 |
| engine `tables_scenarios` | 4 | Vietnamese letters in structured references (gridcraft lexer) | KNOWN-02 |
| engine `whatif_solver_scenarios` | 2 | tables not written to XLSX | KNOWN-03 |
| ui `it` | 36 | ribbon reachability, drawn snapshots, documented list | KNOWN-04 |

## QA suites added in this pass

| Suite | File | Tests | Result |
|---|---|---|---|
| Differential (89 golden cases + 3) | `crates/engine/tests/qa_differential.rs` | 4 | 4 pass; 89/89 golden cases |
| Round trip | `crates/engine/tests/qa_roundtrip.rs` | 8 | 8 pass |
| Properties | `crates/engine/tests/qa_properties.rs` | 5 | 5 pass |
| Fuzz | `crates/engine/tests/qa_fuzz.rs` | 8 | 8 pass |
| Localisation | `crates/engine/tests/qa_localization.rs` | 14 | 14 pass |
| AI assistant (mock provider) | `crates/engine/tests/qa_assist.rs` | 12 | 12 pass |
| AI HTTP provider (local fake server) | `crates/assist/tests/qa_assist_http.rs` | 7 | 6 pass, 1 NOT RUN (live) |
| Autocomplete | `crates/ui/src/formula_complete.rs` (unit) | 3 | 3 pass |
| Lunar calendar | `crates/functions/src/vn/lunar.rs` (unit) | 5 | 5 pass |

Per-case detail: `qa/TEST_CASES.md` (66 cases: 65 PASS, 0 FAIL, 0 BLOCKED, 1 NOT RUN).

## Static gates (run locally)

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo xtask layers` / `assets` / `lints` / `boundary` | OK |
| `cargo xtask reachability` | unchanged (1 command owed by an in-flight change) |
| `cargo xtask i18n-report` | no new entries; the pre-existing backlog stays (32 missing, 176 hard-coded) |
| `python tools/process/check.py --json` | ok |

## Coverage

**Not measured.** `cargo llvm-cov` is not installed on this machine. In CI the coverage job never
produced a number because it stopped at the first failing binary (BUG-12). It now continues past
failures, but that is unverified until CI runs. No coverage figure is claimed.

## Not testable here

- Real GUI interaction on Windows (clicking, IME, dark theme, printing to a device): see
  `qa/MANUAL_TEST_CHECKLIST.md`.
- Live AI providers: the suite exists and is reported NOT RUN.
- Coverage (see above); macOS/Linux/wasm runs (CI only).

## Release readiness

**Not release-ready.** Four High defects are still open (KNOWN-01, 02, 03 and the UI backlog
KNOWN-04), and the CD pipeline is gated on the red suite. The gates required by `AGENTS.md`
(G1, independent QA, human review) have no evidence for these fixes yet.
