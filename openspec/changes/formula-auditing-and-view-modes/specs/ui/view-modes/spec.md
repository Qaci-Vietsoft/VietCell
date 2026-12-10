# Spec Delta

## Purpose

Lets a user see the sheet the way it will print, drag page breaks where they want them, save a
display setup to return to, and filter a shared sheet without changing what colleagues see.

## ADDED Requirements

### Requirement: Three display modes show the same data differently

A window SHALL offer the normal mode, a page mode showing margins, headers, footers and page
boundaries as they will print, and a break mode showing page boundaries as draggable lines.
Switching modes SHALL change no cell, no stored size and no print setting on its own.

#### Scenario: The page mode shows what will print

- **WHEN** the page mode is entered
- **THEN** margins, headers, footers and page boundaries are drawn from the sheet's print settings

#### Scenario: Switching modes changes nothing

- **WHEN** the mode is switched through all three and back
- **THEN** no cell, row height, column width or print setting changed and no undo step was added

#### Scenario: The mode is per window

- **WHEN** two windows show one workbook in different modes
- **THEN** each keeps its own mode

#### Scenario: The mode is remembered per sheet

- **WHEN** the user switches sheets and returns
- **THEN** the sheet is shown in the mode it was last viewed in, in that window

### Requirement: Dragging a break sets a manual break through a command

In the break mode, dragging a page boundary SHALL set or move a manual page break by running the
registered page-break command, which is undoable. Dragging a boundary beyond what the scale allows
SHALL adjust the scale only if the user confirms, with the new scale stated.

#### Scenario: Dragging creates an undoable manual break

- **WHEN** a page boundary is dragged to a new row
- **THEN** the page-break command runs, pagination reflects it, and one undo reverts it

#### Scenario: Scale change is confirmed, not silent

- **WHEN** a drag would require scaling the content down to fit
- **THEN** the user is told the resulting scale and the drag applies only on confirmation

#### Scenario: Automatic breaks remain distinguishable

- **WHEN** both manual and automatic breaks are shown
- **THEN** they are drawn differently by shape or pattern, not by colour alone, and the difference is
  reported to assistive technology

### Requirement: A named view saves and restores display settings, not data

A named view SHALL store the display state the user chooses — the active sheet, selection, scroll,
zoom, mode, frozen panes, hidden rows and columns, filter state and print settings — and restoring
it SHALL apply those without changing any cell value or formula.

#### Scenario: Restoring a view changes no data

- **WHEN** a named view is restored
- **THEN** display settings change, every cell value and formula is identical, and the document is
  still reported as saved if it was

#### Scenario: A view captures what the user selected to capture

- **WHEN** a view is created with print settings excluded
- **THEN** restoring it leaves the current print settings alone

#### Scenario: Views are stored in the workbook and listed

- **WHEN** a workbook with named views is saved, reopened and the view list opened
- **THEN** every view is present with its name

#### Scenario: A view referring to a deleted sheet is reported

- **WHEN** a view's sheet has been deleted and the view is restored
- **THEN** it reports the missing sheet and restores what it can, rather than failing silently

### Requirement: A personal filter view does not disturb other people

A user SHALL be able to filter and sort a sheet in a personal view whose criteria are stored
locally, leaving the sheet's own filter and sort state untouched. Entering and leaving the personal
view SHALL be explicit and visibly indicated.

#### Scenario: The sheet's own state is untouched

- **WHEN** a personal filter view hides rows and the workbook is saved
- **THEN** the saved workbook holds the sheet's original filter state, not the personal one

#### Scenario: The personal view is visibly active

- **WHEN** a personal view is active
- **THEN** the interface indicates it, so the user cannot mistake it for the sheet's own filter

#### Scenario: It does not travel with the file

- **WHEN** the workbook is sent to a colleague
- **THEN** they see the sheet's own filter state and none of the personal view

#### Scenario: Sorting in a personal view does not reorder stored rows

- **WHEN** a personal view sorts a range
- **THEN** the stored row order is unchanged and leaving the view restores the displayed order

### Requirement: Gridlines, headings and the formula bar are togglable per window

Showing gridlines, row and column headings, and the formula bar SHALL each be togglable, stored per
window, and independent of the corresponding print settings.

#### Scenario: Display and print settings are independent

- **WHEN** gridlines are hidden on screen
- **THEN** whether they print is unchanged

#### Scenario: Toggles are per window

- **WHEN** headings are hidden in one window of a workbook
- **THEN** the other window still shows them

#### Scenario: Toggles are keyboard reachable

- **WHEN** each toggle is invoked from the keyboard
- **THEN** it applies and its new state is announced

### Requirement: View-mode operations are commands available headless

Switching mode, creating, restoring, listing and deleting named views, entering and leaving a
personal view, and toggling the display options SHALL each be a registered command with a headless
path. Pagination queried headless SHALL be unaffected by the active mode.

#### Scenario: Automation can set and read the mode

- **WHEN** an automation client sets the page mode and reads it back
- **THEN** the mode is reported, with no interface involved

#### Scenario: Pagination is mode-independent

- **WHEN** pagination is queried in each of the three modes with the same print settings
- **THEN** the page count and ranges are identical

#### Scenario: Views are listable headless

- **WHEN** an automation client lists named views
- **THEN** each is reported with its name and the settings it captures
