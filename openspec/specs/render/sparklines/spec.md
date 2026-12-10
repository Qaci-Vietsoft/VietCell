# render/sparklines Specification

## Purpose

Draws a tiny chart inside a single cell, so a column of them reads as a trend beside the numbers,
with a shared scale across the group making the comparison honest.

## Requirements

### Requirement: A sparkline is drawn inside its cell without occupying it

A sparkline SHALL be attached to a cell and drawn within that cell's bounds. The cell SHALL retain
its own value, formula and format, and the sparkline SHALL NOT block entry into the cell.

#### Scenario: Cell content coexists with the sparkline

- **WHEN** a sparkline is added to a cell holding a number
- **THEN** both the number and the sparkline are drawn in that cell, and the value is unchanged

#### Scenario: Typing into the cell still works

- **WHEN** a user types into a cell carrying a sparkline
- **THEN** the entry succeeds and the sparkline remains

#### Scenario: Clearing contents does not remove the sparkline

- **WHEN** the cell's contents are cleared
- **THEN** the sparkline is still present, and removing it is a separate command

### Requirement: Sparkline kinds are line, column and win-loss

A sparkline SHALL be a line, a column, or a win-loss plot. Each SHALL bind to a data range and
SHALL support markers for the high, low, first, last and negative points, each independently
toggleable with its own colour.

#### Scenario: Win-loss shows only direction

- **WHEN** a win-loss sparkline is drawn over mixed positive and negative values
- **THEN** every positive value draws identically upward and every negative identically downward,
  regardless of magnitude

#### Scenario: High and low markers are placed

- **WHEN** high and low markers are enabled on a line sparkline
- **THEN** the maximum and minimum points are marked

#### Scenario: Marker colours come from theme tokens

- **WHEN** the workbook theme changes and marker colours were not overridden
- **THEN** the markers' colours change with the theme

### Requirement: A group of sparklines shares one scale by default

Sparklines created together SHALL form a group whose value axis bounds are computed across the
whole group, so rows are comparable. A group MAY be set to scale each sparkline individually, and
the active choice SHALL be reportable.

#### Scenario: Group scaling makes rows comparable

- **WHEN** a group is created over rows with very different magnitudes under group scaling
- **THEN** a small row's sparkline is visibly flatter than a large row's

#### Scenario: Individual scaling fills each cell

- **WHEN** the same group is switched to individual scaling
- **THEN** each sparkline uses its own range and fills its cell's height

#### Scenario: Scaling choice is reported

- **WHEN** an automation client reads a sparkline group
- **THEN** the axis scaling mode and the computed bounds are reported

### Requirement: Empty and error values have declared handling

A sparkline SHALL declare how it treats empty cells — as gaps, as zero, or by connecting across
them — and SHALL omit error values and report them rather than plotting them as zero.

#### Scenario: Gaps leave the line broken

- **WHEN** a line sparkline's range contains an empty cell and the setting is gaps
- **THEN** the line is broken there

#### Scenario: Errors are omitted and reported

- **WHEN** the range contains an error value
- **THEN** that point is omitted and the sparkline group reports it

#### Scenario: An all-empty range draws nothing and says so

- **WHEN** a sparkline's range contains no values
- **THEN** nothing is drawn and the group reports the empty range rather than drawing a flat line

### Requirement: Sparklines follow structural edits and their ranges adjust

A sparkline's cell anchor and its data range SHALL be adjusted by structural edits like any other
range-holding subsystem. A sparkline whose data range is entirely deleted SHALL be reported as
broken and SHALL NOT be silently removed.

#### Scenario: Insert adjusts both anchor and data range

- **WHEN** rows are inserted above a sparkline and inside its data range
- **THEN** both its cell and its range are adjusted

#### Scenario: Deleted data range leaves a reported broken sparkline

- **WHEN** every cell of a sparkline's data range is deleted
- **THEN** the sparkline is marked broken, reported, and still present for the user to fix

#### Scenario: Sparklines are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** sparkline anchors and data ranges are among the subsystems it asserts are visited

### Requirement: Sparklines meet the no-colour-alone and contrast obligations

A sparkline's markers SHALL be distinguishable by position and shape as well as colour, and any
drawn element SHALL meet the glyph contrast requirement against the cell's background in both the
light and dark themes.

#### Scenario: Markers are distinguishable without colour

- **WHEN** high, low and negative markers are all enabled
- **THEN** they are distinguishable by position and shape, not only by colour

#### Scenario: Contrast holds in both themes

- **WHEN** the sparkline's drawn elements are checked against the cell background
- **THEN** every pair meets the glyph contrast requirement in both themes

### Requirement: Sparkline operations are commands available headless

Creating, grouping, ungrouping, configuring, clearing and listing sparklines SHALL each be a
registered command with a headless path. Listing SHALL report each group's kind, cells, data
ranges, markers and scaling.

#### Scenario: Creating a group headless

- **WHEN** an automation client creates a sparkline group over a column of rows
- **THEN** the group exists with group scaling and is reported

#### Scenario: Listing reports the group's configuration

- **WHEN** an automation client lists a sheet's sparklines
- **THEN** each group's kind, cells, ranges, enabled markers and scaling mode are reported

### Requirement: Sparkline rendering is bounded and never panics

A sparkline SHALL impose a documented maximum point count, drawing a reported subsample beyond
it rather than refusing, and SHALL never panic on any data, including a range of errors,
infinities or a single point.

#### Scenario: Oversized range is subsampled and reported

- **WHEN** a sparkline's range exceeds the documented point count
- **THEN** a subsample is drawn and the group reports that subsampling occurred

#### Scenario: Single point draws without dividing by zero

- **WHEN** a sparkline's range contains exactly one value
- **THEN** it draws by the documented rule without panicking

#### Scenario: Pathological values are handled

- **WHEN** the range contains infinities and not-a-number values
- **THEN** those points are reported as unplottable and the rest draws
