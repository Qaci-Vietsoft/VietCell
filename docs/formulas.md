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

## Defined names

The file boundary converts LET/LAMBDA parameter prefixes and newer-function, spill and
implicit-intersection spellings to the XLSX forms, and removes file prefixes on import.
Tests inspect those spellings and reopen/recalculate the output in VietCell; manual testing
in Microsoft Excel remains outstanding. Export refuses formulas whose XLSX spelling exceeds
8,192 characters, preserving the previous destination on failure.

Formulas → Defined names creates a workbook or sheet-scoped name from the selected
rectangle, using absolute references and quoted sheet names. An explicit definition may
also be a constant, an absolute reference, a formula or a named LAMBDA. Use the name in
formulas, for example `=SUM(DiemToan)` or `=Double(5)` for a named LAMBDA.

Choose a listed name to load its definition, then Apply to update it. New definitions
refuse a duplicate unless Replace definition is selected. Delete defined name removes the
chosen name; dependent formulas update and undo restores both. Sheet-local names shadow
workbook names. Their scope uses stable sheet identities, so reordering keeps scope,
copying a sheet copies its local definitions, and deleting a sheet removes its local names.
Sheet rename/delete adjusts references inside definitions. XLSX retains scopes, comments
and hidden flags; hidden names are not listed in the interface.

New relative-reference definitions are refused: use `$A$1` or leave the definition blank
to use the selection. Imported relative definitions remain stored. Renaming a name with
reference rewriting, changing the scope of an existing name, Create from Selection labels,
and Unicode case-folding parity in the backend remain pending. A different name/scope
creates a separate definition; it does not rename the original. At most 10,000 names are
accepted. Name definitions and their dependent results share one undo step.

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

Table/structured-reference metadata, style-introspection functions,
external workbook providers, iterative calculation settings, formula auditing and the
Vietnamese-specific `VNWORDS`, `VNNAME` and `AMLICH` functions are not integrated. References
depending on omitted import metadata can therefore return errors after recalculation.
Full MVP completion is tracked separately in `reference/cel-demo-scope.json`.
