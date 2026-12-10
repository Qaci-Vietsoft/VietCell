# model/defined-names-and-tables Specification

## Purpose

Lets a user name a range or a value and work with a block of data as a table that grows by
itself, so formulas can read `DoanhThu` and `BangHang[Số lượng]` instead of `Sheet1!$B$2:$B$97`.

## Requirements

### Requirement: Defined names have scope and validity rules

A name SHALL be scoped either to the workbook or to one sheet. A name SHALL start with a letter,
an underscore or a backslash, SHALL NOT be a valid cell reference in either notation, SHALL NOT
contain spaces, and SHALL be unique within its scope case-insensitively. Vietnamese letters SHALL
be valid name characters.

#### Scenario: Vietnamese name is accepted

- **WHEN** a name written in Vietnamese with diacritics and no spaces is defined
- **THEN** it is accepted and usable in formulas

#### Scenario: A name that looks like a reference is rejected

- **WHEN** a name matching a cell address in either notation is submitted
- **THEN** the command fails explaining the conflict, in the interface language

#### Scenario: Sheet scope shadows workbook scope

- **WHEN** a sheet-scoped name and a workbook-scoped name share a spelling and a formula on that
  sheet uses the spelling
- **THEN** the sheet-scoped name is used, and a formula on another sheet uses the workbook-scoped
  one

### Requirement: A name refers to a range, a constant or a formula

A name's definition SHALL be a reference, a constant value, or a formula. A name whose definition
cannot be resolved SHALL be kept rather than deleted, and formulas using it SHALL report the
unknown-name error.

#### Scenario: A name holding a constant

- **WHEN** a name is defined as a numeric constant and used in a formula
- **THEN** the formula evaluates using that constant

#### Scenario: A broken name is kept and reported

- **WHEN** the sheet a name refers to is deleted
- **THEN** the name remains with a reference error in its definition, formulas using it report the
  unknown-name error, and the name manager shows it as broken

#### Scenario: Renaming a name updates formulas

- **WHEN** a name in use is renamed
- **THEN** every formula referring to it is updated to the new spelling in one undo step

### Requirement: A table is a named range with a header row

A table SHALL have a name following the defined-name rules, a data range, an optional header row
whose labels name its columns, and an optional totals row. Column labels SHALL be unique within
the table and SHALL be made unique automatically when data arrives with duplicates.

#### Scenario: Duplicate headers are disambiguated

- **WHEN** a table is created over data whose header row repeats a label
- **THEN** the repeated label is made unique, and the result reports which labels were changed

#### Scenario: Vietnamese column labels work

- **WHEN** a table's header row holds Vietnamese labels with diacritics and spaces
- **THEN** the labels are stored as typed and are usable as column names in structured references

#### Scenario: Totals row aggregates per column

- **WHEN** a totals row is enabled and a column is set to sum
- **THEN** that column's total cell holds an aggregate over the table's data rows, and it updates
  when rows are added

### Requirement: A table grows when data is typed next to it

Typing in the row immediately below a table, or the column immediately right of it, SHALL extend
the table to include it, carrying the table's formatting and its column formulas. The extension
SHALL be undoable as part of the edit and SHALL be refusable by the user.

#### Scenario: Typing below extends the table

- **WHEN** a value is typed in the first cell of the row below a table
- **THEN** the table's range grows by one row, the new row takes the table's banding, and any
  column formulas are filled into it

#### Scenario: Extension is one undo step with the edit

- **WHEN** the user undoes after that edit
- **THEN** both the typed value and the table extension are reverted together

#### Scenario: The user can stop automatic extension

- **WHEN** the user declines the extension through the offered control
- **THEN** the table's range is unchanged and the typed value stays as an ordinary cell

### Requirement: Inserting and deleting rows inside a table adjusts it

Inserting or deleting rows or columns within a table's range SHALL adjust the table's range,
its column formulas and its totals, and SHALL NOT disturb data outside the table in the same
rows unless the operation was asked to shift the whole sheet.

#### Scenario: Insert inside a table shifts only the table

- **WHEN** a table row is inserted and data sits to the right of the table in the same rows
- **THEN** the table gains a row and the data to the right is not shifted

#### Scenario: Deleting the last data row keeps the table

- **WHEN** the only data row of a table is deleted
- **THEN** the table remains with an empty data area, rather than being removed

### Requirement: Table styles band rows and columns

A table SHALL carry a style defining header, data, banded and totals appearance, with
independent row-banding and column-banding toggles and first- and last-column emphasis. Banding
SHALL follow the table's data rows, so inserting a row re-bands the rest.

#### Scenario: Banding follows an insertion

- **WHEN** a row is inserted in the middle of a banded table
- **THEN** the rows below it take the alternating appearance appropriate to their new positions

#### Scenario: Banding is independent of cell fills

- **WHEN** a cell inside a banded table is given an explicit fill
- **THEN** that cell shows its own fill and the rest of the banding is unaffected

#### Scenario: Table style names are translated

- **WHEN** the table style gallery is listed with the interface language set to Vietnamese
- **THEN** each style's displayed name is Vietnamese while its stored identity is unchanged

### Requirement: Name and table management is available headless

Creating, listing, editing and deleting names and tables SHALL each be a registered command with
a headless path, and listing SHALL report each item's name, scope, definition or range, and
whether it is broken.

#### Scenario: Listing names from automation

- **WHEN** an automation client lists the workbook's names
- **THEN** each name is reported with its scope, definition and broken state

#### Scenario: Creating a table headless

- **WHEN** an automation client creates a table over a range, declaring that the range has
  headers
- **THEN** the table is created with those labels as its column names
