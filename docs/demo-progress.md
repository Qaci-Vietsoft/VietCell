# Demo progress

File/CSV/PDF milestone verified locally on Windows. The complete requested scope remains the 48 rows in
[`reference/cel-demo-scope.json`](reference/cel-demo-scope.json). A source marker in that list
is not evidence that a feature has been implemented here.

Delivery order is MVP / Must (37 rows), followed by Beta / Should (8 rows), then
GA / Could (3 rows), as confirmed
2026-12-10. All MVP rows must be implemented and validated before starting the Beta feature
queue. All Beta rows must then be implemented and validated before starting GA. Partial
rows do not satisfy either gate. Inspect GridCraft before each implementation and reuse
compatible code under its applicable commercial-use terms, with notices and integration
tests. The [GA source candidates](reference/gridcraft-ga-candidates.json) are a source review,
not implementation claims. See [delivery priority](../ROADMAP.md#delivery-priority).

## What runs

```powershell
cargo run -p vietcell
cargo run -p vietcell-cli -- list --json
```

The native shell opens an empty workbook. It supports Vietnamese cell entry, keyboard and
pointer selection, a formula bar sharing the cell editor's draft, and undo/redo. The grid
reads only the viewport, including when data exists at the last cell of a sheet.

The File workflow now records committed unsaved changes to per-user recovery storage every
60 seconds, on focus loss and on exit. Startup lists retained copies with last-record times;
Restore opens a new unsaved document, and Keep all for later retains copies for seven more days.
Normal save clears the matching record. File also exposes manual capture and the recovery list;
all four commands run through the CLI registry. Recovery preserves supported model content
without XLSX conversion and does not write beside or replace the source workbook.
See [recovery behavior and limits](file-io.md). This completes recovery recording, not the
broader version-history WBS item or salvage of damaged external files.

The sheet action menu supports adding, renaming, copying, reordering, hiding/showing, deleting
and colouring tabs. Visible sheets can be selected by their tabs. Hidden sheets appear in
the visibility dialog; very hidden sheets remain accessible through the headless command.
Renaming, hiding or deleting the active sheet updates selection in the same undo step.
Duplicate and invalid names produce Vietnamese errors that retain the conflicting user data.

All these actions use `Session::execute`. The CLI lists and invokes the registry generically.
The reachability check distinguishes demonstrated controls from recorded interface debts.
Three history-group controls are absent from the interface by design; the stop-action control
is pending the automation change. A network MCP transport is still pending.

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
Formula copies preserve formulas and adjust relative references, including mixed `$` anchors.
Copying a complete dynamic array recreates its children. Cutting formula cells is refused.
HTML clipboard styles, cut/move reference rewriting and cross-date-system paste remain pending.

Home now exposes Find all (including stored-formula search), Replace with Ctrl+H, Fill series
and Sort rows. Data exposes the deduplication form with explicit comparison columns and header
choice. All use their existing headless commands, with retained fields after errors and one undo
for edits. Sort/deduplication move notes and hyperlinks with rows; sort adjusts moved formula
references. Blocks intersecting array results are refused unchanged. See [editing tools](editing-tools.md).

Home also formats row heights and column widths, hides/shows selected lines and restores
automatic/default sizes through `row.format` and `column.format`. Targets can be disjoint and
overlapping ranges; one undo restores the whole edit. Numeric input follows the spreadsheet
locale. Column widths normalize to whole pixels with a visible warning so XLSX save/reopen
retains the applied dimensions. See [row/column formatting](axis-formatting.md).


Home also copies formatting from a named source cell onto the selection, clears formatting
while retaining values, and fills values and styles to the right. These edits support undo.
Formula fill down/right adjusts relative references. Home AutoSum inserts a total below a
selection or sums contiguous numeric cells above the active cell, without overwriting data.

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
the bundled face as a fallback. Wrapped text derives automatic row heights from the same shaped
layout used for printing; explicit row sizes are retained. Merge, rotation,
conditional formatting and tables remain outstanding. Insert creates and removes web/email hyperlinks, edits classic notes and appends symbols to empty or text cells. These operations support undo and XLSX exchange. Threaded comments and charts remain pending.

Third-party source and dependency provenance is maintained in `ATTRIBUTION.md` and the
corresponding `third_party` licences. The demo interface is branded VietCell.

## Calculation milestone

Selected MIT calculation crates now provide real formula entry and recalculation. The
searchable Insert Function library loads 516 distinct names and available signatures.
Verified examples include SUM, lazy IF, IFERROR, LET, inline LAMBDA, ROUND, PMT and SEQUENCE.
Vietnamese formulas use comma decimals and semicolon arguments; English formulas use dot
decimals and comma arguments. Storage stays canonical across locale changes.

Dynamic arrays protect their children, report blocked spills, resize with inputs, and
preserve anchor/extents/caches through XLSX. Sheet rename/delete rewrites references and
undo restores the initiating edit together with dependent results. Automatic mode refreshes
after edits; manual mode retains caches and shows a stale-result notice until F9. XLSX
preserves that calculation mode. Defined names now support workbook/sheet scopes,
create/update/delete, named LAMBDA and XLSX exchange. See [formula support](formulas.md) for limits and gaps.

## Demo sequence

The compact UI keeps quick actions in the title row, shows current font/size in the ribbon,
uses labelled icon controls for font formatting and highlights the selected row/column in
VietCell green. At 720/1000/1440px widths with a 700px window height, interaction tests verify
at least fourteen visible rows. Ctrl+F1 collapses/restores the ribbon. The formula bar opens
Insert Function directly. The desktop executable also accepts an optional workbook path.

The design was checked against the pinned GridCraft ribbon and Microsoft's public
[Office visual refresh](https://support.microsoft.com/en-gb/office/foundations-experiences/the-new-look-of-office)
and [ribbon display guidance](https://support.microsoft.com/en-us/office/foundations-experiences/show-or-hide-the-ribbon-in-office).
Microsoft screenshots were reference material only and are not redistributed. VietSoft's
platform action palette remains separate from the green workbook/navigation accents.

Windows [preview packaging](windows-preview.md) includes the app, CLI, generated demo workbook,
build hashes and licence notices. CI creates downloadable Windows artifacts after checks
pass and restores Rust build caches on subsequent matching builds. The preview is not a
claim of full MVP completion or a signed production installer.

1. In File, create a gradebook from the template. Enter a student's name and `8,75` as a grade.
2. Select the grade range and choose Home → Tùy chỉnh. Apply `0.00" điểm"` to display `8,75 điểm`.
3. In File settings switch to US English to show `8.75 điểm`, then switch back to Vietnamese.
4. In a text cell enter `Diện tích m`, then choose Insert → Chèn ký hiệu → ² and apply. Undo and redo.
5. In an empty area enter two grades, then `=SUM(A1:A2;1,5)` with the appropriate grade
   addresses. Edit a grade and show that the total changes; undo restores both.
6. In an empty column enter `=SEQUENCE(3)`. In Formulas open Insert function and search SUM.
7. Select manual calculation, change an input, then press F9 to refresh the total.
8. Save as XLSX and reopen to inspect formula results. Export the active sheet as ODS and
   reopen it to inspect the exported values; ODS export does not retain formulas.

The menu and parameter controls are keyboard operable; Escape cancels a sheet dialog.
The interface embeds Be Vietnam Pro with its OFL licence. Glyph checks cover 154 distinct
characters, including the entire Vietnamese precomposed block and decomposed marks.

## Verification and remaining work

`cargo xtask ci --no-skips` checks formatting, clippy, tests, layers, provenance, glyphs,
guarded lints, command boundaries, feature reachability and translations. The full Windows
Row/column milestone run passes all ten checks (1,157 tests including doctests). Package mutation smoke runs in CI; an extended 10,000-case campaign also passes. Truncated ZIP/XML errors report byte positions without altering the current document. CSV quote, delimiter, mixed-line-ending and hostile-input cases also pass through IO, engine and interface tests. UI tests drive controls through AccessKit and compare two drawings;
engine tests cover selection consistency, undo and translated failures.

The foundation checklist is 44/44 and the initial runnable-shell checklist is 39/39. The
workbook-model checklist is 12/57 because its broader acceptance criteria still include
complete name semantics, styles and column widths that have not landed. Formula integration
is a partial implementation of the separate formula-engine change; broad acceptance tasks
are not marked complete merely because the loaded backend exposes those functions.

CEL-01.2, CEL-04.2 and CEL-07.1 are completed for their stated MVP scope. CSV supports UTF-8,
UTF-16LE/BE, Windows-1258, TCVN3 and VNI with an overridable detection estimate, preview,
identifier preservation and cell-specific decoding warnings. The same import runs from Data.

CEL-01.1, CEL-01.4, CEL-02.1, CEL-02.2, CEL-02.3, CEL-02.5, CEL-02.6, CEL-03.7,
CEL-03.8, CEL-06.1, CEL-06.3, CEL-06.5, CEL-07.2 and CEL-07.3 are partial, with
source/test evidence in the scope JSON. XLS/XLSB import is now implemented with explicit
conversion warnings; classic notes exchange text, author, visibility and geometry through XLSX.
Full ODS fidelity, advanced CSV typing, row/column operations, full formula conformance and Vietnamese function
descriptions, iterative calculation, complete name-management semantics, Vietnamese-specific functions, advanced formatting,
advanced Insert features, printing/PDF, AI and collaboration remain outstanding. The full
48-row feature set is not complete.
