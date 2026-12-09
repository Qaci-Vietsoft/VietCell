# ui/accessibility Specification

## Purpose

Makes VietCell usable without a mouse and without sight: every control reachable by keyboard,
every surface describing itself, and the grid — the hardest part — navigable and readable by a
screen reader.

## Requirements

### Requirement: Every interactive element is reachable and operable by keyboard

Every control, including drawn surfaces such as the grid, charts, slicers and sparklines, SHALL be
reachable by keyboard in a documented traversal order and operable without the pointer. A feature
reachable only by pointer SHALL be treated as incomplete.

#### Scenario: The whole interface is traversable

- **WHEN** the traversal test walks the interface from its initial focus using only keyboard
  navigation
- **THEN** every control registered in the shell is reached

#### Scenario: Drawn surfaces are reachable

- **WHEN** a sheet contains a chart, a slicer and a sparkline group
- **THEN** each can be focused and operated by keyboard

#### Scenario: A pointer-only feature fails a check

- **WHEN** a control is added with no keyboard activation path
- **THEN** the keyboard-coverage check fails naming it

### Requirement: Keyboard focus moves the toolkit's real focus, never only a highlight

Navigation SHALL move the interface toolkit's actual focus, so assistive technology follows it.
Painting a highlight without moving focus SHALL NOT satisfy a navigation requirement.

#### Scenario: Assistive technology follows navigation

- **WHEN** keyboard navigation moves between controls
- **THEN** the accessibility tree reports the focused element changing to match

#### Scenario: A highlight without focus fails

- **WHEN** a surface indicates its current item by drawing only
- **THEN** the focus-consistency test fails naming the surface

### Requirement: There is no focus trap anywhere

Focus SHALL always be escapable: within a dialog it cycles and the cancel binding returns it to
the origin; within a pane, an editor, a drawn surface or a menu, a documented binding returns
focus to the containing surface. No state SHALL leave focus unable to move.

#### Scenario: Every surface can be left

- **WHEN** the no-trap test enters each focusable surface and applies the documented escape
  binding
- **THEN** focus returns to the containing surface in every case

#### Scenario: Editing can always be left

- **WHEN** a cell editor is open with a suggestion list showing
- **THEN** successive cancel presses close the list, cancel editing and return focus to the grid

#### Scenario: A modal surface still releases focus

- **WHEN** a dialog is open
- **THEN** cancelling or confirming returns focus to the control that opened it

### Requirement: Every control exposes role, name, state and editability

Each control and drawn surface SHALL expose its role, a translated accessible name beginning with
its visible label, its current value or state, and whether it is editable. An icon-only control's
name SHALL come from its tooltip.

#### Scenario: Name starts with the visible label

- **WHEN** the naming test compares every control's accessible name with its visible label
- **THEN** each name begins with that label

#### Scenario: Icon-only controls are named

- **WHEN** an icon-only button is inspected
- **THEN** its accessible name is its translated tooltip text

#### Scenario: State is exposed for toggles and selections

- **WHEN** a toggle button, a selected slicer item and a locked cell are inspected
- **THEN** each reports its state, and the locked cell reports that it is not editable

#### Scenario: Names are translated

- **WHEN** the accessibility tree is read with the interface language set to Vietnamese
- **THEN** the accessible names are Vietnamese

### Requirement: The grid is navigable and readable as a table

The grid SHALL expose itself as a table with row and column counts, SHALL expose the active cell's
position, its displayed value, its formula when it has one, and its row and column headers, and
SHALL announce the position and content as the active cell moves.

#### Scenario: Active cell is announced with its context

- **WHEN** the active cell moves
- **THEN** its reference, its displayed value and its row and column header text are announced

#### Scenario: Formula is available, not only the result

- **WHEN** a cell containing a formula is focused
- **THEN** both the displayed result and the formula are exposed

#### Scenario: Selection extent is announced

- **WHEN** the selection is extended
- **THEN** the new extent is announced, including the number of rows and columns

#### Scenario: A large grid does not flood announcements

- **WHEN** navigation moves rapidly across many cells
- **THEN** announcements are coalesced by the documented rule rather than queueing one per cell

### Requirement: Changes away from focus are announced through a live region

A change the user needs to know about that does not move focus — a command's warnings, a
recalculation completing, a filter changing the visible rows, a validation refusal, a stale state
— SHALL be announced through a live region with the appropriate urgency.

#### Scenario: Warnings are announced

- **WHEN** a command returns warnings
- **THEN** their presence and count are announced

#### Scenario: A refusal is announced, not only shown

- **WHEN** a validation rule refuses an entry
- **THEN** the message is announced as well as displayed

#### Scenario: Routine progress is not interruptive

- **WHEN** a long operation reports progress
- **THEN** it is announced at the documented non-interruptive urgency

### Requirement: Drawn visual content has an accessible reading

A chart, a sparkline group, a conditional-formatting visual and an image SHALL each expose a
reading: the author's alternative text where present, and otherwise a generated description
derived from the content — a chart's title, axis labels and series names, a sparkline's trend
summary, a data bar's value relative to its range.

#### Scenario: A chart describes itself

- **WHEN** a chart with no alternative text is focused
- **THEN** a generated description including its type, title, axis labels and series names is
  exposed

#### Scenario: Author text takes precedence

- **WHEN** the author supplied Vietnamese alternative text
- **THEN** that text is used unchanged, whatever the interface language

#### Scenario: A data bar's meaning is available

- **WHEN** a cell carrying a data bar is focused
- **THEN** the cell's value and its position within the rule's range are exposed

### Requirement: Accessibility is verified by automated checks in continuous integration

The project SHALL run automated checks for keyboard coverage, focus consistency, absence of focus
traps, name-begins-with-label, state exposure, live-region coverage and colour-only signals, and
those checks SHALL run on every change.

#### Scenario: The checks run in continuous integration

- **WHEN** the repository check command runs
- **THEN** every accessibility check listed here runs and is reported as passed, failed or
  skipped

#### Scenario: A regression fails the build

- **WHEN** a change removes a control's accessible name
- **THEN** the naming check fails naming the control

#### Scenario: A screenshot is accompanied by its accessibility tree

- **WHEN** the interface is captured for review or a test
- **THEN** the accessibility tree is captured alongside it, so the review covers both

### Requirement: Accessibility limits are reported honestly

Where a platform or the toolkit prevents VietCell from exposing something — an unsupported
accessibility interface, a surface a screen reader cannot reach — the limitation SHALL be
documented and reported to the user rather than left to be discovered.

#### Scenario: An unsupported platform feature is documented

- **WHEN** the accessibility documentation is compared against the implemented exposure
- **THEN** every known gap is listed with the platform it affects

#### Scenario: A gap is surfaced in the application

- **WHEN** a user on an affected platform reaches such a surface
- **THEN** the limitation is stated rather than the surface silently doing nothing
