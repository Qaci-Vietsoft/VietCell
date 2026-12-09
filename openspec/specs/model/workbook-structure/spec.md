# model/workbook-structure Specification

## Purpose

Holds the sheets of a workbook, their order, names and visibility, and the row and column
attributes of each grid, so a user can organize a file into tabs and control what is shown and
what is protected.

## Requirements

### Requirement: A workbook holds ordered sheets with unique names

A workbook SHALL hold at least one sheet, in a user-visible order. A sheet name SHALL be unique
within its workbook, case-insensitively, SHALL be between 1 and 31 characters, and SHALL NOT
contain the characters reserved by the interchange formats. Vietnamese characters SHALL be
allowed in a sheet name.

#### Scenario: Vietnamese sheet name is accepted

- **WHEN** a sheet is renamed to a Vietnamese phrase within the length limit
- **THEN** the rename succeeds and the name is stored with its diacritics intact

#### Scenario: Duplicate name differing only in case is rejected

- **WHEN** a sheet is renamed to the name of another sheet differing only in letter case
- **THEN** the command fails with a message naming the conflict, in the interface language, and
  the sheet keeps its name

#### Scenario: Reserved character is rejected

- **WHEN** a sheet name containing a character the interchange formats reserve is submitted
- **THEN** the command fails naming the offending character

#### Scenario: Name length counts characters, not bytes

- **WHEN** a 31-character Vietnamese name whose UTF-8 encoding exceeds 31 bytes is submitted
- **THEN** it is accepted, because the limit is 31 characters

### Requirement: Sheet operations are commands with defined effects

Adding, renaming, reordering, copying, deleting, hiding and recolouring a sheet SHALL each be a
registered command. Deleting the last visible sheet SHALL be refused. Copying a sheet SHALL
duplicate its content, styles, names scoped to it, and its row and column attributes.

#### Scenario: Deleting the last visible sheet is refused

- **WHEN** a delete is requested for the only visible sheet
- **THEN** the command fails with a reason and the sheet remains

#### Scenario: Copy duplicates sheet-scoped content

- **WHEN** a sheet carrying sheet-scoped defined names and custom column widths is copied
- **THEN** the copy has its own equivalents, and editing the copy does not affect the original

#### Scenario: Delete is undoable

- **WHEN** a sheet with content is deleted and the user undoes
- **THEN** the sheet returns with its content, position, styles and attributes

### Requirement: Sheets have three visibility states

A sheet SHALL be visible, hidden, or very hidden. A hidden sheet SHALL be unhideable through the
interface; a very hidden sheet SHALL NOT appear in the unhide list and SHALL be changeable only
through a command. Formulas SHALL reference cells on hidden sheets normally.

#### Scenario: Hidden sheet is listed for unhiding

- **WHEN** the user opens the unhide list with one hidden and one very hidden sheet present
- **THEN** only the hidden sheet is listed

#### Scenario: Very hidden sheet is reachable by command

- **WHEN** an automation client sets a very hidden sheet to visible by command
- **THEN** it becomes visible

#### Scenario: Formulas see hidden sheets

- **WHEN** a formula references a range on a hidden sheet
- **THEN** it evaluates against that range's values as if the sheet were visible

### Requirement: Rows and columns carry attributes

Each row SHALL carry a height and a hidden flag; each column SHALL carry a width and a hidden
flag. A default height and width SHALL apply to rows and columns with no explicit value, so an
empty sheet costs nothing per row. Hiding SHALL be distinct from a zero size.

#### Scenario: Default size costs no storage

- **WHEN** a sheet with no custom sizes is inspected for memory
- **THEN** no per-row or per-column record exists, and every row reports the default height

#### Scenario: Hidden is not zero-height

- **WHEN** a row is hidden and another is set to the smallest allowed height
- **THEN** the hidden row reports as hidden with its height preserved, and the other reports as
  visible

#### Scenario: Autofit uses the rendered text

- **WHEN** a column is autofitted over cells containing Vietnamese text with tone marks
- **THEN** the resulting width accommodates the full rendered height and width of that text,
  including the marks

### Requirement: Rows and columns can be grouped into an outline

Rows and columns SHALL support nested outline groups with a collapse state and a summary-position
setting. Collapsing a group SHALL hide its members without changing their hidden flags, so
expanding restores exactly what was visible before.

#### Scenario: Collapse and expand round-trip

- **WHEN** a group containing an already-hidden row is collapsed and then expanded
- **THEN** that row is still hidden and the others are visible again

#### Scenario: Nesting depth is bounded and reported

- **WHEN** a group is created beyond the supported nesting depth
- **THEN** the command fails naming the limit

### Requirement: Panes can be frozen and split

A sheet SHALL support freezing rows above and columns left of a chosen cell, and splitting the
view into panes. The frozen and split state SHALL be stored per sheet and SHALL be independent
of the selection.

#### Scenario: Freezing holds headers in view

- **WHEN** panes are frozen below the header row and the user scrolls down
- **THEN** the header row stays in view

#### Scenario: Freeze state survives a round trip through the session

- **WHEN** the user switches sheets and returns
- **THEN** the freeze position is as it was

### Requirement: Protection restricts edits without providing security

Sheet protection SHALL restrict which actions are allowed on that sheet, honouring each cell's
locked and hidden-formula flags, and workbook protection SHALL restrict structural changes.
VietCell SHALL present protection as an accident-prevention feature and SHALL NOT describe it as
security, since the interchange formats do not make it one.

#### Scenario: Locked cell refuses an edit

- **WHEN** a sheet is protected and an edit targets a locked cell
- **THEN** the command fails with a reason naming the protection, in the interface language

#### Scenario: Unlocked cell is editable on a protected sheet

- **WHEN** a sheet is protected and an edit targets a cell marked unlocked
- **THEN** the edit succeeds

#### Scenario: Protection is not presented as security

- **WHEN** the user enables protection
- **THEN** the interface states that it prevents accidental changes and does not protect the
  file's contents from someone with the file

#### Scenario: Automation is subject to protection

- **WHEN** an automation client edits a locked cell on a protected sheet
- **THEN** the command fails the same way it does through the interface
