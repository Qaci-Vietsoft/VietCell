# Spec Delta

## Purpose

Covers handing a workbook to someone else: sending a copy with the losses stated, opening or
recommending read-only, and naming a colleague in a comment — without pretending VietCell can
deliver, notify or synchronize anything.

## ADDED Requirements

### Requirement: Sending a copy states what the copy will and will not carry

A command SHALL produce a copy of the workbook for sending, in a chosen supported format, and SHALL
report before producing it what the copy loses relative to the current document — unsupported
elements for that format, local-only state such as versions and personal views, and any content the
user chose to keep local.

#### Scenario: Losses are stated before the copy is made

- **WHEN** a copy is requested in a format that cannot carry some content
- **THEN** the losses are listed with their locations and the copy is produced only on confirmation

#### Scenario: Local-only state is named as not travelling

- **WHEN** the workbook has versions and a personal filter view
- **THEN** the report states that neither travels with the copy

#### Scenario: The copy is a file, not a transmission

- **WHEN** the copy is produced
- **THEN** it is written to a location the user chose and nothing is sent anywhere by VietCell

#### Scenario: Automation receives the same report

- **WHEN** an automation client produces a copy
- **THEN** its result carries the same list of what was not carried

### Requirement: A workbook can be opened read-only, and read-only can be recommended

A workbook SHALL be openable read-only on request, in which state every command that changes the
document is refused with that reason. A workbook MAY carry a stored recommendation that it be opened
read-only, which VietCell SHALL honour by offering read-only first while still allowing an editable
open.

#### Scenario: Read-only refuses edits with a clear reason

- **WHEN** a workbook is opened read-only and an edit is attempted
- **THEN** the command fails naming the read-only state, and the document is unchanged

#### Scenario: A recommendation is offered, not enforced

- **WHEN** a workbook carrying the recommendation is opened
- **THEN** read-only is offered first and the user may still open it editable

#### Scenario: Read-only is visible at all times

- **WHEN** a document is open read-only
- **THEN** the interface indicates it continuously, not only at the moment of refusal

#### Scenario: Saving a read-only document goes elsewhere

- **WHEN** the user saves a read-only document
- **THEN** the save defaults to a new file and overwriting the original requires an explicit
  confirmation

#### Scenario: The recommendation is not security

- **WHEN** the recommendation is set
- **THEN** the interface states that it is a request to the reader, not a restriction

### Requirement: A mention names a person as text and contacts nobody

A comment MAY contain a mention of a person, stored as text with an optional recorded display name.
VietCell SHALL NOT send a message, look up a directory, resolve an address, or contact anything
because a mention exists.

#### Scenario: A mention is stored as text

- **WHEN** a comment containing a mention is added, saved and reopened
- **THEN** the mention text is unchanged

#### Scenario: Nothing is contacted

- **WHEN** a workbook containing mentions is opened, recalculated and saved
- **THEN** no outbound request is made, which the network-observing test asserts

#### Scenario: Mentions are findable

- **WHEN** the user searches comments for a mention
- **THEN** every comment naming that person is listed with its cell

#### Scenario: The limit is stated

- **WHEN** a mention is inserted
- **THEN** the interface states that nobody is notified

### Requirement: Shared-workbook hazards are reported, not silently handled

When a workbook is opened from a location another person may also be using, VietCell SHALL report
what it can detect — the file being locked, changing on disk while open, or carrying a
recommendation — and SHALL NOT attempt to merge, synchronize or resolve concurrent edits.

#### Scenario: A file locked by another application is reported

- **WHEN** a workbook is already in use
- **THEN** the result says so and offers a read-only open, consistent with the existing
  detection requirement

#### Scenario: A file changing on disk while open is reported

- **WHEN** the file on disk changes while the document is open
- **THEN** the user is told, and may reload or keep editing, with the consequence of each stated

#### Scenario: No merge is attempted

- **WHEN** both the open document and the file on disk have changed
- **THEN** VietCell states that it cannot merge them and offers to save to a new file, rather than
  combining them

#### Scenario: Concurrent editing is named as unsupported

- **WHEN** the documentation or the interface describes sharing
- **THEN** it states that several people editing one workbook at the same time is not supported

### Requirement: Sharing operations are commands available headless

Producing a copy, opening read-only, setting the read-only recommendation, and listing mentions
SHALL each be a registered command with a headless path, and each SHALL report its outcome as the
interface does.

#### Scenario: Producing a copy headless

- **WHEN** an automation client produces a copy in a named format to a path inside a write root
- **THEN** the file is written and the losses are reported

#### Scenario: Read-only open from the command line

- **WHEN** a workbook is opened read-only from the command line and an edit command is issued
- **THEN** the command fails naming the read-only state with its documented exit code

#### Scenario: A copy outside the write roots is refused

- **WHEN** an automated interface is asked to write a copy outside the configured write roots
- **THEN** it is refused with the containment error
