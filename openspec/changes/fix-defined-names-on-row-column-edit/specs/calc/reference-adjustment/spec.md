## MODIFIED Requirements

### Requirement: Names, structured references and whole-range references adjust by rule

A defined name's definition SHALL be adjusted by the same rules as a formula's references. A
structured reference SHALL follow its table rather than its coordinates, so a table that moves or
resizes does not break it.

#### Scenario: Structured reference survives a table move

- **WHEN** a table is moved to another part of the sheet
- **THEN** structured references to it resolve to its new location unchanged in text

#### Scenario: Name definition is adjusted

- **WHEN** rows are inserted inside the range a defined name covers
- **THEN** the name's definition grows accordingly

#### Scenario: Name whose range is deleted becomes broken, not removed

- **WHEN** every cell a name refers to is deleted
- **THEN** the name remains with a reference error in its definition

#### Scenario: Names follow row and column commands

- **WHEN** a workbook name covers `'Trang 1'!$A$1:$A$3`, a second name refers to `'Trang 1'!$B$1`, a
  formula `=SUM(` first name `)` exists, then a row is inserted at row 2, a value is typed in the new
  row and column B is deleted
- **THEN** the first name refers to `'Trang 1'!$A$1:$A$4` and the formula includes the new value, the
  second name's definition holds a reference error instead of pointing at the column that moved
  into B, and the name list reports it as broken

#### Scenario: Sheet-scoped names and other sheets

- **WHEN** rows are inserted on one sheet
- **THEN** names (workbook-scoped or scoped to any sheet) that refer to that sheet are adjusted, names
  that refer only to other sheets are unchanged, and undoing the insert restores every name's
  definition in the same undo step

