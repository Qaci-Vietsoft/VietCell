# analysis/pivot-filter-surfaces Specification

## Purpose

Gives a pivot report visible, clickable filters — buttons for a field's items and a scrollable
date range — that can drive several pivot tables at once, so a dashboard filters as a whole.

## Requirements

### Requirement: A filter surface is an object bound to one or more pivot tables

A slicer or a timeline SHALL be an object on a sheet, bound to a named field and connected to one
or more pivot tables sharing a cache for that field. Changing its selection SHALL filter every
connected pivot table.

#### Scenario: One slicer filters two pivot tables

- **WHEN** a slicer is connected to two pivot tables and an item is deselected
- **THEN** both pivot tables recompute without that item

#### Scenario: Connections are listed and editable

- **WHEN** an automation client reads a slicer
- **THEN** it receives the bound field and the list of connected pivot tables

#### Scenario: Disconnecting leaves the pivot table unfiltered by it

- **WHEN** a pivot table is disconnected from a slicer
- **THEN** that pivot table no longer responds to the slicer and its other filters remain

### Requirement: A slicer shows a field's items as selectable buttons

A slicer SHALL list the distinct items of its field, in the active locale's collation order,
with multiple selection, a clear-filter action, and a visible indication of items that have no
records under the other active filters.

#### Scenario: Vietnamese items are listed in collation order

- **WHEN** a slicer is created on a field of Vietnamese place names
- **THEN** its buttons are ordered by Vietnamese alphabetical order

#### Scenario: Items with no data are marked

- **WHEN** another filter leaves some of this field's items with no records
- **THEN** those buttons are marked as having no data, and whether they are shown or hidden follows
  the slicer's setting

#### Scenario: Clearing restores every item

- **WHEN** the clear-filter action is used
- **THEN** every item is selected and the connected pivot tables show all records

#### Scenario: Deselecting every item is reported

- **WHEN** the user deselects all items
- **THEN** the connected pivot tables show the documented empty result and report that the filter
  excludes everything, rather than appearing broken

### Requirement: A timeline filters a date field by period

A timeline SHALL be bound to a date field and SHALL filter by a contiguous range at a chosen
granularity — years, quarters, months or days — with the granularity switchable and the selected
range adjustable.

#### Scenario: Selecting months filters the range

- **WHEN** a timeline at month granularity selects three consecutive months
- **THEN** the connected pivot tables include only records in those months

#### Scenario: Granularity change keeps the covered range

- **WHEN** the granularity changes from months to quarters
- **THEN** the selection covers the quarters containing the previously selected months, and the
  change is reported

#### Scenario: Vietnamese period labels

- **WHEN** a timeline is displayed with the interface language and data locale set to Vietnamese
- **THEN** its period labels use Vietnamese month and quarter naming

#### Scenario: A non-date field is refused

- **WHEN** a timeline is created on a field whose cached values are not dates
- **THEN** the command fails saying a date field is required, in the interface language

### Requirement: The report filter area filters without a separate object

A pivot table SHALL support fields in a filter area, selectable from a list with single or
multiple selection, and SHALL be able to produce one copy of the report per filter item on
separate sheets.

#### Scenario: Filter field restricts the report

- **WHEN** a field in the filter area is set to one item
- **THEN** the report shows only records with that item

#### Scenario: Report per item produces separate outputs

- **WHEN** the show-pages action is used on a filter field
- **THEN** one sheet per item is produced, each with the report filtered to that item, and the
  result reports how many were created

#### Scenario: Multiple selection is indicated

- **WHEN** several items are selected in a filter field
- **THEN** the interface indicates that multiple items are selected rather than showing one

### Requirement: Filter surfaces are objects and follow the object rules

A slicer and a timeline SHALL obey the visual object requirements: anchoring, geometry, z-order,
grouping, alternative text, and adjustment by structural edits. Their colours SHALL come from
theme tokens.

#### Scenario: Anchoring applies

- **WHEN** rows are inserted above a slicer anchored to cells
- **THEN** it moves by the inserted height

#### Scenario: Alternative text is required and reportable

- **WHEN** the accessibility check runs
- **THEN** a slicer without alternative text is listed with its sheet and position

#### Scenario: Theme change restyles the surface

- **WHEN** the workbook theme changes
- **THEN** the slicer's and timeline's colours change with it unless explicitly overridden

### Requirement: Filter surfaces are fully keyboard operable

A slicer's buttons and a timeline's range SHALL be reachable and operable by keyboard with no
focus trap, each control exposing its role, its translated name and its selected state, and the
resulting filter change SHALL be announced.

#### Scenario: Keyboard selection works

- **WHEN** a user moves focus into a slicer and toggles items with the keyboard
- **THEN** the selection changes and focus never becomes trapped

#### Scenario: State is exposed

- **WHEN** assistive technology inspects a slicer button
- **THEN** it reports the button's role, its translated name and whether it is selected

#### Scenario: Filter change is announced

- **WHEN** a keyboard selection changes the filter
- **THEN** the change is announced through a live region

### Requirement: Filter surface operations are commands available headless

Creating, connecting, disconnecting, selecting, clearing, configuring and listing slicers and
timelines SHALL each be a registered command with a headless path, and selection state SHALL be
readable and settable without the interface.

#### Scenario: Setting a slicer selection headless

- **WHEN** an automation client sets a slicer's selected items
- **THEN** the connected pivot tables recompute and the result reports the new selection

#### Scenario: Reading a timeline's range

- **WHEN** an automation client reads a timeline
- **THEN** it receives the bound field, the granularity and the selected range
