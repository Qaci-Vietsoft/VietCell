# ui/grid-view Specification

## Purpose

Draws and navigates the sheet itself: a million rows scrolled smoothly, a selection that behaves
the way a user's hands expect, and columns you can resize — all without rendering a cell nobody
can see.

## Requirements

### Requirement: Only the visible window is rendered

The grid SHALL render only the rows and columns intersecting the viewport plus a documented
overscan, and its per-frame work SHALL be proportional to the visible cell count rather than to
the sheet's used range or the grid's dimensions.

#### Scenario: Frame cost is independent of sheet size

- **WHEN** the same viewport is rendered over a sheet of a hundred cells and over one of a million
- **THEN** the measured per-frame cell work is comparable, which a benchmark records

#### Scenario: Scrolling to the far corner is immediate

- **WHEN** the view is scrolled to the last cell of the grid on a sparse sheet
- **THEN** the frame renders within the documented budget

#### Scenario: Rendering reads display values, not raw values

- **WHEN** cells carrying number formats are rendered
- **THEN** the displayed text comes from the formatting path with the active locale, computed for
  the visible window only

### Requirement: Selection supports a cell, ranges and several areas

The grid SHALL support an active cell within a selection, a contiguous range selection, several
non-adjacent areas, whole-row and whole-column selection, and select-all. The active cell SHALL
move within the selection without changing it.

#### Scenario: Active cell cycles within the selection

- **WHEN** a range is selected and the key that advances the active cell is pressed repeatedly
- **THEN** the active cell moves through the range and wraps, and the selection is unchanged

#### Scenario: Multiple areas accumulate

- **WHEN** a second range is added to the selection with the additive modifier
- **THEN** both areas are selected and a command applied to the selection affects both

#### Scenario: Whole-column selection is bounded work

- **WHEN** an entire column is selected on a sparse sheet
- **THEN** the selection is recorded as the column, not as a million cells, and the status-bar
  aggregates compute over the used range

### Requirement: Keyboard navigation covers the documented movement set

The grid SHALL support, by keyboard: moving one cell in each direction, extending the selection,
jumping to the edge of a data region, moving to the beginning and end of the row and of the used
range, paging, moving between sheets, and going to a named cell or range. Each SHALL be a
documented binding.

#### Scenario: Jump to the data-region edge

- **WHEN** the jump-to-edge binding is used from inside a block of data
- **THEN** the active cell moves to the last contiguous non-empty cell in that direction

#### Scenario: Extending the selection follows the same movements

- **WHEN** each movement binding is combined with the extend modifier
- **THEN** the selection extends by the same movement

#### Scenario: Bindings are documented and discoverable

- **WHEN** the keyboard reference is compared against the implemented bindings
- **THEN** a test asserts they match

### Requirement: Scrolling at the grid's bounds stops rather than wrapping

Scrolling and navigation SHALL stop at the first and last row and column. Attempting to move past
a bound SHALL leave the active cell and the scroll position unchanged, with the limit announced
rather than silently ignored.

#### Scenario: Moving up from the first row does nothing visible

- **WHEN** the active cell is in the first row and the move-up binding is used
- **THEN** nothing changes and the limit is announced

#### Scenario: Scroll position never exceeds the bounds

- **WHEN** a large scroll gesture is applied at the last row
- **THEN** the view stays at the last row

### Requirement: Rows and columns can be resized, autofitted and hidden by pointer and keyboard

Resizing SHALL be possible by dragging a boundary, by entering an exact size, and by autofitting
to content, for a single row or column or for every selected one, and each SHALL be a command.
Resizing SHALL have a documented minimum, with zero size being hiding rather than a size.

#### Scenario: Multi-selection resize applies to all

- **WHEN** several columns are selected and one boundary is dragged
- **THEN** every selected column takes the new width in one undo step

#### Scenario: Autofit accounts for Vietnamese text height

- **WHEN** a row containing Vietnamese text with stacked tone marks is autofitted
- **THEN** the height accommodates the rendered marks with no clipping

#### Scenario: Resize is keyboard-reachable

- **WHEN** the exact-size command is invoked from the keyboard with a column selected
- **THEN** the size can be entered and applied without the pointer

### Requirement: Frozen panes and splits render and navigate correctly

The grid SHALL render frozen rows and columns pinned while the rest scrolls, and SHALL render
split panes each with its own scroll position. Navigation SHALL cross pane boundaries sensibly and
the active cell SHALL remain visible.

#### Scenario: Frozen header stays in view

- **WHEN** panes are frozen below the header row and the view is scrolled down
- **THEN** the header row remains visible and aligned with the scrolled columns

#### Scenario: Navigation scrolls the active cell into view

- **WHEN** navigation moves the active cell outside the visible area
- **THEN** the view scrolls the minimum needed to show it, accounting for frozen panes

#### Scenario: Split panes scroll independently

- **WHEN** the view is split and one pane is scrolled
- **THEN** the other pane keeps its position

### Requirement: Zoom scales the grid without changing stored sizes

Zoom SHALL scale the rendered grid between documented limits, SHALL be settable exactly and by a
fit-to-selection action, SHALL be per window, and SHALL NOT change stored row heights or column
widths.

#### Scenario: Zoom does not change stored sizes

- **WHEN** the zoom is changed and the workbook saved
- **THEN** stored row heights and column widths are unchanged

#### Scenario: Fit to selection chooses a zoom

- **WHEN** fit-to-selection is used on a wide range
- **THEN** the zoom changes so the range fits, clamped to the documented limits

#### Scenario: Text remains legible at the minimum zoom

- **WHEN** the grid is at the minimum zoom
- **THEN** rendered text meets the contrast requirement and is not rendered below its documented
  minimum size

### Requirement: Overlays draw in a defined order above the cells

Conditional formatting visuals, sparklines, the selection outline, the fill handle, comment
indicators, spill borders, and objects SHALL draw in a documented order, and no overlay SHALL
obscure the active cell's content or the selection outline.

#### Scenario: Selection outline stays visible over an object

- **WHEN** a selected cell lies under a floating object
- **THEN** the selection outline remains visible

#### Scenario: Draw order is tested

- **WHEN** the overlay-order test renders a cell carrying every overlay kind
- **THEN** the resulting order matches the documented order

### Requirement: The grid renders large sheets within a measured budget and never panics

Rendering SHALL meet a documented frame budget on a stated reference machine for a documented
workbook, measured by benchmark, and SHALL never panic on any sheet state, including extreme row
heights, zero-width columns, deeply nested overlays and cells containing a megabyte of text.

#### Scenario: Frame budget is measured

- **WHEN** the grid benchmark runs on the documented workbook and reference machine
- **THEN** it records the frame time and fails if it exceeds the documented budget

#### Scenario: Pathological sheet state renders or reports

- **WHEN** the hostile sheet corpus is rendered
- **THEN** each frame completes, and none panics

#### Scenario: Oversized cell text is elided, not fatal

- **WHEN** a cell holds a megabyte of text
- **THEN** the visible portion is rendered, the rest elided, and the frame stays within budget
