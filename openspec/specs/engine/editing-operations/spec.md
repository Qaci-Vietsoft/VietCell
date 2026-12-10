# engine/editing-operations Specification

## Purpose

The operations a user spends the day in — copy and paste, filling a series, inserting and
deleting rows, sorting, filtering, finding and replacing — specified once, as commands, so they
behave identically in the interface, the command line and the agent interface.

## Requirements

### Requirement: Copy and cut capture a complete picture of a range

Copying a range SHALL capture its values, formulas, formats, number formats, validation,
conditional rules, annotations, and row and column sizes. Cutting SHALL capture the same and mark
the source for removal on paste, leaving the source intact until the paste happens.

#### Scenario: Cut source survives until paste

- **WHEN** a range is cut and the user presses escape instead of pasting
- **THEN** the source range is unchanged

#### Scenario: Cut moves references rather than adjusting them

- **WHEN** a range referenced by a formula elsewhere is cut and pasted to a new location
- **THEN** the referring formula points at the new location

#### Scenario: Copy preserves annotations

- **WHEN** a range containing a comment thread is copied and pasted
- **THEN** the pasted range carries the thread

### Requirement: Paste adjusts relative references

Pasting a copied formula SHALL adjust its relative references by the offset between source and
destination, and SHALL leave absolute components fixed. A reference that would move outside the
grid SHALL become a reference error in the pasted formula rather than wrapping.

#### Scenario: Relative reference shifts by the offset

- **WHEN** a formula referring one cell to its left is copied one column right
- **THEN** the pasted formula still refers one cell to its left

#### Scenario: Absolute reference does not move

- **WHEN** a formula with a fully absolute reference is copied anywhere
- **THEN** the pasted formula's reference is unchanged

#### Scenario: Off-grid reference becomes an error

- **WHEN** a formula referring to the cell above is copied to the first row
- **THEN** the pasted formula holds a reference error, and the paste result warns about it

### Requirement: Paste special selects what is pasted

Paste SHALL offer documented variants — values only, formulas only, formats only, number formats
only, validation only, column widths only, everything except borders, and link-to-source — plus
transpose and the arithmetic operations add, subtract, multiply and divide applied against the
destination. Skip-blanks SHALL be available for every variant.

#### Scenario: Values only drops formulas

- **WHEN** a range of formulas is pasted as values only
- **THEN** the destination holds the computed values and no formulas

#### Scenario: Transpose turns rows into columns

- **WHEN** a single-row range is pasted transposed
- **THEN** the destination holds the same values down a single column

#### Scenario: Arithmetic paste combines with the destination

- **WHEN** a range of numbers is pasted with the add operation onto non-empty cells
- **THEN** each destination cell holds its previous value plus the pasted one

#### Scenario: Skip-blanks leaves destinations alone

- **WHEN** a range containing blanks is pasted with skip-blanks enabled
- **THEN** the destination cells under those blanks are unchanged

### Requirement: Paste reports what it could not do

A paste that cannot complete fully — a destination shape that does not match, a protected cell,
a validation failure, a reference error — SHALL report exactly what was affected and SHALL NOT
report plain success.

#### Scenario: Mismatched shape is refused

- **WHEN** a multi-cell range is pasted onto a destination whose shape is not a multiple of the
  source
- **THEN** the command fails explaining the shape mismatch and nothing is written

#### Scenario: Partial paste over protected cells

- **WHEN** a paste covers both editable and locked cells on a protected sheet
- **THEN** the result is a partial outcome naming the cells that were not written

### Requirement: Fill extends values, formulas, formats and series

Filling a range from a seed SHALL copy values, adjust formulas like a paste, extend a detected
numeric or date series, and extend a custom list. Fill SHALL work in all four directions and
SHALL offer a fill-without-formatting choice.

#### Scenario: Numeric series is detected from two seeds

- **WHEN** two cells holding 2 and 4 are selected and filled down
- **THEN** the filled cells continue 6, 8, 10

#### Scenario: Date series steps by the detected unit

- **WHEN** two cells holding the first days of consecutive months are filled down
- **THEN** the filled cells continue by month under the active locale's calendar arithmetic

#### Scenario: Vietnamese custom list extends

- **WHEN** a custom list of Vietnamese weekday names is configured and its first entry is filled
- **THEN** the fill continues through that list in order and wraps at its end

#### Scenario: Fill without formatting keeps the destination's look

- **WHEN** a fill is performed with the without-formatting choice
- **THEN** values and formulas are filled and the destination's existing formats are kept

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

### Requirement: Sort orders rows by one or more keys

Sort SHALL accept several keys with per-key direction, per-key sort-by (values, cell colour, font
colour, icon) and a custom-list order, SHALL use the active locale's collation for text, and
SHALL optionally treat the first row as headers. Sort SHALL move whole rows of the sorted range
so rows stay intact.

#### Scenario: Multi-key sort applies keys in order

- **WHEN** a range is sorted by one column ascending then another descending
- **THEN** rows are ordered by the first key, and ties are broken by the second

#### Scenario: Vietnamese text sorts by locale collation

- **WHEN** a column of Vietnamese names is sorted ascending under vi-VN
- **THEN** the order follows Vietnamese alphabetical order, and the result reports the collation
  locale used

#### Scenario: Rows stay intact

- **WHEN** only one column of a wider data block is selected and a sort is requested
- **THEN** the user is asked whether to expand the selection, and sorting without expanding is
  reported as affecting only that column

### Requirement: Filtering hides rows without changing data

An autofilter SHALL be applicable to a range or a table, with per-column criteria by value
selection, text, number, date, colour, and top-and-bottom rank. Filtering SHALL hide
non-matching rows and SHALL NOT alter any cell. The active criteria SHALL be reportable.

#### Scenario: Filter hides rather than deletes

- **WHEN** a filter is applied and then cleared
- **THEN** every row is visible again with its data unchanged

#### Scenario: Value list offers distinct values

- **WHEN** a column's filter list is opened over Vietnamese labels
- **THEN** the distinct values are listed in locale collation order

#### Scenario: Criteria are reportable headless

- **WHEN** an automation client asks for the active filter criteria
- **THEN** each column's criteria are reported, along with the count of hidden rows

### Requirement: Find and replace span a defined scope

Find SHALL search a selection, a sheet or the whole workbook, in values or in formulas, with
options for case sensitivity, whole-cell matching and diacritic insensitivity. Replace SHALL
report how many replacements it made, and replace-all SHALL be one undo step.

#### Scenario: Diacritic-insensitive find is opt-in

- **WHEN** the user searches for a bare-spelling Vietnamese term with the ignore-diacritics
  option enabled
- **THEN** cells holding the diacritic-bearing spelling match, and with the option off they do not

#### Scenario: Replace all is one undo step

- **WHEN** replace-all changes two hundred cells and the user undoes once
- **THEN** all two hundred revert

#### Scenario: Searching formulas finds the text in the formula

- **WHEN** the search looks in formulas for a function name
- **THEN** cells whose formula contains it are found, including those whose displayed value does
  not

### Requirement: Every editing operation is a command available headless

Each operation in this capability SHALL be a registered command, reachable from the command line
and the agent interface with parameters, and SHALL report its outcome identically on every path.

#### Scenario: Paste special from automation

- **WHEN** an automation client pastes values-only with transpose into a named range
- **THEN** the operation completes and reports the same outcome it would in the interface

#### Scenario: Clipboard is addressable headless

- **WHEN** an automation client copies a range and pastes it in a later call
- **THEN** the clipboard content persists between the calls within the session
