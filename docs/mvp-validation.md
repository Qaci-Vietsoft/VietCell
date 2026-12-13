# MVP implementation evidence

Verified locally on Windows. This records a working milestone, not completion of all MVP rows.

The row/column checkpoint of `cargo xtask ci --no-skips` passes all ten gates: formatting, Clippy, workspace tests, layers, dependency and
asset provenance, glyph coverage, guarded lints, command boundaries, reachability and translations.
The integrated row/column checkpoint executes 1,157 Windows tests including doctests, with no ignored
tests or skipped CI gates (`plan/axis-format-ci-verified.log`). The IO/PDF byte codecs also pass
`cargo check --locked -p vietcell-io -p vietcell-pdf --target wasm32-unknown-unknown`
(`plan/axis-format-wasm.log`).
The registry has 81 commands and 76 demonstrated interface bindings; three absences are deliberate
history controls and two remain owed by named changes. Vietnamese coverage is 100 percent.

The following Home/Data checkpoint adds ten AccessKit tests and an actual CLI script for Find all,
Replace, Fill series, Sort and Remove duplicates. Three engine regressions verify that row
reordering moves notes/links, shifts relative formulas, undoes the full change and refuses array
intersections unchanged. See [editing tools](editing-tools.md). All five interface debts owed
by `ui-shell-and-accessibility` are now demonstrated; its broader acceptance tasks remain open.

Row/column evidence adds six engine tests, three AccessKit flows and an actual CLI/XLSX reopen
in `crates/engine/tests/axis_format.rs`, `crates/ui/tests/it/axis_format.rs` and
`apps/vietcell-cli/tests/axis_format.rs`. It covers locale parsing, overlapping/default targets,
hide/show/reset, one-step undo, bad/oversized input, last-column addressing and preserved cell data.
XLSX coverage verifies 31.5/546-pixel rows, 1/121/1785-pixel columns and hidden rows. Fractional
column requests report their whole-pixel adjustment before saving. The documented limits have
an agreement test. Pointer resize, column fitting and row/column insertion/deletion remain pending.

`cargo build -p vietcell-io -p vietcell-pdf --target wasm32-unknown-unknown` succeeds. Neither
byte-format crate imports filesystem/path APIs or a toolkit. Native spooler dependencies exist only
in the two application binaries and cross the engine boundary through `print_hook::PrintService`.

File evidence is in `crates/io/tests/{exchange,foreign,sniff,legacy_encoding,text_export,package_limits}.rs`,
`crates/engine/tests/{files,text_export,insert,printing}.rs` and `apps/vietcell-cli/tests/file_failures.rs`.
Tests cover content detection, XLS/XLSB imports, Vietnamese encodings, cell-specific replacements,
bounded hostile inputs, notes, atomic file operations and distinct CLI file failure exit codes.

Recovery evidence is in `crates/engine/src/io/autosave/tests.rs`,
`crates/engine/tests/recovery.rs`, `crates/ui/tests/it/recovery.rs`, the shell's logic tests and
`apps/vietcell-cli/tests/recovery.rs`. A child process exits without running destructors, then
another session lists the exact last-record time, defers the copy, restores it with no save path
and saves a new file without changing the original. Tests also cover timed capture without
painting, focus loss, exit with an uncommitted editor draft, live-instance exclusion, failed
restore rollback, malformed records, bounded storage and successful-save cleanup. The snapshot
round trip covers Vietnamese text, formulas/cached values, scoped names, style/theme, notes,
links, print settings, sparse axes, selection and manual calculation. AccessKit drives a
Vietnamese startup offer through keyboard restoration, Later and Escape; actual CLI processes
exercise all four commands. Documentation agreement checks the 60-second interval and
604,800-second retention period. Unix CI additionally verifies private directory/file modes.
Full-quota restoration atomically transfers a record without changing its bytes or needing a
129th slot; a long-running unchanged document refreshes its snapshot before retention expires.
Strict/Transitional XLSX fixtures retain their tested content, report their form through engine
and actual CLI results, and have provenance, integrity and semantic round-trip gates. A corpus
regression exposed a solid-fill color-role swap; repeated solid/patterned saves now retain colors.
The package mutation smoke target runs in ordinary CI with thirteen control cases and 256
mutations. An additional 10,000-case run (seed 20261212) opened 972 cases with coverage notices and
refused 9,028 without panicking. Shared-text/formula expansion, decoded text/attribute budgets,
implicit cell addresses and qualified-attribute shadowing are checked before dense import.
Truncated ZIP/XML failures report byte positions and preserve the open document, selection,
history and saved state. The IO/PDF wasm build also passes at this checkpoint.

CSV delimiter/quoting work passes IO, engine and AccessKit tests plus the complete CI gate.
Cases cover quoted delimiters, multiline Vietnamese text, malformed quotes, mixed line endings,
NUL, a million fields, lone invalid UTF-8 bytes and bounded mutations. The preview reports the
separator and located warnings, rechecks overrides and prevents invalid-quote imports. Regressions
cover quoted semicolons being mistaken for separators and a one-row `name;8,75` decimal-comma
tie. Failed imports preserve the open document, selection and history.
Column choices now cover text, number, three explicit date orders and skip through the same
command and preview pipeline. Tests preserve exact long identifiers, override English date order,
retain invalid values with cell warnings, reject malformed declarations without mutation and
retain preview controls when columns are skipped. AccessKit tests select actual controls and
reach column 17 through a bounded preview window. The 512 KiB declaration budget accepts choices
for all 16,384 source columns. Preview scrollbars reserve stable space when a separator changes.

