# Spec Delta

## Purpose

Lets a workbook point at something — a web page, a file, another sheet — and lets a user put a
character or a piece of display text on a sheet that the keyboard and the cell grid cannot produce.

## ADDED Requirements

### Requirement: A hyperlink is stored separately from the text it shows

A cell or an object MAY carry one hyperlink, stored as a target and an optional display text. The
cell's value SHALL remain its own content, so removing the link leaves the text, and changing the
text leaves the link.

#### Scenario: Link and text are independent

- **WHEN** a cell with a hyperlink has its text edited
- **THEN** the link is unchanged and still points at the same target

#### Scenario: Removing the link keeps the text

- **WHEN** the hyperlink is removed
- **THEN** the cell keeps its text and loses only the link

#### Scenario: A link survives a round trip

- **WHEN** a workbook with cell and object hyperlinks is saved and reopened
- **THEN** every target and display text is unchanged

### Requirement: Targets are of a declared set, and anything else is refused

A hyperlink target SHALL be one of: a web address with a permitted scheme, a file path, a location
inside this workbook, or an email address. A target with any other scheme SHALL be refused on entry
and reported as unsupported when read from a file.

#### Scenario: An unsupported scheme is refused on entry

- **WHEN** a user enters a hyperlink whose target uses a scheme outside the permitted set
- **THEN** the command fails naming the scheme, and the cell is unchanged

#### Scenario: A file's unsupported target is reported, not stored as usable

- **WHEN** a workbook is opened containing such a target
- **THEN** the open result reports it with its cell, and the link is marked unsupported rather than
  offered for opening

#### Scenario: An internal target resolves to a location

- **WHEN** a hyperlink targets a defined name or a sheet and cell in this workbook
- **THEN** activating it moves the selection there without leaving the application

### Requirement: Nothing is opened without the user seeing where it goes

Activating an external hyperlink SHALL show the resolved target and require a confirmation before
anything is handed to the operating system, unless the user has chosen to trust that target's host
for the session. VietCell SHALL NOT open a target automatically on open, on recalculation, or as a
side effect of any command.

#### Scenario: The target is shown before it opens

- **WHEN** a user activates an external hyperlink
- **THEN** the resolved target is shown and nothing is handed to the operating system until
  confirmed

#### Scenario: Display text cannot disguise the target

- **WHEN** a hyperlink's display text looks like a different address from its target
- **THEN** the confirmation shows the real resolved target, not the display text

#### Scenario: Nothing opens on its own

- **WHEN** a workbook containing hyperlinks is opened, recalculated and saved
- **THEN** no target is contacted or opened

#### Scenario: Automation never opens a target

- **WHEN** an automation client reads a cell with a hyperlink
- **THEN** it receives the target as data and nothing is opened

### Requirement: A hyperlink is keyboard reachable and announced

A hyperlinked cell or object SHALL be activatable from the keyboard, SHALL expose its role as a link
with its target, and SHALL be distinguishable by more than colour.

#### Scenario: Keyboard activation works

- **WHEN** a hyperlinked cell is the active cell and the activation binding is used
- **THEN** the confirmation appears, reachable and completable by keyboard

#### Scenario: The link is not colour alone

- **WHEN** a hyperlinked cell is drawn
- **THEN** it carries an underline or another non-colour signal, and meets the text contrast
  requirement

#### Scenario: Assistive technology reports the target

- **WHEN** assistive technology inspects the cell
- **THEN** it reports the link role and the target

### Requirement: Character insertion puts a character into content without changing anything else

A command SHALL insert a chosen character at the editing caret or into a cell's text, from a
browsable set with search by name. It SHALL insert exactly one character sequence, SHALL NOT change
the cell's format, and SHALL be undoable with the edit it is part of.

#### Scenario: The character lands at the caret

- **WHEN** a character is inserted while editing a cell
- **THEN** it appears at the caret and the rest of the text is unchanged

#### Scenario: Search finds a character by name

- **WHEN** the user searches the set by name with the interface language set to Vietnamese
- **THEN** matching characters are listed with their translated names

#### Scenario: Insertion does not alter formatting

- **WHEN** a character is inserted into a formatted cell
- **THEN** the cell's format is unchanged

#### Scenario: A character the font cannot draw is reported

- **WHEN** an inserted character has no glyph in the cell's font
- **THEN** the substitution is reported as the font requirement already requires, rather than
  drawing a missing-glyph box silently

### Requirement: A decorative text object is an object, not cell content

Display text placed on a sheet for appearance SHALL be an object following every visual-object rule
— anchoring, geometry, z-order, grouping, alternative text, structural adjustment — and SHALL NOT
participate in formulas, sorting or the used range as content.

#### Scenario: It behaves as an object

- **WHEN** rows above a decorative text object are inserted
- **THEN** it moves by its anchoring rule like any other object

#### Scenario: It is not cell content

- **WHEN** a formula references the cells the object sits over
- **THEN** it reads those cells' own values, unaffected by the object

#### Scenario: It needs alternative text

- **WHEN** the accessibility check runs
- **THEN** a decorative text object without alternative text is listed, since its appearance carries
  words a reader needs

#### Scenario: Its text wraps or reports overflow

- **WHEN** Vietnamese text longer than the object's width is placed in it
- **THEN** it wraps with tone marks intact, or the overflow is reported, never silently clipped

### Requirement: Rich content operations are commands available headless and bounded

Adding, editing, removing and listing hyperlinks, inserting characters, and managing decorative text
objects SHALL each be registered commands with headless paths, with documented limits on hyperlink
count per sheet and target length.

#### Scenario: Listing hyperlinks from automation

- **WHEN** an automation client lists a sheet's hyperlinks
- **THEN** each is reported with its cell or object, its target and its display text

#### Scenario: Limits are named

- **WHEN** a hyperlink count or target length would exceed the documented limit
- **THEN** the command fails naming the limit
