# core/cell-addressing Specification

## Purpose

Defines how VietCell names a cell, a range and a sheet in text, so formulas, saved files, the
command interface and the agent interface all agree on what `B7`, `$A$1:$C$9` and
`'Báo cáo'!A1` refer to.

## Requirements

### Requirement: Grid bounds

A worksheet SHALL have 1,048,576 rows and 16,384 columns, numbered from 1 and lettered from `A`
to `XFD`. These bounds are an interchange contract with the file formats VietCell reads and
writes, so they SHALL NOT differ between the desktop, web and headless builds.

#### Scenario: Address at the last cell is accepted

- **WHEN** the address `XFD1048576` is parsed
- **THEN** it resolves to row 1,048,576 and column 16,384

#### Scenario: Address past the last column is rejected

- **WHEN** the address `XFE1` is parsed
- **THEN** parsing fails with an out-of-bounds error naming the column

#### Scenario: Row zero is rejected

- **WHEN** the address `A0` is parsed
- **THEN** parsing fails with an out-of-bounds error naming the row

### Requirement: A1 notation round-trips

A cell address SHALL parse from A1 notation and format back to the identical text, with column
letters uppercase. Lowercase column letters SHALL be accepted on input and normalized to
uppercase on output.

#### Scenario: Lowercase input is normalized

- **WHEN** the text `bc12` is parsed and formatted again
- **THEN** the result is `BC12`

#### Scenario: Multi-letter columns round-trip

- **WHEN** each of `A1`, `Z1`, `AA1`, `AZ1`, `BA1` and `XFD1` is parsed and formatted again
- **THEN** each result equals its input

### Requirement: Absolute and relative components

Each of a cell address's row and column SHALL independently carry an absolute or relative
marker, written as a `$` before the absolute component. All four combinations SHALL parse,
format and compare as distinct addresses pointing at the same cell.

#### Scenario: Mixed anchoring round-trips

- **WHEN** each of `A1`, `$A1`, `A$1` and `$A$1` is parsed and formatted again
- **THEN** each result equals its input and all four resolve to row 1, column 1

#### Scenario: Anchoring is part of identity

- **WHEN** `A1` and `$A$1` are compared as addresses
- **THEN** they are not equal, although they designate the same cell

### Requirement: R1C1 notation

A cell address SHALL also parse from and format to R1C1 notation, where absolute components are
written as numbers and relative components as offsets in brackets relative to a stated base
cell. Converting an address between A1 and R1C1 SHALL preserve which components are absolute.

#### Scenario: Relative R1C1 resolves against a base

- **WHEN** `R[-1]C[2]` is resolved with base cell `C3`
- **THEN** it refers to the cell at row 2, column 5, with both components relative

#### Scenario: Absolute R1C1 ignores the base

- **WHEN** `R2C5` is resolved with base cell `C3`
- **THEN** it refers to row 2, column 5, with both components absolute

#### Scenario: Relative offset leaving the grid is rejected

- **WHEN** `R[-5]C1` is resolved with base cell `A2`
- **THEN** resolution fails with an out-of-bounds error

### Requirement: Range addresses normalize their corners

A range address SHALL be written as two cell addresses separated by `:` and SHALL normalize so
its first corner is the top-left and its second the bottom-right, while keeping each corner's
absolute and relative markers. A single cell SHALL be a valid range of one cell.

#### Scenario: Reversed corners normalize

- **WHEN** the range `C9:A1` is parsed
- **THEN** it is equal to the range `A1:C9`

#### Scenario: Whole columns and whole rows are ranges

- **WHEN** `B:D` and `3:7` are parsed
- **THEN** `B:D` covers columns 2 to 4 over every row, and `3:7` covers rows 3 to 7 over every
  column

### Requirement: Sheet-qualified references

A reference MAY name the sheet it belongs to, separated from the address by `!`. A sheet name
that contains a space, an apostrophe or a character that would be ambiguous SHALL be quoted with
apostrophes on output, and an embedded apostrophe SHALL be doubled. A reference MAY span a range
of sheets written as two sheet names separated by `:`.

#### Scenario: Vietnamese sheet name round-trips

- **WHEN** the reference `'Báo cáo tháng 1'!A1` is parsed and formatted again
- **THEN** the result equals the input, with the diacritics unchanged

#### Scenario: Embedded apostrophe is doubled

- **WHEN** a sheet named `Q1'24` is formatted in a reference
- **THEN** the output is `'Q1''24'!A1` for cell `A1`

#### Scenario: Unqualified reference belongs to the active sheet

- **WHEN** the reference `A1` is resolved with no sheet named
- **THEN** it resolves on the sheet the resolution context names as active

### Requirement: Address notation is locale-independent

Address and reference notation SHALL be identical in every locale, including vi-VN: column
letters, `$`, `!`, `:` and the R1C1 letters SHALL NOT be translated. Only text VietCell presents
around an address, such as a dialog label or an error message, is translated.

#### Scenario: Vietnamese interface keeps A1 notation

- **WHEN** the interface language is Vietnamese and a reference is displayed
- **THEN** the reference reads `A1`, not a translated form, so the same text is valid in a file
  opened in any locale

#### Scenario: Out-of-bounds message is translated

- **WHEN** an address fails to parse because it is out of bounds and the interface language is
  Vietnamese
- **THEN** the message shown to the user is in Vietnamese while the address it quotes is
  unchanged