Formula-looking text stays inert by default. The optional checkbox/command flag parses automatic
columns without calculation or link resolution, reports the opt-in and preserves invalid syntax
as exact text with cell warnings. Tests retain blank cached results for arithmetic, random and
hyperlink formulas, preserve explicit column types, bound candidates at 10,000 and verify that
an explicit later recalculation produces the expected value. Input files stay unchanged.

All nine delimited-text tasks are complete. Export shares six encodings, optional Unicode BOMs,
locale separators, displayed number formats and exact model loss reports between commands and
the UI. Tests cover quotes, line breaks, identifiers, literal BOMs, blank rows, NFC normalization,
TCVN3 ambiguities, every mapped Vietnamese letter and output/field/line/issue budgets. Unmarked
UTF-16 reopens even with CJK text or a surrogate pair split by the sniff prefix. Encoding failures
name cells and preserve existing files, document state and history. AccessKit tests choose actual
encoding/BOM/separator controls, cancel and retry failed legacy output as UTF-8. The export does
not recalculate formulas or mark the workbook saved. The broader File WBS row remains partial.

Already-open canonical paths now activate the existing document, preserving unsaved content,
selection and undo without reimporting. Source identity also covers CSV imports that have no
XLSX save path. Real OS lock/sharing tests require explicit read-only opt-in; GUI tests cancel,
accept, import and save a copy to another path. Save and data exports refuse the read-only source
even after its lock is released or its file is removed. A successful Save As detaches the copy.
All 32 interface file tests pass, including reopening without a second import or lost edits.

Native-path tests save and reopen Vietnamese directories with spaces beyond 260 characters.
Case-only replacement requires an explicit command flag and a cancellable UI confirmation on
a case-insensitive filesystem; case-sensitive volumes create distinct files. Normal Save works
after confirmation. Invalid names, NUL, missing parents, excessive filename length and directory
targets produce localized failures without mutation. All 33 UI file tests pass. The first full
path run exposed an obsolete generic CLI-error assertion; the next exposed timestamp collisions
between parallel CLI fixture directories. Exact-path assertions and an atomic directory suffix
fix both without skipping tests or reducing concurrency.

`crates/engine/tests/it/file_workflow.rs` builds a Vietnamese workbook entirely through commands,
saves and reopens XLSX, opens independent synthetic TCVN3 bytes and transfers their typed cells
into the original workbook using clipboard commands. It calculates a total, paginates on A4 and
exports deterministic PDF. Every command's warnings reach the shared formatter. A test reader
decodes PDF UTF-16 ActualText and compares names, diacritics, identifiers and decimal-comma values;
it does not claim to be a general PDF conformance validator. PDF export preserves both source
files, the workbook save path, modified state and undo history.

Hosted Linux and Windows checks pass for column-control commit `b1fd525` in
[QACI CI run 49053239196](https://github.com/Qaci-Vietsoft/VietCell/actions/runs/49053239196).
This hosted result precedes formula opt-in; that addition has the local checkpoint above.

The first CSV CI attempt hit Windows disk-space error 112. After explicit user authorization,
the Cargo dry run was checked to contain only generated paths under this workspace's
`target/debug`, and `cargo clean --profile dev -p vietcell-ui -p vietcell-engine` removed
22.7 GiB of artifacts. The final CI and IO/PDF wasm build pass; raw recursive-directory deletion
had been rejected by automatic approval review. This CI run disabled incremental compilation
only through its process environment, without changing repository build settings.

Print evidence covers locale paper defaults, sheet-local settings and undo, page areas, titles,
manual breaks, order, fit scaling, Vietnamese measurements, deterministic PDF and XLSX page/axis
round trips. Headers include translated presets, explicit locale date/time input, first-page/count
fields and bounded section elision. Printed notes append after content with cell references,
continue across pages without lost lines, and support visible boxes with clipping warnings. UI tests validate impossible dates and compare preview-export
bytes to headless export. `crates/pdf/tests/output.rs` renders embedded glyph subsets with independent
Hayro; local pypdf extraction also matches Vietnamese source text.
Grid and print use the same shaped text layout. AccessKit tests compare derived wrapped-row
heights to printed geometry, preserve document metadata, reuse the cache across selection and
refresh it after formatting/undo. Sparse-axis tests cover hidden runs and reverse navigation.
Updated grid recordings and a Vietnamese wrapped-text render were visually inspected.
Engine and interface tests inject a
spooler and compare its bytes and settings to PDF export. The native CLI printer-discovery command
also succeeds against the Windows adapter. No test submits a physical print job.

Foreign-format fuzz targets, the full external round-trip/conformance corpus, full imported-object
fidelity, browser download UI and remaining print visuals are outstanding work. They are not
implied by the passing workspace gate. The WBS currently records three complete MVP rows:
CEL-01.2, CEL-04.2 and CEL-07.1; broader File/Print/Page Layout rows remain partial.
