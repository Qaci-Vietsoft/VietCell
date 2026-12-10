# Formula milestone

VietCell uses selected GridCraft calculation crates at pinned revision
`0f2589bfef85b5a6abb4feef6ec3ce2831215e40`, choosing their MIT licence option. The
selection covers parsing, reference adjustment, function implementations and evaluation.
It does not import the upstream application. Notices are recorded in `ATTRIBUTION.md`.

## Using formulas

Enter formulas through a cell, the formula bar, or Formulas → Insert function. The function
dialog searches 516 registered names and shows the backend's available signatures. This
count is the loaded catalogue, not a claim of individual Excel parity for every function.
The adapter tests cover arithmetic, lazy IF/IFERROR, SUM, ROUND, LET, inline LAMBDA, PMT,
SEQUENCE, spill references and cross-sheet references.

Vietnamese entry uses comma decimals and semicolon arguments, for example
`=SUM(A1:A2;1,5)`. US English uses `=SUM(A1:A2,1.5)`. Names remain the standard English
function names. Storage and XLSX use canonical dot-decimal/comma-argument syntax; changing
the session locale changes the editor's syntax. A text-formatted cell keeps `=...` as text.
External clipboard formulas remain inert text.

Automatic mode recalculates after a document edit. Formulas → Calculation mode also offers
manual mode: edits retain saved results, show a stale-result notice and mark formula
caches dirty. F9 or Recalculate workbook refreshes them without changing the selected mode.
XLSX preserves the mode. On import, saved results display initially; F9 explicitly refreshes
them. Unknown functions show `#NAME?`, division by zero shows `#DIV/0!`, and circular
references produce `#CALC!` plus a warning. Invalid syntax leaves the previous cell intact.

Home → Auto sum writes SUM below a selected rectangle, or sums contiguous numbers above
the active empty cell. It refuses to overwrite existing content. Fill down/right and
internal Copy/Paste adjust relative and mixed `$` references. Formula cut/move rewriting
is still pending, so cutting formula cells is refused. Copying a complete dynamic array
recreates its children; copying children without their anchor copies their cached values.

Dynamic arrays protect derived cells from independent edits, retain obstructions as
`#SPILL!`, resize when inputs change, and clear when their anchor is removed. XLSX saves
their anchor, extent and cached children. Renaming/deleting sheets rewrites formula
references. All these mutations, including dependent results, share the initiating edit's
undo step.

## Bounds and remaining work

The adapter currently builds a fresh calculation workbook for every automatic edit or F9.
It is intended for demo-sized workbooks; incremental invalidation and background work are
pending. Calculation runs on a dedicated bounded-stack worker and the UI waits for it.

| Bound | Value |
|---|---|
| Formula entry | 8,192 characters; parser nesting/work limits also apply |
| Formula cells recalculated in one workbook | 10,000 |
| Materialised spilled children | 100,000 |
| Imported array extent | 100,000 cells per anchor |

Exceeding a VietCell calculation bound fails and rolls back the initiating edit. Upstream
evaluation also has its own recursion, work and intermediate-array bounds. These are not
a performance guarantee for every formula. Large-workbook performance, browser execution,
and complete financial/date/lookup conformance remain acceptance work.

Defined names, table/structured-reference metadata, style-introspection functions,
external workbook providers, iterative calculation settings, formula auditing and the
Vietnamese-specific `VNWORDS`, `VNNAME` and `AMLICH` functions are not integrated. References
depending on omitted import metadata can therefore return errors after recalculation.
Full MVP completion is tracked separately in `reference/cel-demo-scope.json`.
