# Spec Delta

## Purpose

Lets a protected sheet keep specific ranges open for editing — the block each department fills in a
shared budget — without unprotecting the whole sheet.

## ADDED Requirements

### Requirement: A protected sheet may declare ranges that stay editable

A sheet SHALL hold a set of named editable ranges, each covering one or more areas. While the sheet
is protected, a cell inside an editable range SHALL be editable even if its locked flag is set, and
every other cell SHALL follow the ordinary protection rules.

#### Scenario: An editable range accepts an edit on a protected sheet

- **WHEN** a sheet is protected and a cell inside a declared editable range is edited
- **THEN** the edit succeeds

#### Scenario: Outside the range, protection still refuses

- **WHEN** a cell outside every editable range is edited on the same sheet
- **THEN** the edit is refused with the protection reason

#### Scenario: Unprotecting makes the declaration inert

- **WHEN** the sheet is unprotected
- **THEN** every cell is editable and the declarations remain stored for when protection returns

#### Scenario: Ranges are named and listable

- **WHEN** the editable ranges are listed
- **THEN** each is reported with its name and its areas

### Requirement: A range may be gated by a passphrase, framed honestly

An editable range MAY require a passphrase before its cells accept edits in a session. VietCell
SHALL state, where the passphrase is set and where it is requested, that this prevents accidental
edits and does not protect the file's contents from anyone holding the file.

#### Scenario: The passphrase gates editing for the session

- **WHEN** a gated range is edited and the correct passphrase is given
- **THEN** that range accepts edits for the rest of the session

#### Scenario: A wrong passphrase refuses without revealing content

- **WHEN** an incorrect passphrase is given
- **THEN** the edit is refused and nothing about the range's content or the passphrase is disclosed

#### Scenario: The framing is explicit

- **WHEN** a passphrase is set or requested
- **THEN** the interface states that it guards against accidents and is not security

#### Scenario: The passphrase is not recoverable from the file by VietCell's own tools

- **WHEN** a workbook with a gated range is inspected through VietCell's own commands
- **THEN** no command returns the passphrase, and the documentation states that the file format's
  own guarantees are not ours to make

### Requirement: Every write path honours editable ranges

Typed entry, paste, fill, sort, structural edits, scripts and the agent interface SHALL all consult
editable ranges through the same write check as protection. A path that would bypass it SHALL fail
the boundary check.

#### Scenario: Paste respects the ranges

- **WHEN** a paste covers both an editable range and protected cells on a protected sheet
- **THEN** the result is a partial outcome naming the cells that were not written

#### Scenario: Automation is refused the same way

- **WHEN** an automation client writes outside an editable range on a protected sheet
- **THEN** the command fails with the same protection reason the interface gives

#### Scenario: A script cannot bypass the check

- **WHEN** a replayed script attempts such a write
- **THEN** it is refused and the replay reports the failed entry

### Requirement: Editable ranges follow structural edits and round-trip

Inserting and deleting rows and columns SHALL adjust an editable range's areas; a range whose areas
are entirely deleted SHALL be reported as broken rather than silently removed. The declarations SHALL
survive a save and reopen.

#### Scenario: Insert grows the range

- **WHEN** a row is inserted inside an editable range's area
- **THEN** the area grows to include it

#### Scenario: A fully deleted range is reported broken

- **WHEN** every row of a range's only area is deleted
- **THEN** the range remains, is reported as broken, and is visible in the list for the author to fix

#### Scenario: Declarations survive a round trip

- **WHEN** a workbook with gated and ungated editable ranges is saved and reopened
- **THEN** every range, its areas and whether it is gated are unchanged

#### Scenario: Editable ranges are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** editable ranges are among the range-holding subsystems it asserts are visited

### Requirement: The user can see which cells they may edit

The interface SHALL be able to indicate the cells the current session may edit on a protected sheet,
by more than colour, and SHALL expose that state to assistive technology per cell.

#### Scenario: Editable cells are distinguishable

- **WHEN** the indication is turned on for a protected sheet with editable ranges
- **THEN** editable cells carry a non-colour signal meeting the glyph contrast requirement

#### Scenario: Editability is announced

- **WHEN** the active cell moves between a protected and an editable cell
- **THEN** assistive technology reports whether the cell is editable

#### Scenario: A refused edit explains itself

- **WHEN** a user types into a protected cell
- **THEN** the refusal names the protection and, where ranges exist, says that other ranges are
  editable

### Requirement: Range permission operations are commands available headless and bounded

Declaring, renaming, editing, gating, removing and listing editable ranges SHALL each be a
registered command with a headless path, with a documented maximum number of ranges per sheet
reported when exceeded.

#### Scenario: Declaring from automation

- **WHEN** an automation client declares an editable range on a protected sheet
- **THEN** the range exists and writes inside it succeed while writes outside are refused

#### Scenario: Listing reports gating without the passphrase

- **WHEN** an automation client lists editable ranges
- **THEN** each is reported with its name, areas and whether it is gated, and no passphrase is
  returned

#### Scenario: The count limit is named

- **WHEN** declaring a range would exceed the documented maximum
- **THEN** the command fails naming the limit
