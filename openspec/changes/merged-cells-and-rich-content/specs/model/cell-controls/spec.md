# Spec Delta

## Purpose

Puts a control inside a cell that reads and writes that cell's own value — a checkbox for a
checklist — so the sheet stays a spreadsheet and formulas keep working on it.

## ADDED Requirements

### Requirement: A cell control is bound to its own cell's value

A control SHALL be a property of a cell that renders its value interactively. Toggling it SHALL
write to that cell through the ordinary write path. The control SHALL hold no state of its own: the
cell's value is the state.

#### Scenario: Toggling writes the value

- **WHEN** a checkbox in a cell is toggled on
- **THEN** the cell's value becomes the logical true and a formula reading the cell sees it

#### Scenario: Writing the value updates the control

- **WHEN** a formula or an automation command writes the logical false into that cell
- **THEN** the checkbox renders unchecked

#### Scenario: Toggling is one undo step

- **WHEN** a checkbox is toggled and the user undoes
- **THEN** the cell returns to its previous value

#### Scenario: The control adds no second source of truth

- **WHEN** the workbook is saved and inspected
- **THEN** the cell's value is stored once, with the control recorded as a cell property

### Requirement: The supported control set is declared and anything else is refused

VietCell SHALL declare which in-cell controls it supports, beginning with a checkbox. A control
outside the declared set, including one read from a file, SHALL be reported as unsupported and SHALL
NOT be substituted with a different control.

#### Scenario: The set is enumerable

- **WHEN** the control catalogue is listed
- **THEN** every supported control is reported with its translated name

#### Scenario: An unsupported control from a file is reported

- **WHEN** a workbook containing an option button or a spinner is opened
- **THEN** each is reported as an unsupported control with its cell, and the cell's value is
  preserved as an ordinary value

#### Scenario: No silent substitution

- **WHEN** such a file is saved
- **THEN** the unsupported control is not written as a checkbox, and the save result states what was
  not carried

### Requirement: The cell's value rules still apply

A control SHALL respect the cell's validation, the sheet's protection and the cell's locked flag. A
cell whose value is not of the control's kind SHALL render the value rather than the control, and
SHALL report the mismatch.

#### Scenario: Protection refuses the toggle

- **WHEN** a checkbox sits on a locked cell of a protected sheet and is toggled
- **THEN** the write is refused with the protection reason and the control does not change

#### Scenario: Validation applies

- **WHEN** a validation rule forbids the value a toggle would write
- **THEN** the write is refused naming the rule

#### Scenario: A mismatched value shows as a value

- **WHEN** a cell carrying a checkbox holds text
- **THEN** the cell renders the text, the mismatch is reported, and the control reappears when the
  value becomes logical

### Requirement: Controls are keyboard operable and announced

A cell control SHALL be operable from the keyboard when its cell is active, SHALL expose its role,
its translated name, its checked state and whether it is editable, and SHALL announce a change.

#### Scenario: Keyboard toggles the control

- **WHEN** a cell with a checkbox is the active cell and the activation binding is used
- **THEN** the value toggles without the pointer

#### Scenario: State is exposed

- **WHEN** assistive technology inspects the cell
- **THEN** it reports the checkbox role, its name, whether it is checked, and whether it is editable

#### Scenario: The change is announced

- **WHEN** the value toggles
- **THEN** the new state is announced

#### Scenario: The control is not colour alone

- **WHEN** a checked and an unchecked checkbox are drawn
- **THEN** they differ in shape, and both meet the glyph contrast requirement in both themes

### Requirement: Controls follow structural edits and survive a round trip

A control SHALL move with its cell through inserts, deletes, sorts and moves, SHALL be removed when
its cell is cleared with the clear-all operation, and SHALL survive a save and reopen with its cell.

#### Scenario: A sort carries the control

- **WHEN** a range of checklist rows is sorted
- **THEN** each control stays with its row

#### Scenario: Clear-all removes it

- **WHEN** a cell carrying a control is cleared with clear-all
- **THEN** the control is removed, undoably

#### Scenario: Clear-contents keeps it

- **WHEN** the same cell is cleared with clear-contents
- **THEN** the control remains and renders the blank value by its documented rule

#### Scenario: Controls are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** cell controls are among the subsystems it asserts are visited

### Requirement: Control operations are commands available headless and bounded

Adding, removing, toggling and listing cell controls SHALL each be a registered command with a
headless path, with a documented maximum count per sheet reported when exceeded.

#### Scenario: Toggling from automation

- **WHEN** an automation client toggles a checkbox cell
- **THEN** the cell's value changes through the ordinary write path with its rules applied

#### Scenario: Listing reports the controls

- **WHEN** an automation client lists a sheet's controls
- **THEN** each is reported with its cell, its kind and its current value

#### Scenario: The count limit is named

- **WHEN** adding a control would exceed the documented maximum
- **THEN** the command fails naming the limit
