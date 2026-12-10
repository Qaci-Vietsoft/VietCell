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

All these actions use `Session::execute`. Forty-three commands are registered; thirty-nine have
interface bindings exercised by headless tests. Three history-group controls are absent from
the interface by design; the stop-action control is pending the automation change. The CLI
invokes the registry generically. A network MCP transport is still pending.

## File and Home priority milestone

The deadline is 2026-12-18. Implementation order is File, Home, then Insert. XLSX open,
save and save-as and CSV/TSV import/export are now executable from the File ribbon and CLI.
Imported workbooks warn about partial fidelity and cached formulas. Saving an unchanged XLSX
retains its original bytes; saving edits requires explicit conversion confirmation. The File ribbon also creates gradebook and class-list templates and previews CSV with encoding, separator and text-column overrides. See
[file formats](file-formats.md) for supported data, limits and remaining codecs.

Home now applies eighteen commands over a cell or Shift-selected rectangle: font family/size,
bold/italic/underline, left/centre/right alignment, wrap, font/fill colours, all-cell borders,
currency, percent, decimal precision, clear contents and value fill-down. Undo/redo includes
styles; basic formatting renders in the viewport and is written to XLSX. Font rendering uses
the bundled face as a fallback. Wrap does not yet resize rows automatically. Merge, rotation,
clipboard/format painter, conditional formatting, tables and full custom number formats remain
outstanding. Insert now creates and removes web/email hyperlinks at the active cell, including display text, Ctrl+click activation, undo and XLSX read/write. Notes, comments and other Insert features remain pending.

Third-party source and dependency provenance is maintained in `ATTRIBUTION.md` and the
corresponding `third_party` licences. The demo interface is branded VietCell.

## Demo sequence

1. Open a Vietnamese CSV using File, or enter `1.234,5` in A1 and text in B1.
2. Hold Shift and use arrows or click another cell to select a rectangle.
3. Apply bold, a fill colour, borders and currency; undo and redo the formatting.
4. Add, rename and copy a sheet; hide/show it and change its tab colour.
5. Save as XLSX, open the saved file, and export the active sheet as CSV or TSV.
6. Edit an imported XLSX and show the conversion confirmation before saving.

The menu and parameter controls are keyboard operable; Escape cancels a sheet dialog.
The interface embeds Be Vietnam Pro with its OFL licence. Glyph checks cover 154 distinct
characters, including the entire Vietnamese precomposed block and decomposed marks.

## Verification and remaining work

`cargo xtask ci --no-skips` checks formatting, clippy, tests, layers, provenance, glyphs,
guarded lints, command boundaries, feature reachability and translations. The full Windows
run passes all ten checks (579 tests including doctests). UI tests drive controls through AccessKit and compare two drawings;
engine tests cover selection consistency, undo and translated failures.

The foundation checklist is 44/44 and the initial runnable-shell checklist is 39/39. The
workbook-model checklist is 8/57 because its broader acceptance criteria still include
defined names, complete styles, column widths and formula evaluation that have not landed.

CEL-01.1, CEL-01.2, CEL-02.2, CEL-02.3, CEL-02.5, CEL-02.6 and CEL-03.7 are partial, with
source/test evidence in the scope JSON. XLS/ODS/XLSB, legacy Vietnamese encodings,
advanced CSV typing, row/column operations, calculation/functions, advanced formatting, advanced Insert features,
printing/PDF, AI and collaboration remain outstanding. Formula input currently reports
unsupported instead of displaying an invented result. The full 48-row feature set is not complete.
