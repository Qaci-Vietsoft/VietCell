# analysis/pivot-tables Specification

## Purpose

Summarizes a list of records into a cross-tabulated report that can be rearranged by moving
fields, so a user answers questions about their data by dragging rather than by writing formulas.

## Requirements

### Requirement: A pivot table reads a cached snapshot of its source

A pivot table SHALL be built from a cache taken from a range or a table in the workbook. The cache
SHALL hold the source's field names and values, and the pivot table SHALL be computed from the
cache rather than from the live source, so the report is stable until refreshed.

#### Scenario: Source change does not alter the report until refresh

- **WHEN** a value in the source range is changed
- **THEN** the pivot table's output is unchanged until it is refreshed

#### Scenario: Refresh picks up the change

- **WHEN** the pivot table is refreshed
- **THEN** its output reflects the current source

#### Scenario: Stale state is visible

- **WHEN** the source has changed since the last refresh
- **THEN** the pivot table is reported as stale in the interface and in automation results

#### Scenario: Vietnamese field names are preserved

- **WHEN** the source's header row holds Vietnamese labels with diacritics
- **THEN** the cache holds those labels unchanged and they appear as field names

### Requirement: Fields are assigned to four areas

Each source field SHALL be assignable to the row area, the column area, the values area, or the
filter area, with an order within each area. A field MAY appear in the values area more than once
with different aggregations.

#### Scenario: Moving a field rearranges the report

- **WHEN** a field is moved from the row area to the column area
- **THEN** the report is recomputed with that field across the top

#### Scenario: One field aggregated twice

- **WHEN** a numeric field is added to the values area twice, as a sum and as an average
- **THEN** both columns appear with distinct, translated default captions

#### Scenario: Field order within an area is honoured

- **WHEN** two row fields are reordered
- **THEN** the report's nesting order changes accordingly

### Requirement: Aggregation functions are declared per value field

A value field SHALL declare its aggregation from a documented set — at least sum, count, count of
numbers, average, maximum, minimum, product, standard deviation and variance in both sample and
population forms. The default for a field SHALL be documented and SHALL depend on whether the
field's values are numeric.

#### Scenario: Numeric field defaults to sum

- **WHEN** a field whose cached values are all numeric is added to the values area
- **THEN** its aggregation defaults to sum

#### Scenario: Text field defaults to count

- **WHEN** a field containing text is added to the values area
- **THEN** its aggregation defaults to count

#### Scenario: Blanks and text are excluded from numeric aggregation

- **WHEN** a value field containing numbers, blanks and text is summed
- **THEN** only the numbers contribute, consistent with the function library's range rules

#### Scenario: An error in the source is reported, not aggregated

- **WHEN** the source contains an error value in an aggregated field
- **THEN** the affected cell reports the error rather than silently skipping it

### Requirement: Subtotals and grand totals are computed from the source, not from displayed values

Subtotals and grand totals SHALL be computed by applying the aggregation to the underlying records,
not by summing the displayed subtotals. Each row and column field SHALL have independently
togglable subtotals, and grand totals SHALL be independently togglable for rows and columns.

#### Scenario: Average grand total is not an average of averages

- **WHEN** a value field aggregated as an average has a grand total
- **THEN** the grand total is the average over all records, which differs from the average of the
  displayed subtotals

#### Scenario: Subtotals are togglable per field

- **WHEN** subtotals are turned off for an outer row field
- **THEN** its subtotal rows disappear and the inner field's remain

#### Scenario: Multiple subtotal functions per field

- **WHEN** a row field is set to show both a sum and a count subtotal
- **THEN** both subtotal rows appear, with translated captions

### Requirement: Items can be sorted, manually ordered and filtered

Row and column items SHALL be sortable ascending or descending by their label using the active
locale's collation, or by a value field, and SHALL support a manual order the user sets. Items
SHALL be individually includable and excludable, and a label or value filter SHALL be applicable
per field.

#### Scenario: Vietnamese labels sort by locale collation

- **WHEN** a row field of Vietnamese place names is sorted ascending under vi-VN
- **THEN** the order follows Vietnamese alphabetical order

#### Scenario: Sorting by a value field reorders items

- **WHEN** row items are sorted descending by a value column
- **THEN** the item with the largest value appears first

#### Scenario: Manual order survives a refresh

- **WHEN** items are manually reordered and the pivot table is refreshed with the same items
  present
- **THEN** the manual order is preserved

#### Scenario: A new item after refresh is placed and reported

- **WHEN** a refresh introduces an item that was not in the manual order
- **THEN** it is placed by the documented rule and the refresh result reports the new item

### Requirement: Values can be displayed as a share or a difference

A value field SHALL support display variants computed from the aggregated results — percentage of
the grand total, of a row, of a column, of a parent, a running total, a rank, and a difference
from a chosen item — in addition to its raw aggregation.

#### Scenario: Percentage of column total

- **WHEN** a value field is shown as a percentage of its column total
- **THEN** each cell shows its share and the column's cells sum to one hundred percent

