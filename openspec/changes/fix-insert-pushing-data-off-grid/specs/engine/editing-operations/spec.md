## MODIFIED Requirements

### Requirement: Structural insert and delete shift and adjust

Inserting or deleting cells, rows or columns SHALL shift the affected content in the stated
direction, adjust every formula reference in the workbook accordingly, and move annotations,
conditional ranges, validation ranges, tables and defined-name definitions with it.

#### Scenario: Deleting a referenced row breaks only that reference

- **WHEN** a row containing a cell referenced by a formula is deleted
- **THEN** that formula reports a reference error and formulas referring to other rows are
  adjusted and still correct

#### Scenario: Insert shifts conditional ranges

- **WHEN** a row is inserted inside a range carrying a conditional rule
- **THEN** the rule's range grows to include the new row

#### Scenario: Insert is one undo step

- **WHEN** a column insert that adjusts hundreds of formulas is undone
- **THEN** every formula and range returns to its previous state in one step

#### Scenario: Insert that would push content off the grid is refused

- **GIVEN** cell A1048576 holds a value
- **WHEN** a row is inserted anywhere above it
- **THEN** the command fails naming A1048576, no cell, formula or range changes, and no undo step
  is recorded

#### Scenario: Column insert at the right edge is refused the same way

- **GIVEN** cell XFD1 holds a value
- **WHEN** a column is inserted anywhere to its left
- **THEN** the command fails naming XFD1 and the workbook is unchanged

#### Scenario: Formatting alone at the edge does not block

- **GIVEN** the last row holds only formatting and no content
- **WHEN** a row is inserted
- **THEN** the insert succeeds and every cell with content shifts down by one row

#### Scenario: Subtotals do not push content off the grid

- **GIVEN** a data range whose subtotal rows would push a value in the last row off the grid
- **WHEN** subtotals are applied
- **THEN** the command fails with the same message and the workbook is unchanged
