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

#### Scenario: Insert and delete move validation ranges

- **WHEN** a validation rule applies to A3:A5, a row is inserted above row 1, and later a row inside
  the rule's range is deleted
- **THEN** after the insert the rule applies to A4:A6 (A3 accepts any value and A4 is checked), after
  the delete it applies to the two remaining rows, and a rule whose whole range is deleted no longer
  exists

#### Scenario: A list rule's source range follows the edit

- **WHEN** a list rule takes its items from a range on the same sheet and a column is inserted before
  that range
- **THEN** the rule still offers and accepts the same items, read from the shifted range