#### Scenario: Running total accumulates in the item order

- **WHEN** a value field is shown as a running total over a row field
- **THEN** each cell is the accumulation in the field's current item order

#### Scenario: Division by a zero base is reported

- **WHEN** a percentage display's base aggregates to zero
- **THEN** the cell reports the division error rather than showing zero or blank

### Requirement: Dates and numbers can be grouped into bands

A date field SHALL be groupable by year, quarter, month, week and day, with several levels at
once; a numeric field SHALL be groupable into equal-width bands with a chosen start, end and
width. A value that cannot be grouped SHALL be placed in a reported other band rather than
dropped.

#### Scenario: Date grouping creates levels

- **WHEN** a date field is grouped by year and month
- **THEN** two row levels appear, with Vietnamese month names under vi-VN

#### Scenario: Ungroupable values are reported

- **WHEN** a date field's cached values include text that is not a date
- **THEN** those records are placed in a reported other band and the grouping result names them

#### Scenario: Numeric bands use the stated width

- **WHEN** a numeric field is grouped from zero in bands of one hundred
- **THEN** the item labels show the band ranges formatted through the active locale

### Requirement: Calculated fields and items are formulas over the cache

A pivot table SHALL support a calculated field, defined by a formula over its other fields, and a
calculated item, defined by a formula over a field's other items. Their formulas SHALL be
evaluated against the aggregated values, and the evaluation basis SHALL be documented.

#### Scenario: Calculated field computes per cell

- **WHEN** a calculated field divides one value field by another
- **THEN** each cell shows the quotient of that cell's aggregated values, not the aggregate of
  per-record quotients

#### Scenario: Calculated item combines items

- **WHEN** a calculated item sums two items of a row field
- **THEN** a new row appears with their combined values and the original items remain

#### Scenario: A calculated field referring to a missing field is reported

- **WHEN** a calculated field's formula refers to a field no longer in the cache
- **THEN** the field is reported as broken and its cells show the unknown-name error

### Requirement: Layout form, blank handling and formatting are configurable

A pivot table SHALL support compact, outline and tabular layout forms, repeated item labels,
blank rows between groups, a text to show for empty cells and for error cells, and whether to
preserve cell formatting on refresh.

#### Scenario: Layout form changes the row structure

- **WHEN** the layout is switched from compact to tabular
- **THEN** each row field occupies its own column

#### Scenario: Empty-cell text is used

- **WHEN** a custom text is set for empty cells
- **THEN** cells with no records show that text rather than being blank

#### Scenario: Formatting is preserved across a refresh

- **WHEN** preserve-formatting is enabled and the pivot table is refreshed
- **THEN** manually applied cell formats remain

### Requirement: Drilling to the source rows is available

A pivot table SHALL be able to produce the source records behind a given result cell, written to a
new sheet or returned to a caller, and SHALL report when the cache no longer matches the live
source so the drill may be stale.

#### Scenario: Drill produces the contributing records

- **WHEN** a user drills into a result cell
- **THEN** the records that contributed to it are produced with the cache's field names as headers

#### Scenario: Stale cache is flagged on drill

- **WHEN** the source has changed since the last refresh and a drill is requested
- **THEN** the result is produced from the cache and reported as potentially stale

#### Scenario: Drill is available headless

- **WHEN** an automation client requests a drill for a cell
- **THEN** it receives the contributing records

### Requirement: Pivot tables follow structural edits and report conflicts

A pivot table's source range, its own output range and its cache SHALL be adjusted by structural
edits. A pivot table whose output would overlap another pivot table or existing content SHALL
refuse to refresh and report the conflict rather than overwriting.

#### Scenario: Insertion adjusts the source range

- **WHEN** rows are inserted inside the source range
- **THEN** the pivot table's source grows and a refresh includes the new rows

#### Scenario: Overlapping output is refused

- **WHEN** a refresh would expand the output over existing content
- **THEN** the refresh fails naming the conflicting cells and the previous output remains

#### Scenario: Pivot ranges are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** pivot source, output and cache ranges are among the subsystems it asserts are visited

### Requirement: Pivot operations are commands available headless, and bounded

Creating, configuring, refreshing, drilling and deleting a pivot table SHALL each be a registered
command with a headless path, and listing SHALL report the full field layout. The cache SHALL have
documented limits on records and distinct items, reporting an error naming the limit.

#### Scenario: Building a pivot table headless

- **WHEN** an automation client creates a pivot table over a table and assigns fields to areas
- **THEN** the pivot table is created and its computed output is reported

#### Scenario: Listing the layout

- **WHEN** an automation client reads a pivot table
- **THEN** it receives the source, the field assignments with order, the aggregations, the display
  variants and the filters

#### Scenario: Cache limit is named

- **WHEN** a source exceeds the documented record or distinct-item limit
- **THEN** creation fails naming the limit rather than attempting the cache

#### Scenario: External data sources are refused honestly

- **WHEN** a file's pivot table references an external data connection
- **THEN** it is reported as an unsupported source with its location, and is not silently rebuilt
  from nothing
