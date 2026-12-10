# io/delimited-text Specification

## Purpose

Imports and exports comma- and tab-separated text, including the legacy Vietnamese encodings that
a decade of exports from older systems still use, so a user does not meet mojibake where their own
language should be.

## Requirements

### Requirement: Encoding is detected, reported and overridable

Importing delimited text SHALL detect the encoding, report which encoding it used, and let the
user choose a different one before committing the import. Detection SHALL cover UTF-8 with and
without a byte-order mark, UTF-16 with either byte order, the Windows Vietnamese code page, and
the legacy Vietnamese encodings still common in exported data.

#### Scenario: Byte-order mark is honoured and not imported

- **WHEN** a UTF-8 file beginning with a byte-order mark is imported
- **THEN** the encoding is reported as UTF-8 and the mark does not appear in the first cell

#### Scenario: Legacy Vietnamese encoding is detected

- **WHEN** a file written in a legacy Vietnamese encoding is imported
- **THEN** the Vietnamese text appears with correct diacritics and the detected encoding is
  reported

#### Scenario: User overrides a wrong guess

- **WHEN** detection is wrong and the user selects another encoding in the import preview
- **THEN** the preview re-decodes immediately and the import uses the chosen encoding

#### Scenario: Undecodable bytes are located, not silently replaced

- **WHEN** bytes cannot be decoded in the chosen encoding
- **THEN** the import reports their row and column and substitutes a replacement character, rather
  than failing silently or appearing clean

### Requirement: The delimiter and quoting rules are explicit

Import SHALL accept a chosen delimiter, SHALL detect a likely one to offer, and SHALL honour
quoting: a quoted field may contain the delimiter, a newline and doubled quotes. Export SHALL
quote a field whenever it contains the delimiter, a quote or a line break.

#### Scenario: Quoted field containing the delimiter

- **WHEN** a quoted field contains the delimiter character
- **THEN** it imports as one cell containing that character

#### Scenario: Quoted field containing a newline

- **WHEN** a quoted field spans two lines
- **THEN** it imports as one cell containing a line break

#### Scenario: Export quotes when it must

- **WHEN** a cell containing a comma, a quote and a line break is exported as comma-separated text
- **THEN** the field is quoted and its inner quote is doubled, and reimporting yields the original
  text

#### Scenario: Semicolon-delimited export under vi-VN

- **WHEN** a vi-VN user exports delimited text with the locale list separator
- **THEN** fields are separated by semicolons and the export result states the delimiter used

### Requirement: Columns are typed on import with a preview and per-column control

Import SHALL offer a preview in which each column's treatment can be set to text, number, date
with an order, or skipped, using the active locale's conventions by default. A column set to text
SHALL preserve leading zeros and long digit strings exactly.

#### Scenario: Leading zeros are preserved as text

- **WHEN** a column of Vietnamese phone numbers with leading zeros is set to text
- **THEN** every value keeps its leading zero and none is converted to a number

#### Scenario: Long digit strings are not rounded

- **WHEN** a column of nineteen-digit identifiers is set to text
- **THEN** each value is stored exactly, with no loss of digits

#### Scenario: Dates import in the chosen order

- **WHEN** a date column is set to day-month-year
- **THEN** ambiguous values are read in that order, regardless of the active locale

#### Scenario: Default typing follows the locale

- **WHEN** the preview opens under vi-VN with no per-column choices made
- **THEN** numbers are read with comma decimals and dates in day-month-year order

### Requirement: Import does not evaluate anything it reads

A field beginning with a character that would start a formula SHALL be imported as text unless the
user explicitly asks for formula interpretation. VietCell SHALL NOT evaluate imported content, and
SHALL NOT follow any address or command a field contains.

#### Scenario: Formula-looking field stays text by default

- **WHEN** a field begins with an equals sign
- **THEN** it is imported as text and nothing is evaluated

#### Scenario: Explicit formula interpretation is opt-in and reported

- **WHEN** the user enables formula interpretation in the preview
- **THEN** such fields are parsed as formulas and the import result states that interpretation was
  enabled

#### Scenario: Command-like content is inert

- **WHEN** an imported field contains text resembling a command or an external address
- **THEN** importing and displaying it causes no action

### Requirement: Export states what it cannot carry

Exporting delimited text loses formulas, formatting, charts, multiple sheets and annotations.
The export SHALL report exactly what was dropped and which sheet was written, and SHALL NOT
present itself as a full save.

#### Scenario: Export reports the losses

- **WHEN** a multi-sheet formatted workbook is exported as delimited text
- **THEN** the result names the sheet written and lists formulas, formatting and the other sheets
  as not carried

#### Scenario: Values, not formulas, are written

- **WHEN** a sheet of formulas is exported
- **THEN** the file contains the computed values under the cells' number formats, and the result
  says formulas were not carried

#### Scenario: Automation receives the same report

- **WHEN** an automation client exports the same workbook
- **THEN** its result carries the same list of what was dropped

### Requirement: Export encoding defaults to UTF-8 and is stated

Delimited export SHALL default to UTF-8, SHALL allow a byte-order mark to be included for tools
that need it, SHALL allow another encoding to be chosen, and SHALL state the encoding it used.
Characters the chosen encoding cannot represent SHALL be reported with their locations.

#### Scenario: Default export is UTF-8 and says so

- **WHEN** a workbook with Vietnamese text is exported with default settings
- **THEN** the file is UTF-8, the result states the encoding, and the text reimports unchanged

#### Scenario: Byte-order mark is available

- **WHEN** the user enables the byte-order mark for compatibility with another tool
- **THEN** the file begins with it and the result says so

#### Scenario: Unrepresentable characters are reported

- **WHEN** a legacy encoding is chosen that cannot represent some characters in the sheet
- **THEN** the export reports each affected cell rather than substituting silently

### Requirement: Delimited parsing is bounded and never panics

Import SHALL impose documented limits on line length, field length, field count per row and total
rows, and SHALL report an error naming the limit. No input SHALL cause a panic, an unbounded
allocation or a hang.

#### Scenario: Enormous single line is refused

- **WHEN** a file contains one line longer than the documented limit
- **THEN** the import fails naming the limit and no document is left half-built

#### Scenario: Hostile corpus is safe

- **WHEN** the hostile delimited corpus is imported — unterminated quotes, mixed line endings,
  embedded NUL bytes, a million columns, lone high bytes
- **THEN** each returns an error or imports with located warnings, and none panics or hangs
