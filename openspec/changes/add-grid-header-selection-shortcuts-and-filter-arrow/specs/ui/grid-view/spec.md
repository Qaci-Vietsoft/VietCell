# Spec Delta

## MODIFIED Requirements

### Requirement: Selection supports a cell, ranges and several areas
The grid SHALL support an active cell within a selection, a contiguous range selection, several
non-adjacent areas, whole-row and whole-column selection, and select-all. The active cell SHALL
move within the selection without changing it. Whole-row and whole-column selection SHALL be
reachable by clicking the row or column header, not only by a command with no visible control.

#### Scenario: Active cell cycles within the selection
- **WHEN** Tab or Enter is pressed inside a multi-cell selection
- **THEN** the active cell moves to the next cell in the selection without changing the
  selection itself

#### Scenario: Multiple areas accumulate
- **WHEN** a user holds the multi-select modifier while choosing additional ranges
- **THEN** each range adds to the selection as its own area, all held at once

#### Scenario: Whole-column selection is bounded work
- **WHEN** an entire column is selected on a sparse sheet
- **THEN** the selection is recorded as the column, not as a million cells, and the status-bar
  aggregates compute over the used range

#### Scenario: Clicking a header selects the whole column or row
- **WHEN** a column header (A, B, C...) or a row header (1, 2, 3...) is clicked
- **THEN** the whole column or the whole row becomes the selection, with the active cell at its
  top-left corner
