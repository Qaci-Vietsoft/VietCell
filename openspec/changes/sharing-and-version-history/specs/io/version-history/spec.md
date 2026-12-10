# Spec Delta

## Purpose

Keeps dated copies of a workbook as it is saved, so a change made last week can be found, compared
and recovered after undo is long gone.

## ADDED Requirements

### Requirement: A version is recorded on save, with a documented trigger

VietCell SHALL record a version of a workbook when it is saved, subject to a documented minimum
interval between versions so a burst of saves does not produce a burst of copies. Recording SHALL
NOT delay the save it accompanies beyond the documented budget, and a failed recording SHALL NOT
fail the save.

#### Scenario: Saving records a version

- **WHEN** a workbook is saved after edits
- **THEN** a version is recorded, dated, and listed in the version list

#### Scenario: Rapid saves do not multiply versions

- **WHEN** a workbook is saved three times within the documented minimum interval
- **THEN** one version covers them, dated at the latest save

#### Scenario: A failed recording does not lose the save

- **WHEN** the version store cannot be written
- **THEN** the save succeeds, and the result reports that the version was not recorded

#### Scenario: An unchanged save records nothing

- **WHEN** a workbook with no changes is saved
- **THEN** no new version is recorded

### Requirement: The version store's location, bound and lifetime are documented

Versions SHALL be stored in a documented location beside the workbook or in the per-user application
data area, SHALL be bounded by a documented count and total size with the oldest discarded first,
and the user SHALL be able to see how much space they occupy and clear them.

#### Scenario: Space used is reportable

- **WHEN** the user opens the version list
- **THEN** the count and the total space the versions occupy are shown

#### Scenario: The oldest are discarded at the bound

- **WHEN** the documented count or size bound is reached
- **THEN** the oldest unnamed version is discarded and the newest is kept

#### Scenario: Clearing is explicit and complete

- **WHEN** the user clears a workbook's versions
- **THEN** they are removed, the space is reported as freed, and the action is confirmed first

#### Scenario: The location is documented and inside permitted roots

- **WHEN** an automated interface records a version
- **THEN** it is written inside a configured write root, consistent with the sandbox requirement

### Requirement: A version can be named, and a named version is not auto-discarded

The user SHALL be able to give a version a name and a note. A named version SHALL be exempt from
automatic discarding, and SHALL be removable only by an explicit action.

#### Scenario: Naming protects a version

- **WHEN** a version is named and the retention bound is later reached
- **THEN** the named version is kept and an unnamed one is discarded instead

#### Scenario: Removing a named version is explicit

- **WHEN** the user removes a named version
- **THEN** it is confirmed first and reported afterwards

#### Scenario: Names and notes round-trip

- **WHEN** the version list is reopened in a later session
- **THEN** each name and note is unchanged

### Requirement: Two versions can be compared, and the comparison is located

A command SHALL report what differs between two versions of a workbook: sheets added, removed or
renamed, and cells whose value, formula or format differs, each with its sheet and reference. The
comparison SHALL be bounded and SHALL state when it was truncated.

#### Scenario: Cell differences are located

- **WHEN** two versions differing in three cells are compared
- **THEN** each difference is reported with its sheet, reference, and the two values

#### Scenario: Structural differences are named

- **WHEN** a sheet was renamed between the versions
- **THEN** the comparison reports the rename rather than reporting every cell as moved

#### Scenario: A large comparison is truncated honestly

- **WHEN** the differences exceed the documented bound
- **THEN** the report returns what it completed and states that it was truncated

#### Scenario: Comparing changes nothing

- **WHEN** a comparison runs
- **THEN** neither version and no open document is modified

### Requirement: Restoring opens a new document, never overwrites in place

Restoring a version SHALL open it as a new document marked as restored from that version, leaving
the current workbook and the version store untouched. Saving the restored document over the original
SHALL require the ordinary save confirmation.

#### Scenario: Restore does not overwrite

- **WHEN** a version is restored
- **THEN** a new document opens, the current workbook on disk is unchanged, and the version store is
  unchanged

#### Scenario: The restored document says what it is

- **WHEN** the restored document is open
- **THEN** the interface states which version and date it came from

#### Scenario: Saving over the original is a normal, confirmed save

- **WHEN** the user saves the restored document to the original path
- **THEN** the ordinary overwrite confirmation applies and a new version of that save is recorded

### Requirement: Moving or copying the workbook has stated consequences

VietCell SHALL document what happens to a workbook's versions when the file is moved, renamed,
copied or sent to someone else, and SHALL state it in the interface when the connection is lost
rather than appearing to still have the history.

#### Scenario: A moved file reports its history state

- **WHEN** a workbook whose versions are stored by path is moved and reopened
- **THEN** the interface states whether its history was found, and does not show an empty list as
  though no versions had ever existed

#### Scenario: A received file has no sender's history

- **WHEN** a workbook is received from someone else and opened
- **THEN** no versions are shown and the interface states that history is local to the machine that
  made it

### Requirement: Version operations are commands available headless and bounded

Listing, naming, comparing, restoring and clearing versions SHALL each be a registered command with
a headless path, and each SHALL respect the documented bounds, reporting the limit when reached.

#### Scenario: Listing from automation

- **WHEN** an automation client lists a workbook's versions
- **THEN** each is reported with its date, name, note and size

#### Scenario: Restoring from automation yields a document, not an overwrite

- **WHEN** an automation client restores a version
- **THEN** it receives a new document and the original file is untouched

#### Scenario: Comparison is available as data

- **WHEN** an automation client compares two versions
- **THEN** it receives the located differences as structured data with any truncation stated
