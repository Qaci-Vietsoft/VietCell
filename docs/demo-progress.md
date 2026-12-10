# Demo progress

Verified locally on Windows, 2026-12-10. The complete requested scope remains the 48 rows in
[`reference/cel-demo-scope.json`](reference/cel-demo-scope.json). A source marker in that list
is not evidence that a feature has been implemented here.

## What runs

```powershell
cargo run -p vietcell
cargo run -p vietcell-cli -- list --json
```

The native shell opens an empty workbook. It supports Vietnamese cell entry, keyboard and
pointer selection, a formula bar sharing the cell editor's draft, and undo/redo. The grid
reads only the viewport, including when data exists at the last cell of a sheet.

The sheet action menu supports adding, renaming, copying, reordering, hiding/showing, deleting
and colouring tabs. Visible sheets can be selected by their tabs. Hidden sheets appear in
the visibility dialog; very hidden sheets remain accessible through the headless command.
Renaming, hiding or deleting the active sheet updates selection in the same undo step.
Duplicate and invalid names produce Vietnamese errors that retain the conflicting user data.

All these actions use `Session::execute`. Fifty-four commands are registered; fifty have
interface bindings exercised by headless tests. Three history-group controls are absent from
the interface by design; the stop-action control is pending the automation change. The CLI
invokes the registry generically. A network MCP transport is still pending.

## File and Home priority milestone

The deadline is 2026-12-18. Implementation order is File, Home, then Insert. XLSX open,
save and save-as and CSV/TSV import/export are now executable from the File ribbon and CLI.
Imported workbooks warn about partial fidelity and cached formulas. Saving an unchanged XLSX
retains its original bytes; saving edits requires explicit conversion confirmation. The File ribbon also creates gradebook and class-list templates and previews CSV with encoding, separator and text-column overrides. See
[file formats](file-formats.md) for supported data, limits and remaining codecs.

Identifier and phone columns formatted as text preserve leading zeroes during entry and XLSX exchange.

Home Copy/Cut/Paste and native Ctrl+C/X/V events support one rectangular block, up to
100,000 cells and 16 MiB. Internal copies retain values, styles and web/email links across
sheets and workbooks. Overlapping pastes use the copied snapshot. Cut copies and clears the
source immediately, and undo restores it. External tab-separated text preserves blank rows,
quoted tabs/newlines and leading-zero identifiers. A paste is one undo step.
Formula copies paste cached values with a warning. Cutting formula cells is refused.
HTML clipboard styles, relative formula movement and cross-date-system paste remain pending.


Home also copies formatting from a named source cell onto the selection, clears formatting
while retaining values, and fills values and styles to the right. These edits support undo.
Formula-relative fill remains pending.

Home → Find and Ctrl+F search stored cell values on the active sheet. Search ignores case,
optionally ignores Vietnamese accents, advances in row/column order and wraps at the end.
Searching changes selection without adding undo history. It searches raw values, so dates
are searched by their stored serial number. Formula-source and workbook-wide search remain pending.

File also imports ODS sheets and exports active-sheet values to ODS. File settings switch
number and date display between Vietnamese and US English for the current session.

Home now applies twenty-two commands over a cell or Shift-selected rectangle: font family/size,
bold/italic/underline, left/centre/right alignment, wrap, font/fill colours, all-cell borders,
currency, percent, decimal precision, custom number formats, clear contents and value fill-down. Undo/redo includes
styles; basic formatting renders in the viewport and is written to XLSX. Font rendering uses
the bundled face as a fallback. Wrap does not yet resize rows automatically. Merge, rotation,
conditional formatting and tables remain outstanding. Insert creates and removes web/email hyperlinks and appends symbols to empty or text cells. Both operations support undo and XLSX exchange. Notes, comments and charts remain pending.

Third-party source and dependency provenance is maintained in `ATTRIBUTION.md` and the
corresponding `third_party` licences. The demo interface is branded VietCell.

## Demo sequence

1. In File, create a gradebook from the template. Enter a student's name and `8,75` as a grade.
2. Select the grade range and choose Home → Tùy chỉnh. Apply `0.00" điểm"` to display `8,75 điểm`.
3. In File settings switch to US English to show `8.75 điểm`, then switch back to Vietnamese.
4. In a text cell enter `Diện tích m`, then choose Insert → Chèn ký hiệu → ² and apply. Undo and redo.
5. Save as XLSX, export the active sheet as ODS and reopen the ODS. The grade is still numeric.

The menu and parameter controls are keyboard operable; Escape cancels a sheet dialog.
The interface embeds Be Vietnam Pro with its OFL licence. Glyph checks cover 154 distinct
characters, including the entire Vietnamese precomposed block and decomposed marks.

## Verification and remaining work

`cargo xtask ci --no-skips` checks formatting, clippy, tests, layers, provenance, glyphs,
guarded lints, command boundaries, feature reachability and translations. The full Windows
run passes all ten checks (735 tests including doctests). UI tests drive controls through AccessKit and compare two drawings;
engine tests cover selection consistency, undo and translated failures.

The foundation checklist is 44/44 and the initial runnable-shell checklist is 39/39. The
workbook-model checklist is 8/57 because its broader acceptance criteria still include
defined names, complete styles, column widths and formula evaluation that have not landed.

CEL-01.1, CEL-01.2, CEL-01.4, CEL-02.2, CEL-02.3, CEL-02.5, CEL-02.6, CEL-03.7 and CEL-03.8 are partial, with
source/test evidence in the scope JSON. XLS/XLSB, full ODS fidelity, legacy Vietnamese encodings,
advanced CSV typing, row/column operations, calculation/functions, advanced formatting, advanced Insert features,
printing/PDF, AI and collaboration remain outstanding. Formula input currently reports
unsupported instead of displaying an invented result. The full 48-row feature set is not complete.
