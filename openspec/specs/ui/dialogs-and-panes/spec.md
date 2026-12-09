# ui/dialogs-and-panes Specification

## Purpose

How a command asks the user for something it needs, and how the panes that stay open beside the
sheet behave — without the engine ever waiting on a person.

## Requirements

### Requirement: A dialog is requested by a command outcome, never opened by the engine

A command that needs input SHALL return a dialog request describing the fields it needs. The
interface SHALL present it, collect the values, and execute the command again with them. The
engine SHALL NOT block on input and SHALL NOT know whether a dialog was shown.

#### Scenario: Menu invocation produces a request

- **WHEN** a command with parameters is invoked from a menu with none supplied
- **THEN** it returns a dialog request and changes nothing

#### Scenario: Confirming re-executes with parameters

- **WHEN** the user completes the dialog and confirms
- **THEN** the command is executed with those parameters and its outcome is rendered

#### Scenario: Cancelling changes nothing

- **WHEN** the user cancels the dialog
- **THEN** no command runs and the document and selection are unchanged

#### Scenario: Automation never sees a dialog

- **WHEN** the same command is executed with full parameters by an automation client
- **THEN** it runs to completion and returns no dialog request

### Requirement: A dialog's fields come from the command's declared parameters

The fields a dialog presents SHALL be derived from the command's parameter declarations — type,
required state, default and translated label — so a parameter added to a command appears in its
dialog without separate interface work.

#### Scenario: A new parameter appears in the dialog

- **WHEN** a parameter is added to a command's declaration
- **THEN** its field appears in the dialog with its translated label and default

#### Scenario: Validation matches the engine's

- **WHEN** a value failing the parameter's declared type is entered
- **THEN** the dialog reports it before executing, with the same message the engine would give

#### Scenario: Defaults are shown as defaults

- **WHEN** a dialog opens for a command with optional parameters
- **THEN** their fields show the documented defaults

### Requirement: Modality is minimal and never blocks the whole application

A dialog SHALL be modal only to the document it acts on, SHALL allow the user to switch to another
window, and SHALL never prevent the application from being closed. A dialog that needs a sheet
selection SHALL allow selecting on the sheet while it is open.

#### Scenario: Another window stays usable

- **WHEN** a dialog is open for one document
- **THEN** another window on a different document remains interactive

#### Scenario: Range selection while open

- **WHEN** a dialog has a range field and the user selects on the sheet
- **THEN** the field takes the selected range and the dialog stays open

#### Scenario: The application can still be closed

- **WHEN** a close is requested with a dialog open
- **THEN** the close proceeds through the normal unsaved-changes decision rather than being blocked

### Requirement: Dialogs are fully keyboard operable with an explicit focus order

A dialog SHALL be reachable and completable by keyboard alone, with a documented initial focus, a
logical traversal order, confirm and cancel bindings, and no focus trap: focus SHALL cycle within
the dialog while it is open and SHALL return to its origin when it closes.

#### Scenario: Completable without the pointer

- **WHEN** a dialog is opened and completed using only the keyboard
- **THEN** every field is reachable and the command executes

#### Scenario: Focus returns to its origin

- **WHEN** a dialog is cancelled
- **THEN** focus returns to the control that opened it

#### Scenario: Focus cycles rather than escaping

- **WHEN** traversal reaches the last control and continues
- **THEN** focus returns to the first control of the dialog, not to the sheet behind it

### Requirement: Dialogs expose their structure to assistive technology

A dialog SHALL expose its role as a dialog, its translated title, each field's role, translated
name, value and state, and the relationship between a field and its error message. Opening and
closing SHALL be announced.

#### Scenario: Title and fields are exposed

- **WHEN** assistive technology inspects an open dialog
- **THEN** it reports the dialog's title and each field's role, name, value and state

#### Scenario: Field errors are associated

- **WHEN** a field's value is rejected
- **THEN** the error message is associated with that field and announced

#### Scenario: Names start with the visible label

- **WHEN** a field's accessible name is compared with its visible label
- **THEN** the name begins with that label, which a test asserts for every dialog field

### Requirement: Task panes stay open beside the sheet and are dockable

A task pane SHALL be able to remain open while the user works, SHALL be dockable to a side,
resizable and closable, SHALL remember its state per user, and SHALL act only through commands
like any other surface.

#### Scenario: A pane stays open across edits

- **WHEN** a task pane is open and cells are edited
- **THEN** the pane stays open and reflects the new state

#### Scenario: Pane state persists

- **WHEN** a pane's side and size are changed and the application restarted
- **THEN** the pane reopens with that side and size

#### Scenario: A pane acts through commands

- **WHEN** a control in a pane is activated
- **THEN** it executes a registered command, which the shell's control-to-command test covers

### Requirement: Long operations report progress and can be interrupted from the interface

A command expected to run longer than the documented responsiveness threshold SHALL report
progress to the interface and SHALL be interruptible. Interruption SHALL leave the document in the
consistent state the engine defines, and the interface SHALL say what was completed.

#### Scenario: Progress appears for a long operation

- **WHEN** a recalculation or a file read exceeds the threshold
- **THEN** progress is shown and the interface remains responsive

#### Scenario: Interruption is reported honestly

- **WHEN** the user interrupts
- **THEN** the interface states what completed and what did not, and the document is in the
  engine's defined consistent state

#### Scenario: Interruption is keyboard-reachable

- **WHEN** the interruption affordance is shown
- **THEN** it can be activated by keyboard
