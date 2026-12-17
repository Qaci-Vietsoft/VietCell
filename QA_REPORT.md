# VietCell QA report

Status: **QA pass complete, fixes awaiting G1, independent QA and human review.** Details are
in `qa/`: `TEST_PLAN.md`, `TEST_CASES.md`, `TRACEABILITY_MATRIX.md`, `BUG_REPORT.md`,
`TEST_REPORT.md` and `MANUAL_TEST_CHECKLIST.md`. To run everything: `qa/run_all.ps1` or
`qa/run_all.sh`.

## Result

| | Baseline | Final |
|---|---|---|
| Workspace tests passed | 1611 | **1677** |
| Workspace tests failed | 50 | **49** (all pre-existing, 0 new) |
| NOT RUN | 0 | 1 (live AI evaluation) |
| QA test cases | — | 66: 65 PASS, 1 NOT RUN |
| Requirement areas (WBS 2.2–2.15) | — | 21: 14 verified, 4 partial or failing, 2 manual, 1 not implemented |
| Coverage | not measured | not measured (`cargo llvm-cov` is not available locally) |

## Fixed (regression tests listed per bug in `qa/BUG_REPORT.md`; BUG-12 is verified only when CI runs)

| ID | Sev. | Finding |
|---|---|---|
| BUG-09 | Critical | Reopening an XLSX filled the used rectangle with blank cells (2 → 13 000) |
| BUG-01 | High | `VN.WORDS` and `VN.NAME` gave `#NAME?` in cells: now evaluated by the engine |
| BUG-02 | High | No lunar-calendar function: added `VN.LUNAR` / `VN.SOLAR` (AMLICH, named with the `VN.` prefix the spec requires) |
| BUG-03 | High | The AI HTTP provider had no timeout (hung forever): now 10 s connect, 60 s request |
| BUG-04 | High | AI drafts with unknown names, out-of-grid references or two formulas were offered |
| BUG-07 | High | Merged cells were lost on XLSX save and reopen |
| BUG-05 | Medium | Defined names and table names were never sent to the AI; the consent text now names them |
| BUG-06 | Medium | `VN.` functions were missing from the AI's function catalogue |
| BUG-08 | Medium | Whole-sheet ranges froze analyzeData, forecastSheet, translate, chart insert and chart drawing (200–430 s) |
| BUG-12 | Medium | The CI coverage job never produced a number (config fixed; verified only when CI runs) |
| BUG-10 | Low | `LOG10` was never offered by autocomplete |
| BUG-11 | Low | Test bug: `autofit_col_clamps_to_max` contradicted another test (input fixed, expectation kept) |
| BUG-13 | Low | The 505+ parity count included the `VN.` extensions |

## Still open

| ID | Sev. | Finding | Why |
|---|---|---|---|
| KNOWN-01 | High | Sheet and workbook protection not enforced or saved (7 tests) | Needs its own OpenSpec proposal and G1 |
| KNOWN-02 | High | Structured references with Vietnamese letters give `#REF!` (4 tests) | Pinned `gridcraft-formula` lexer |
| KNOWN-03 | High | Excel Tables not written to or read from XLSX (2 tests) | New package part; out of QA scope |
| KNOWN-04 | Medium | 36 UI harness tests | Pre-existing, owned by the UI session |
| OPEN-05…09 | Medium/Low | Reader's 2M-cell rectangle limit; `VN.` functions not seen by Goal Seek/Solver; no save-time portability report; merges from xls/xlsb/ods; Tết 1972 reference removed (unconfirmed) | See `qa/BUG_REPORT.md` |

No fix was rolled back. None hit the three-attempt limit. Every failing test was left running:
none was skipped, disabled or deleted, and no expected result was changed.

## Process status (AGENTS.md)

These are product changes made by the implementation agent at the user's request. They have
**no** recorded G1 approval and **no** independent QA, so the PR is opened as a **draft** and
must not be merged until those gates exist. Defects are logged in `docs/process/defects.csv` as
"fixed (agent); awaiting G1, independent QA and confirmation". OpenSpec task checkboxes were not
ticked: a passing agent test is not acceptance.

**Not release-ready.**
