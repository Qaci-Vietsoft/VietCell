# Requirement traceability matrix

Rows are the WBS items and the requirement areas behind them. Specs are under
`openspec/specs/` (archived) or `openspec/changes/<change>/specs/` (in flight). "Existing tests" were
already in the repository; "QA tests" were added in this pass (IDs in `TEST_CASES.md`).

Status:
- **Verified**: automated tests pass for the behaviour.
- **Partial**: some scenarios pass, and the gaps are listed.
- **Failing**: tests exist and fail, and the bug is listed.
- **Manual**: covered only by `MANUAL_TEST_CHECKLIST.md`.

| Req ID | WBS | Requirement area | Spec | Existing tests | QA tests | Status |
|---|---|---|---|---|---|---|
| REQ-FILE-RT | 2.2 | XLSX save and reopen keeps values, formulas, styles, merges, names and sheets | `io/spreadsheet-package`, `model/merged-cells` (change) | `files.rs`, `workbook_commands.rs`, io `exchange.rs`, io fuzz corpus | QA-RT-001…008, QA-FUZZ-003 | Verified. Merges and the dense-blank bug were fixed here. Tables are not saved (KNOWN-03); protection is not saved (KNOWN-01) |
| REQ-FILE-TEXT | 2.2 | CSV/TSV import and export, encodings (UTF-8/16, Windows-1258, TCVN3, VNI), BOM | `io/text-import`, `io/foreign-format-import` | `text_export.rs`, io `delimited.rs`, `column_typing.rs` | QA-L10N-001…003, QA-RT-004, QA-FUZZ-004 | Verified |
| REQ-FILE-ODS-PDF | 2.2 | ODS and PDF export, print and print area | `io/print-layout` | `printing.rs`, pdf tests | QA-RT-006 | Verified (ODS values); printing to a device: Manual M-14 |
| REQ-FILE-VERSION | 2.2 | Version history, settings, vi-VN locale | `sharing-and-version-history` (change), `locale` | `recovery.rs`, `workbook_settings_scenarios.rs`, `locale_command.rs` | — | Verified for existing scenarios |
| REQ-HOME | 2.3 | Clipboard, format painter, font, alignment, borders, number format, CF, styles, fill, clear, sort and filter, find | `model/styles-and-formatting`, `model/conditional-formatting-and-validation` | `home.rs`, `clipboard.rs`, `fill.rs`, `cf_styles_scenarios.rs`, `merge_borders_scenarios.rs`, `find_replace.rs`, `sort.rs`, ui `home.rs` | QA-PROP-001, QA-PROP-003 | Partial: 12 ui `home::reaches_*` tests fail (KNOWN-04) |
| REQ-INSERT | 2.4, 2.5 | PivotTable, table, pictures, shapes, charts, sparklines, links, comments, notes, checkbox, dropdown, smart chips | `analysis/pivot-tables`, `model/visual-objects`, `model/chart-definition` | `insert.rs`, `pivot_scenarios.rs`, `charts_sparklines_scenarios.rs`, `visual_objects_scenarios.rs`, `tables_scenarios.rs` | QA-FUZZ-008 (chart over a whole sheet) | Partial: structured references fail (KNOWN-02); 5 ui `insert::reaches_*` fail (KNOWN-04) |
| REQ-PAGE | 2.6 | Margins, orientation, size, print area, breaks, background, print titles, scale, gridlines | `io/print-layout` | `printing.rs`, ui `pagelayout.rs` | — | Verified |
| REQ-FORM-CALC | 2.7 | Function library (505+), dynamic arrays, LET and LAMBDA, names, auditing, calculation options | `calc/*`, `model/defined-names-and-tables` | `formulas.rs`, `auditing_scenarios.rs` | QA-DIFF (89 golden cases), QA-DIFF-dep/manual/circular, QA-PROP-004, QA-PROP-005, QA-FUZZ-001/002 | Verified |
| REQ-VNFUNC | 2.7 | VNWORDS, VNNAME, AMLICH (`VN.WORDS`, `VN.NAME`, `VN.LUNAR`/`VN.SOLAR`) | `calc/vietnamese-functions` (change) | functions `vn_words.rs`, `vn_name_sort.rs`, `documentation.rs` | QA-L10N-030…036, lunar unit tests | Verified after BUG-01/02. The save-time portability warning is still open (OPEN-07) |
| REQ-L10N | 2.7–2.10 | Accent-insensitive search, Vietnamese sort, 1.234,5, dd/mm/yyyy, `;` separator | `i18n/*`, `locale` | `locale_command.rs`, i18n tests | QA-L10N-010…021 | Verified |
| REQ-DATA | 2.8 | Sort, filter, advanced filter, text to columns, flash fill, remove duplicates, validation, consolidate, goal seek, scenarios, data table, solver, subtotal, group, forecast, data model | `analysis/data-tools`, `analysis/what-if` | `filter_outline_scenarios.rs`, `flash_fill_t2c_scenarios.rs`, `remove_duplicates.rs`, `validation_*`, `whatif_solver_scenarios.rs`, `forecast_sheet_scenarios.rs` | QA-PROP-003, QA-FUZZ-007/008 | Partial: table relationships (KNOWN-03); the analyzeData and forecast freeze was fixed (BUG-08) |
| REQ-DATA-G | 2.9 | Trim whitespace, cleanup suggestions, column stats, protected ranges, named ranges, filter views, named functions | `analysis/data-tools` | `analyze_data_scenarios.rs`, `workbook_settings_scenarios.rs` | QA-FUZZ-007 | Verified for existing scenarios |
| REQ-REVIEW | 2.10 | Vietnamese spelling, statistics, accessibility, translate, comments, notes, protect sheet and workbook, allow-edit ranges | `review/*`, `sharing-and-version-history` (change) | `spelling_a11y_scenarios.rs`, `comments_protection_scenarios.rs` | QA-FUZZ-008 (translate) | Failing: protection enforcement (KNOWN-01) |
| REQ-VIEW | 2.11 | Views, freeze, split, zoom, gridlines, headings, formula bar | `ui/*` | ui `view.rs`, `viewport.rs` | — | Verified |
| REQ-CORNER | 2.12 | Account, settings, help, version, AI plugin access | `ai-assistant` (change) | ui `status.rs` | — | Manual (M-61) |
| REQ-AI | 2.13 | Draft from Vietnamese, validation, dialect, never writes, consent, failures, injection | `assist/formula-assistance`, `assist/provider-and-consent` (change) | `assist_formula.rs`, `assist_connect.rs`, assist unit tests | QA-AI-001…012, QA-AIH-001…006 | Verified after BUG-03/04/05/06. Live provider: NOT RUN |
| REQ-AI-AC | 2.13 | Formula autocomplete and argument hints | `assist/formula-assistance` (change) | `formula_complete` unit tests, ui `editing.rs` | QA-AC-001…003 | Verified after BUG-10 |
| REQ-AI-EXPLAIN | 2.13 | Explain a formula, suggest fixes for errors | `assist/formula-assistance` (change) | — | — | Not implemented (no command exists yet) |
| REQ-ROBUST | 2.14 | No panic on hostile input; bounded time; deep nesting; corrupt files | `architecture` (no-panic rule) | io fuzz corpus, `storage_budget.rs` | QA-FUZZ-001…008 | Verified |
| REQ-PERF | 2.14 | Large data entry, save and read within bounds | — | `storage_budget.rs` | QA-FUZZ-006, QA-FUZZ-008 | Verified (5 000 entries in about 9 s debug; save+read under 0.3 s) |
| REQ-RELEASE | 2.15 | Build, package, install, release notes | `release` docs | xtask tests | — | Manual (M-60). The CD pipeline is still gated on the red test backlog |
