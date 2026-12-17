# VietCell test plan

## Scope

The VietCell workspace (`crates/*`, `apps/*`) against the specifications in `openspec/specs/`
(archived) and `openspec/changes/*/specs/` (in flight), with the WBS items 2.2–2.15 as the
feature list. The QA work adds deep tests where the existing suite was thin: file round trips,
calculation correctness, property-based invariants, hostile input, Vietnamese localisation, and
the AI formula assistant.

## Architecture under test

| Layer | Crates | How it is tested |
|---|---|---|
| 0 vocabulary | `vietcell-core`, `vietcell-i18n`, `vietcell-numfmt`, `vietcell-pdf` | unit tests |
| 1 language | `vietcell-functions` | unit tests, reference tables (VN.WORDS, VN.NAME, lunar) |
| 2 document | `vietcell-model`, `vietcell-io` | unit + package fuzz corpus (`crates/io/fuzz`) |
| 5 engine | `vietcell-engine` (commands, calculation over pinned GridCraft) | integration tests through `Session::execute`, the same command dispatcher the UI and CLI use |
| assist | `vietcell-assist` (HTTP provider) | unit tests + local fake HTTP server on 127.0.0.1 |
| 6 UI | `vietcell-ui` (egui) | `egui_kittest` harness tests (`crates/ui/tests/it`), unit tests |
| apps | `vietcell`, `vietcell-cli` | CLI tests; GUI by manual checklist |

Framework: `cargo test` (built-in harness) everywhere; no new framework was introduced. No
business logic is mocked: only the AI provider is replaced (by a mock hook in engine tests and by
a local fake server in HTTP tests), because a real provider is non-deterministic and external.

## Test levels and where they live

| Level | Files |
|---|---|
| Unit | `crates/*/src/**` `#[cfg(test)]` modules; new: `crates/functions/src/vn/lunar.rs`, `crates/ui/src/formula_complete.rs` (`qa_ac_*`) |
| Integration | `crates/engine/tests/*.rs` (existing 46 files + 7 QA files) |
| Regression | every QA test that reproduces a found bug (named in `BUG_REPORT.md`) |
| Boundary / negative / edge | `qa_fuzz.rs`, `qa_assist.rs`, `qa_localization.rs` (range limits, refusals) |
| Property-based | `qa_properties.rs` (seeded generator, 40 seeds per property, seed printed on failure) |
| Fuzz | `qa_fuzz.rs` + existing `crates/io/fuzz/package.rs` (256 deterministic mutations) |
| Differential | `qa_differential.rs` (89 golden cases, relative tolerance 1e-9) |
| File compatibility / data integrity | `qa_roundtrip.rs` (XLSX, CSV, ODS) |
| Localisation | `qa_localization.rs` |
| Security | `qa_assist.rs` (no cell content in prompt, injection, never writes), `qa_assist_http.rs` (key only in header, never in errors), fuzzed paths confined to temp |
| Performance | `qa_fuzz.rs` QA-FUZZ-006 (5 000 entries, save/read bound), QA-FUZZ-008 (whole-sheet range scans) |
| UI automation | existing `crates/ui/tests/it` kittest suite; the rest in `MANUAL_TEST_CHECKLIST.md` |
| Live AI evaluation | `qa_assist_http.rs::qa_aih_live_evaluation`, `#[ignore]`, needs `VIETCELL_LIVE_AI_KEY` |

## Entry / exit criteria

- Entry: workspace builds; baseline recorded (1661 tests, 1611 pass, 50 fail before QA work).
- A finding is classified as implementation bug, test bug, or environment limit before it is
  fixed. Expected results are never edited to make a test pass; a test is only changed when it
  is itself wrong, and the reason is written next to it.
- Exit: every QA test executed; every failure either fixed with a regression test or recorded in
  `BUG_REPORT.md` with its cause. Release readiness is judged in `TEST_REPORT.md`.

## Not testable in this environment

- Visual rendering of the GUI on a real display (no screen capture of the running app); the
  kittest harness covers widget behaviour, the manual checklist covers the rest.
- A real AI provider (no key may be used; the pasted key in the conversation is treated as
  compromised). Live suite is NOT RUN.
- Line/branch coverage locally (`cargo-llvm-cov` and `llvm-tools` are not installed); the CI
  coverage job was fixed to produce a number.
- Printing to a physical printer; installer on a clean machine.

## How to run

`qa/run_all.ps1` (Windows) or `qa/run_all.sh` (POSIX): builds, runs the whole workspace with
`--no-fail-fast`, then the QA suites one by one, and writes a log per suite under
`qa/results/`.
