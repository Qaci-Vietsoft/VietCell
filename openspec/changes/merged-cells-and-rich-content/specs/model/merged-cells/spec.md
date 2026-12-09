# Spec Delta

## Purpose

Lets a range of cells read and behave as one — the header spanning a form, the title over a table —
and states exactly what every other operation does when it meets a merged area, so a merge never
silently changes a number.

## ADDED Requirements

### Requirement: A merge is a sheet-level record over a rectangle

A sheet SHALL hold a set of merged areas, each a rectangle of two or more cells. Merged areas SHALL
NOT overlap. Merging a range that overlaps an existing merged area SHALL either absorb it or be
refused by the documented rule, and SHALL report which.

#### Scenario: A merge is recorded, not written per cell

- **WHEN** a range is merged
- **THEN** one merged-area record exists and no per-cell merge flag is stored

#### Scenario: Overlapping merges cannot both exist

- **WHEN** a merge is requested over a range overlapping an existing merged area
- **THEN** the documented rule is applied and the result reports whether the existing area was
  absorbed or the request refused

#### Scenario: A single cell cannot be merged

- **WHEN** a merge is requested on one cell
- **THEN** the command fails saying a merge needs at least two cells

### Requirement: The top-left cell holds the value; the others are cleared with a report

The merged area's top-left cell SHALL hold the content. Merging a range where another cell also has
content SHALL warn, naming those cells, and SHALL discard their content only on confirmation. The
discarded content SHALL be restored by undo.

#### Scenario: Losing content requires confirmation

- **WHEN** a range is merged where two cells besides the top-left hold values
- **THEN** the user is warned naming those cells and nothing is discarded until confirmed

#### Scenario: Automation must ask explicitly

- **WHEN** an automation client merges such a range without stating that content may be discarded
- **THEN** the command fails naming the cells, rather than discarding silently

#### Scenario: Undo restores the discarded values

- **WHEN** a confirmed merge discards content and the user undoes
- **THEN** the merge is removed and every discarded value returns

### Requirement: A reference into a merged area resolves to the top-left value

A formula referencing any cell of a merged area SHALL read the top-left cell's value. A reference to
a non-top-left cell SHALL NOT read blank, and SHALL NOT be rewritten. Aggregating a range covering a
merged area SHALL count the value once.

#### Scenario: Referencing the covered cell reads the value

- **WHEN** a formula references a non-top-left cell of a merged area holding a number
- **THEN** it reads that number

#### Scenario: A sum does not double-count

- **WHEN** a range spanning a merged area of four cells with the value 10 is summed
- **THEN** the sum includes 10 once

#### Scenario: Counting blanks is consistent with the single value

- **WHEN** a blank-count is taken over that range
- **THEN** the covered cells are counted by the documented rule, which the documentation states

### Requirement: Selection and navigation treat a merged area as one cell

Clicking or navigating into any part of a merged area SHALL make the whole area the active cell.
Keyboard movement SHALL step over it in one move, and extending a selection across it SHALL include
the whole area.

#### Scenario: Navigation steps over the area

- **WHEN** the active cell is to the left of a four-column merged area and the move-right binding is
  used
- **THEN** the active cell becomes the merged area, and the next move lands beyond it

#### Scenario: Selection cannot cover half a merge

- **WHEN** a selection is extended to cover part of a merged area
- **THEN** the selection grows to include the whole area, and the interface reports the adjustment

#### Scenario: Assistive technology reports the span

- **WHEN** a merged area is the active cell
- **THEN** its reference, its value and the number of rows and columns it spans are announced

### Requirement: Editing operations over a merged area have declared behaviour

Sorting, filtering, inserting and deleting over a range containing a merged area SHALL each either
work by the documented rule or be refused with a reason. None SHALL partially dismantle a merge or
move a value out of its area.

#### Scenario: Sorting a range with merges is refused or handled by rule

- **WHEN** a sort is requested over a range containing merged areas of unequal size
- **THEN** the command fails explaining that the merges prevent a row-wise sort, rather than
  scrambling the data

#### Scenario: Uniform merges can be sorted

- **WHEN** every row of the sorted range has merges of identical shape
- **THEN** the sort proceeds, moving each row's merged areas with it

#### Scenario: Filtering hides whole merged rows

- **WHEN** a filter hides a row covered by a merged area spanning several rows
- **THEN** the documented behaviour applies and the result reports it, rather than drawing a
  half-hidden merge

#### Scenario: Insert and delete adjust the area

- **WHEN** a row is inserted inside a merged area, and separately a row of that area is deleted
- **THEN** the area grows or shrinks accordingly, and deleting every row of the area removes it,
  reported in the operation's summary

#### Scenario: Merged areas are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** merged areas are among the range-holding subsystems it asserts are visited

### Requirement: Merged areas render, paginate and round-trip faithfully

A merged area SHALL draw as one cell with the top-left cell's format and alignment across the whole
area, SHALL be considered as one block by pagination so a page break does not split it unless the
area is wider or taller than a page, and SHALL survive a save and reopen unchanged.

#### Scenario: One border, one fill

- **WHEN** a merged area is drawn
- **THEN** its border and fill follow its outer edge, not the hidden interior grid lines

#### Scenario: Pagination keeps it whole

- **WHEN** a merged area would straddle a page break
- **THEN** the break moves before it, unless the area exceeds a page, in which case the documented
  split rule applies and is reported

#### Scenario: Round trip preserves the merges

- **WHEN** a workbook with merged areas is saved and reopened
- **THEN** every area has the same rectangle and the same value, and a structural comparison reports
  no difference

### Requirement: Centre-across-selection is named as a separate, absent feature

VietCell SHALL NOT present merging as the way to centre a title without merging, and SHALL document
that the alternative formatting-only approach is not implemented, so a user is not left expecting
it.

#### Scenario: The documentation distinguishes them

- **WHEN** the merge documentation is read
- **THEN** it states that centre-across-selection is a different, unimplemented feature

#### Scenario: A file using it is reported

- **WHEN** a file using the formatting-only alternative is opened
- **THEN** the open result reports it as an unsupported alignment rather than converting it to a
  merge

### Requirement: Merge operations are commands available headless and bounded

Merging, unmerging, and listing a sheet's merged areas SHALL each be a registered command with a
headless path. A sheet SHALL support a documented maximum number of merged areas, reporting an
error naming the limit.

#### Scenario: Listing from automation

- **WHEN** an automation client lists a sheet's merged areas
- **THEN** each is reported with its rectangle and its top-left value

#### Scenario: Unmerge restores addressable cells

- **WHEN** a merged area is unmerged
- **THEN** every cell is individually addressable again, the value stays in the former top-left
  cell, and one undo restores the merge

#### Scenario: The area limit is named

- **WHEN** a merge would exceed the documented maximum for a sheet
- **THEN** the command fails naming the limit
