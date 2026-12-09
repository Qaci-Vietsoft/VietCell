# ui/application-shell Specification

## Purpose

The frame around the sheet — window, ribbon, status bar, sheet tabs — organized so a user finds
the command they want where they expect it, and so every one of those controls is just a command
being run.

## Requirements

### Requirement: Every control runs a registered command and nothing else

A ribbon button, menu item, quick-access button, status-bar control or keyboard shortcut SHALL
invoke a registered command through the engine's execution entry point. No control SHALL mutate
document state directly or implement behaviour the engine does not expose.

#### Scenario: A button is a command invocation

- **WHEN** any ribbon button is activated
- **THEN** it executes its registered command and renders the outcome, which a test asserts for
  every button in the ribbon

#### Scenario: No control has private behaviour

- **WHEN** the shell's controls are enumerated and compared against the command registry
- **THEN** every control maps to a command id, and a control without one fails the test

#### Scenario: A disabled command disables its control

- **WHEN** a command's enablement predicate reports it cannot run
- **THEN** its control is disabled and exposes the reason to assistive technology

### Requirement: The ribbon is organized into tabs and groups with a stable catalogue

The ribbon SHALL present commands in named tabs containing named groups, from a declared catalogue
that maps each command to its placement. Tab and group names SHALL be translated. The catalogue
SHALL be comparable against the registry so a command with no placement is reportable.

#### Scenario: Placement comes from the catalogue

- **WHEN** the ribbon is built
- **THEN** each command appears in the tab and group the catalogue assigns it

#### Scenario: Unplaced commands are reportable

- **WHEN** the catalogue is compared against the registry
- **THEN** commands with no ribbon placement are listed, so the gap is visible rather than
  invisible

#### Scenario: Vietnamese tab names fit

- **WHEN** the ribbon is shown with the interface language set to Vietnamese
- **THEN** tab and group names are Vietnamese and no label overlaps another

### Requirement: The ribbon adapts to the window width without hiding commands silently

When the window is narrower than a tab's content, the ribbon SHALL make the remaining groups
reachable — by scrolling the tab with visible affordances at its edges, or by collapsing groups
into a menu — and SHALL NOT drop a command from view with no way to reach it.

#### Scenario: Narrow window keeps commands reachable

- **WHEN** the window is narrowed until a tab's groups do not fit
- **THEN** the hidden groups remain reachable through a visible affordance

#### Scenario: Reachability is keyboard-operable

- **WHEN** the same state is navigated by keyboard
- **THEN** every group in the tab can be reached without the pointer

#### Scenario: Tab content stays within its documented height

- **WHEN** each tab is measured at the minimum supported window width
- **THEN** its content fits the ribbon's documented row count, which a test asserts per tab

### Requirement: The quick-access area is user-configurable and persisted

A small always-visible area SHALL hold commands the user chooses, SHALL be reorderable, SHALL be
resettable to a documented default, and SHALL persist in user preferences rather than in the
workbook.

#### Scenario: A command is added and persists

- **WHEN** a user adds a command to the quick-access area and restarts
- **THEN** it is still there

#### Scenario: It is not stored in the workbook

- **WHEN** a workbook is saved and inspected
- **THEN** it contains no quick-access configuration

#### Scenario: Reset restores the default

- **WHEN** the user resets the area
- **THEN** it holds exactly the documented default commands

### Requirement: The status bar shows state and offers quick aggregates

The status bar SHALL show the current mode, the selection's summary aggregates over a documented
configurable set, the calculation mode when it is manual, a progress indication for long
operations, and the zoom control. Aggregates SHALL be computed over the selection and SHALL be
togglable.

#### Scenario: Selection aggregates update

- **WHEN** a range of numbers is selected
- **THEN** the enabled aggregates are shown for it, formatted through the active locale

#### Scenario: Manual calculation is surfaced

- **WHEN** calculation mode is manual and values are stale
- **THEN** the status bar shows the stale state

#### Scenario: Long operations show progress and can be interrupted

- **WHEN** an operation runs longer than the documented responsiveness threshold
- **THEN** progress is shown and the interruption affordance is available and keyboard-reachable

### Requirement: Sheet tabs navigate and reorder sheets

Sheet tabs SHALL show each visible sheet's name and tab colour, allow selection, reordering,
renaming, insertion and deletion through commands, scroll when they exceed the width, and offer a
list for direct navigation when there are many.

#### Scenario: Vietnamese tab names display fully

- **WHEN** sheets with long Vietnamese names are shown
- **THEN** names are shown or elided with the full name available on hover and to assistive
  technology

#### Scenario: Reordering is a command

- **WHEN** a tab is dragged to a new position
- **THEN** the sheet-move command runs and the move is undoable

#### Scenario: Many sheets are navigable

- **WHEN** there are more sheets than fit
- **THEN** a navigation list offers every visible sheet, keyboard-reachable

### Requirement: Several windows can show one workbook

A workbook SHALL be openable in more than one window, each with its own selection, scroll
position, active sheet and zoom, sharing one document and one history. A window arrangement
command SHALL tile the open windows.

#### Scenario: Two windows share edits

- **WHEN** a cell is edited in one window on a workbook open in two
- **THEN** the other window shows the change

#### Scenario: Selections are independent

- **WHEN** different ranges are selected in each window
- **THEN** each window keeps its own selection

#### Scenario: Undo is shared

- **WHEN** an edit made in one window is undone from the other
- **THEN** the edit is reverted and both windows update

### Requirement: Settings are discoverable, documented and persisted

A settings surface SHALL expose the interface language, the data locale, the theme, the
calculation mode default, the author name, the recovery interval and the documented remaining
preferences, with each setting's effect stated. Settings SHALL persist per user.

#### Scenario: Language change applies without restart

- **WHEN** the interface language is changed to Vietnamese
- **THEN** the interface is Vietnamese immediately and remains so after a restart

#### Scenario: Each setting states its effect

- **WHEN** the settings surface is shown
- **THEN** every setting carries a translated description of what it changes

#### Scenario: Settings are not stored in the workbook

- **WHEN** a workbook is saved and inspected
- **THEN** it contains none of these preferences

### Requirement: The shell reports outcomes, including partial and unsupported ones

The shell SHALL render every command outcome variant distinctly: success quietly, warnings in a
surface the user can review, partial completion naming what was not done, and an unsupported
refusal saying so. It SHALL NOT render a partial or unsupported outcome as success.

#### Scenario: Warnings are reviewable

- **WHEN** a command returns warnings
- **THEN** they are shown in a surface listing each with its location, dismissible and
  re-openable

#### Scenario: Unsupported is visibly a refusal

- **WHEN** a command returns an unsupported outcome
- **THEN** the shell states that the operation is not supported, in the interface language

#### Scenario: A rendering test covers every variant

- **WHEN** the outcome-rendering test runs
- **THEN** it asserts a distinct presentation for each variant
