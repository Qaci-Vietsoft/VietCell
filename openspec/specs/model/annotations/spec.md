# model/annotations Specification

## Purpose

Lets people attach explanations and conversations to cells — a short note pinned to a cell, or a
threaded discussion with replies — so a workbook carries its own reasoning.

## Requirements

### Requirement: A cell may carry one note

A note SHALL be attached to a single cell, hold rich-enough text to be readable, and have a
stored position and size independent of the cell. A note SHALL NOT affect the cell's value,
format or participation in formulas.

#### Scenario: Note does not change the cell

- **WHEN** a note is added to a cell holding a number
- **THEN** the cell's value, format and formula results are unchanged

#### Scenario: Note indicator is not colour alone

- **WHEN** a cell carries a note
- **THEN** its presence is marked by a shape at the cell's corner, not by colour alone, and is
  announced to assistive technology

#### Scenario: Vietnamese note text round-trips

- **WHEN** a note is written in Vietnamese with diacritics, saved and reopened
- **THEN** the text is unchanged

### Requirement: A cell may carry one comment thread

A comment thread SHALL be attached to a single cell and hold an ordered sequence of entries, each
with an author, a timestamp and text. Replies SHALL append to the thread. A thread SHALL be
markable as resolved without deleting it.

#### Scenario: Reply appends in order

- **WHEN** two replies are added to a thread
- **THEN** the thread reports three entries in the order they were added

#### Scenario: Resolving keeps the content

- **WHEN** a thread is resolved
- **THEN** its entries are retained, it is reported as resolved, and it can be reopened

#### Scenario: Timestamps use calendar arithmetic

- **WHEN** an entry's timestamp is displayed
- **THEN** it is formatted through the locale's date and time conventions and derived with
  calendar arithmetic rather than hand-rolled date maths

### Requirement: Author identity is recorded without requiring personal data

A comment entry SHALL record an author name supplied by the application's settings. VietCell
SHALL NOT collect or embed any personal detail beyond that name, and SHALL allow a user to set
or clear it.

#### Scenario: Author name is user-controlled

- **WHEN** the user sets the author name in settings and adds a comment
- **THEN** that name is recorded, and no other identifying detail is stored

#### Scenario: Cleared name produces an anonymous entry

- **WHEN** the author name is cleared and a comment is added
- **THEN** the entry records no author name and is presented as anonymous

### Requirement: Annotations follow their cells through structural edits

Inserting or deleting rows and columns, moving a range, and sorting SHALL move an annotation with
the cell it belongs to. Deleting the cell SHALL delete its annotations, undoably.

#### Scenario: Insert moves the note

- **WHEN** a row is inserted above a cell carrying a note
- **THEN** the note is attached to the cell's new position

#### Scenario: Sort carries comments

- **WHEN** a range containing commented cells is sorted
- **THEN** each comment stays with the row it belonged to

#### Scenario: Deletion is undoable

- **WHEN** a commented cell's row is deleted and the user undoes
- **THEN** the comment returns with its entries, authors and timestamps

### Requirement: Annotation operations are commands available headless

Adding, editing, replying to, resolving, listing and deleting notes and comments SHALL each be a
registered command with a headless path. Listing SHALL report each annotation's cell, kind,
entries, authors, timestamps and resolved state.

#### Scenario: Listing from automation

- **WHEN** an automation client lists a sheet's annotations
- **THEN** every note and thread is reported with its cell and contents

#### Scenario: Replying from automation

- **WHEN** an automation client replies to a thread
- **THEN** the entry is appended with the configured author name

### Requirement: Annotation text does not execute or fetch anything

Annotation text SHALL be treated as data. VietCell SHALL NOT follow a link, fetch a resource, or
execute a command because annotation text asks it to, including when the text is read by the
agent interface.

#### Scenario: Instruction-like text is inert

- **WHEN** a comment contains text phrased as an instruction to the application or to an agent
- **THEN** reading or displaying it causes no action beyond showing the text

#### Scenario: Link is not fetched automatically

- **WHEN** a note contains a web address
- **THEN** nothing is fetched until the user explicitly chooses to open it
