# Home and Data editing tools

Home exposes Find all, Replace (also Ctrl+H), Fill series and Sort rows. Data exposes
Remove duplicates and the same sort command. Each opens a translated form derived from the
registered command parameters. Fill and deduplication always ask for parameters before executing,
even though their headless parameters have defaults. Apply confirms; Escape cancels. The first
text field receives focus once. A failed operation retains its fields and reports the outcome
inside the dialog so it can be corrected and retried.

Find all searches the active sheet's cell values, optionally ignoring Vietnamese accents or
matching stored formula expressions. Entering a range limits the search; blank searches the
whole active sheet. Results contain the total count and at most 100 addresses. Case matching is
insensitive. Searching does not modify cells or add an undo step. Currency/date display patterns
are not part of this value search; workbook-wide search remains pending.

Replace rewrites text cells only, in one undo step, with the same accent option and optional
range. Empty replacement text removes occurrences. Number, logical, error and formula cells are
kept and reported if their values match. A partial replacement remains a partial outcome; if
cells changed, the form closes and shows the report, so pressing Apply cannot accidentally repeat
that edit. A partial result that changed nothing keeps the form available for correction.

Fill series extends the seeds at the chosen edge of a rectangular block, in any of four
directions. Two numeric seeds continue their difference; dates, relative formulas and the
built-in Vietnamese weekday/month/quarter lists follow the same rules as `edit.fill` in the CLI.
The formatting option chooses whether to copy seed formatting or retain destination formatting.
The entire fill is undoable once. Custom persisted lists and a pointer fill handle remain pending.

Sort rows uses one or more key columns, for example `A:asc,B:desc`, and can preserve the first
row as a header. Empty range uses the selection. A narrow column inside a wider block waits for
the explicit expansion choice; declining expansion reports that only the selected column moved.
The active locale selects collation; Vietnamese alphabet ordering and any character-code fallback
are reported. Sort moves cell contents/styles, notes and hyperlinks together within the block;
relative references in moved formulas adjust to their new rows. Formula references outside the
block are not rewritten. Filters, sorting by colour/custom lists and personal-name parsing remain
pending; the Home control is labelled Sort rows accordingly.

Remove duplicates uses the selected block or an entered range, a chosen set of column letters
(blank compares all) and an explicit header option. It keeps the first matching row, ignores
letter case and preserves Vietnamese accent distinctions. Values of different types stay distinct.
Survivors compact inside the block, taking their notes and hyperlinks with them; metadata belonging
to removed rows is removed. Headers and annotations outside the block stay in place. Moved formula
references adjust inside their rows, and limitations on outside formulas are reported. One undo
restores contents, formulas and annotations. Text-to-columns and pattern-based filling remain pending.

Sort and deduplication refuse blocks intersecting dynamic array results, without changing content,
because reordering part of an array would corrupt its anchors. Each sort, fill or deduplication is
bounded at 200,000 cells before mutation. These tools use the same engine commands through the
generic CLI: `edit.findAll`, `edit.replace`, `edit.fill`, `data.sort`, `data.removeDuplicates`.
There is no additional network MCP transport in this milestone.

Evidence: ten AccessKit interaction tests in `crates/ui/tests/it/editing_tools.rs`, an actual CLI
script in `apps/vietcell-cli/tests/editing_tools.rs`, and row-movement regressions in
`crates/engine/tests/row_tools.rs`, alongside the existing search, fill, sort and deduplication
engine suites. Broader UI OpenSpec acceptance tasks remain open until their full criteria pass.
