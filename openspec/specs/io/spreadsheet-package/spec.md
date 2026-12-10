# io/spreadsheet-package Specification

## Purpose

Reads and writes the packaged XML spreadsheet format that is the common currency of file
exchange, so a workbook VietCell saves opens correctly elsewhere and a workbook written elsewhere
opens here without losing what it carried.

## Requirements

### Requirement: Both conformance forms are read; one is written

VietCell SHALL read the format in both its transitional and strict conformance forms, and SHALL
write one documented form. The open result SHALL report which form a file used.

#### Scenario: Strict-form file opens

- **WHEN** a file written in the strict conformance form is opened
- **THEN** it opens with its content intact and the result reports the strict form

#### Scenario: Transitional-form file opens

- **WHEN** a file written in the transitional form is opened
- **THEN** it opens with its content intact and the result reports the transitional form

#### Scenario: Saved form is documented

- **WHEN** VietCell saves a workbook
- **THEN** the written form is the documented one, and the documentation states which

### Requirement: Everything the model carries round-trips

A workbook saved by VietCell and reopened SHALL be equivalent in every modelled property: cell
values and formulas, styles and number formats, sheet structure, row and column attributes,
frozen panes and outlines, defined names, tables, conditional formatting, validation,
annotations, protection flags, and the authoring locale.

#### Scenario: Round trip preserves the model

- **WHEN** a workbook exercising every modelled property is saved and reopened
- **THEN** a structural comparison reports no difference

#### Scenario: Vietnamese text and names survive

- **WHEN** a workbook with Vietnamese sheet names, defined names, table column labels and cell
  text is saved and reopened
- **THEN** every string is unchanged, including its diacritics

#### Scenario: Formulas are written in the interchange form

- **WHEN** a workbook whose formulas were entered under vi-VN is saved
- **THEN** the stored formulas use the interchange separators, so another application reads them
  correctly

#### Scenario: Two saves are byte-identical

- **WHEN** an unchanged workbook is saved twice
- **THEN** the two files are byte-identical

### Requirement: Parts VietCell does not model are preserved, not dropped

A part of the package that VietCell does not model SHALL be carried through a round trip
unchanged where the format allows, and the open result SHALL report which parts are being
preserved opaquely rather than understood.

#### Scenario: Unmodelled part survives a round trip

- **WHEN** a file containing a part VietCell does not model is opened and saved
- **THEN** that part is present in the output unchanged, and the open result named it as preserved

#### Scenario: Preservation that is impossible is reported as loss

- **WHEN** an edit makes an unmodelled part inconsistent with the workbook, so it cannot be
  preserved
- **THEN** the save result reports the loss, naming the part, rather than dropping it silently

#### Scenario: Macro content is preserved without execution

- **WHEN** a file containing macro code is opened and saved
- **THEN** the macro content is carried through, is not executed, and the open result reports its
  presence

### Requirement: What cannot be carried is reported, never silently lost

Opening a file SHALL report every element VietCell could not read or model, naming the sheet and
cell or object where possible. Saving SHALL report every element it could not write. Neither
SHALL be presented as plain success.

#### Scenario: Unsupported feature is named on open

- **WHEN** a file uses a feature VietCell does not implement
- **THEN** the open result lists it with its location, and the interface shows the list

#### Scenario: Automation receives the warnings

- **WHEN** an automation client opens the same file
- **THEN** its result carries the same warning list

#### Scenario: A lossy save warns before overwriting

- **WHEN** saving would lose content that the open result flagged
- **THEN** the user is warned and must confirm, and an automation save reports the loss in its
  result

### Requirement: Reading is lenient; writing is conformant

The reader SHALL accept files that deviate from the specification where the deviation is
unambiguous, reporting each deviation as a warning. The writer SHALL produce output that
conforms, and SHALL NOT reproduce a deviation it read.

#### Scenario: A common deviation is accepted with a warning

- **WHEN** a file written by another application deviates from the specification in a way whose
  intent is unambiguous
- **THEN** it opens, and the deviation is reported as a warning

#### Scenario: An ambiguous deviation is refused

- **WHEN** a deviation could mean two different things
- **THEN** the affected content is reported as unreadable rather than guessed

#### Scenario: Output conforms regardless of input

- **WHEN** a file containing a deviation is opened and saved
- **THEN** the output conforms, and a validator reports no violation

### Requirement: Reading operates on bytes with no filesystem assumption

The reader and writer SHALL work on byte slices and streams, with no dependency on a filesystem
or a platform path API, so the same code serves the desktop, the command line and the browser
build.

#### Scenario: The browser build opens a file

- **WHEN** a workbook is opened in the browser build from bytes the user supplied
- **THEN** it opens exactly as in the desktop build, with the same warnings

#### Scenario: No filesystem access from the format crate

- **WHEN** the layer check inspects the format crate's dependencies
- **THEN** it reports no filesystem or path-API dependency

### Requirement: Reading is bounded, hostile-input safe and never panics

The reader SHALL impose documented limits on package entry count, uncompressed size, compression
ratio, XML nesting depth and entity expansion, and SHALL reject a file exceeding one with an error
naming the limit. No file SHALL cause a panic, an unbounded allocation, or an infinite loop.

#### Scenario: Compression bomb is refused

- **WHEN** a package whose uncompressed size vastly exceeds its compressed size is opened
- **THEN** it is refused with an error naming the ratio limit, and memory use stays bounded

#### Scenario: Entity expansion is refused

- **WHEN** a part declares recursively expanding entities
- **THEN** the read fails naming the expansion limit

#### Scenario: Hostile corpus is safe

- **WHEN** the hostile-file corpus is opened — truncated packages, cyclic relationships,
  mislabelled parts, enormous attribute values, deeply nested XML
- **THEN** each returns an error or opens with warnings, and none panics or hangs

#### Scenario: A rejected file leaves the session usable

- **WHEN** a file is refused for exceeding a limit
- **THEN** no document is opened, the session is unaffected, and the message names the limit

### Requirement: Encrypted files are identified and refused honestly

A password-protected or encrypted file SHALL be identified as such and refused with a message
saying VietCell cannot open it yet. It SHALL NOT be reported as corrupt, and VietCell SHALL NOT
attempt to circumvent the protection.

#### Scenario: Encrypted file is named as encrypted

- **WHEN** an encrypted workbook is opened
- **THEN** the result says the file is password-protected and unsupported, in the interface
  language

#### Scenario: It is not misreported as corrupt

- **WHEN** the same file is opened through the command line
- **THEN** the exit status and message identify it as unsupported encryption, distinct from a
  corrupt file
