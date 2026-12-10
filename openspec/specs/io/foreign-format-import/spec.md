# io/foreign-format-import Specification

## Purpose

Opens the other spreadsheet formats people still send — the binary package format, the open
document format and the older binary format — as data, so a user is not blocked by a file their
colleague's tool produced, while being honest about what did not come across.

## Requirements

### Requirement: Foreign formats are imports, not round-trip formats

Each foreign format SHALL be readable. VietCell SHALL NOT claim to write it unless a change
implements writing, and a workbook opened from one SHALL be presented as needing a save in
VietCell's own format.

#### Scenario: Opening marks the document for conversion

- **WHEN** a file in a read-only foreign format is opened
- **THEN** the document is presented as requiring a save in the supported format, and a plain save
  offers that format rather than overwriting the original

#### Scenario: Writing an unimplemented format is refused

- **WHEN** a save is requested in a format VietCell can only read
- **THEN** the command fails saying that format cannot be written, in the interface language

### Requirement: Import carries data, structure and formatting where it can

Importing SHALL carry cell values, formulas where the format expresses them, sheet structure,
number formats, and cell formatting as far as the format and the model allow. Anything not
carried SHALL be reported with its location.

#### Scenario: Values and formulas arrive

- **WHEN** a workbook with formulas is imported from a foreign format
- **THEN** the formulas arrive as formulas and recalculate to the same values

#### Scenario: Unsupported element is located

- **WHEN** the file contains an element the import cannot carry
- **THEN** the result names the element and its sheet and location

#### Scenario: Vietnamese text survives the import

- **WHEN** a foreign-format file containing Vietnamese text is imported
- **THEN** the text arrives with correct diacritics, whatever internal encoding the format used

### Requirement: Each import states its coverage in documentation and at run time

For each foreign format, VietCell SHALL document what it reads and what it does not, and the
import result SHALL be consistent with that documentation. A format SHALL NOT be listed as
supported on the strength of opening the file without error.

#### Scenario: Documentation and behaviour agree

- **WHEN** the documented coverage for a format is compared against the import's reported
  capabilities
- **THEN** a test asserts they match

#### Scenario: Partial import is reported as partial

- **WHEN** an import carries the data but not the charts
- **THEN** the result is a partial outcome naming the charts, not a success

### Requirement: An unreadable region does not abort the whole import

When one sheet, one part or one record cannot be read, the import SHALL carry what it can, report
the unreadable region with its location, and leave the affected cells empty rather than failing
the whole file.

#### Scenario: One corrupt sheet does not lose the others

- **WHEN** a file's third sheet is unreadable
- **THEN** the other sheets import, the third is reported as unreadable, and the document opens

#### Scenario: Unreadable cells are empty and flagged

- **WHEN** a region of cells cannot be decoded
- **THEN** those cells are blank, the result names the region, and the interface shows the warning

### Requirement: Legacy text inside binary formats is decoded by its declared code page

A binary format that stores text in a code page SHALL have that code page honoured, including the
Vietnamese code page, and the import SHALL report the code page it used. An undeclared or
implausible code page SHALL be reported and overridable.

#### Scenario: Declared Vietnamese code page is used

- **WHEN** an older binary file declares the Vietnamese code page
- **THEN** its text decodes with correct diacritics and the code page is reported

#### Scenario: Implausible code page is reported

- **WHEN** the declared code page produces text that fails validation
- **THEN** the import reports the suspicion and offers an override rather than importing mojibake
  silently

### Requirement: Foreign-format parsing is bounded, hostile-input safe and never panics

Each importer SHALL impose documented limits on record count, record size, nesting and total
allocated memory, SHALL reject a file exceeding one with an error naming the limit, and SHALL
never panic, hang or over-allocate on any input.

#### Scenario: Malformed record stream is refused cleanly

- **WHEN** a binary file's record stream is truncated mid-record
- **THEN** the import reports the truncation with its offset and the session is unaffected

#### Scenario: Hostile foreign corpus is safe

- **WHEN** the hostile corpus for each foreign format is imported — cyclic references,
  self-referential records, absurd dimensions, negative lengths
- **THEN** each returns an error or imports with located warnings, and none panics or hangs

#### Scenario: Memory stays bounded on a hostile file

- **WHEN** a file declares dimensions far larger than its content
- **THEN** allocation follows the content, not the declaration, and the documented memory limit is
  not exceeded

### Requirement: Format support is discoverable

VietCell SHALL report, through the command line and the agent interface, which formats it can
read and which it can write, so a caller can decide before attempting an operation.

#### Scenario: Listing supported formats

- **WHEN** a client asks which formats are supported
- **THEN** it receives the read list and the write list separately

#### Scenario: Attempting an unsupported write is consistent with the listing

- **WHEN** a client attempts a write in a format absent from the write list
- **THEN** the failure matches what the listing implied
