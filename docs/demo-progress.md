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

All these actions use `Session::execute`. Eighteen commands are registered; fourteen have
interface bindings exercised by headless tests. Three history-group controls are absent from
the interface by design; the stop-action control is pending the automation change. The CLI
invokes the registry generically. A network MCP transport is still pending.

## Reused GridCraft interface

At the operator's request, the native UI now reuses GridCraft's code-drawn icons, five ribbon
widget functions, tab/card layout and horizontal overflow arrows. Its nine tabs are translated
into Vietnamese and use VietCell's font and colour tokens. The source is pinned to
`0f2589bfef85b5a6abb4feef6ec3ce2831215e40`; MIT notices and original file hashes are retained
under `third_party/gridcraft` and listed in `ATTRIBUTION.md`.

The sheet controls dispatch real VietCell commands. Controls whose engine implementation is
still absent are disabled, with an unavailable explanation; copying the interface does not
change the implementation status of calculation, file formats or other CEL features.

## Demo sequence

1. Enter `1.234,5` in A1 and text in B1. Show the shared formula-bar/cell draft.
2. Undo and redo the entries using both buttons and keyboard shortcuts.
3. Add a sheet from the sheet action menu, rename it, and copy it.
4. Change tab order, hide a sheet, then show it again through the visibility dialog.
5. Set a tab colour, delete a sheet, then undo to restore it.

The menu and parameter controls are keyboard operable; Escape cancels a sheet dialog.
The interface embeds Be Vietnam Pro with its OFL licence. Glyph checks cover 154 distinct
characters, including the entire Vietnamese precomposed block and decomposed marks.

## Verification and remaining work

`cargo xtask ci --no-skips` checks formatting, clippy, tests, layers, provenance, glyphs,
guarded lints, command boundaries, feature reachability and translations. The full Windows
run passes all ten checks. UI tests drive controls through AccessKit and compare two drawings;
engine tests cover selection consistency, undo and translated failures.

The foundation checklist is 44/44 and the initial runnable-shell checklist is 39/39. The
workbook-model checklist remains 7/57 because its broader acceptance criteria still include
defined names, styles, column widths and formula evaluation that have not landed.

CEL-01.1 and CEL-02.5 are partial: empty workbook creation and sheet operations work. File
opening/saving, templates, CSV encodings, row/column operations, calculation/functions, full
formatting, charts, pivots, printing/PDF, AI and collaboration remain outstanding. Formula input
currently reports unsupported instead of displaying an invented calculated value. This build
is an early demo milestone; the full 48-row feature set is not complete.
