# calc/dynamic-arrays Specification

## Purpose

Lets one formula return many values that fill the cells below and to the right of it, and defines
what happens when something is in the way, so a user writes one formula instead of copying it
down a thousand rows.

## Requirements

### Requirement: An array result spills from its anchor cell

A formula returning an array SHALL occupy a rectangle of cells starting at the formula's own cell.
Only the anchor SHALL hold the formula; the other cells SHALL hold its results and SHALL be
reported as part of the spill rather than as independent content.

#### Scenario: A column of results spills down

- **WHEN** a formula returning five values is entered in one cell
- **THEN** that cell and the four below show the five values, and only the first holds a formula

#### Scenario: Spilled cells are not independently editable

- **WHEN** a user types into a cell inside a spill range other than its anchor
- **THEN** the entry is refused with a translated explanation, and the spill is unchanged

#### Scenario: Deleting the anchor clears the spill

- **WHEN** the anchor cell's content is cleared
- **THEN** the whole spill range becomes blank

### Requirement: A blocked spill reports the obstruction

When any cell of the needed rectangle is non-empty and not part of this spill, the formula SHALL
yield the blocked-spill error and SHALL report where the obstruction is. The obstructing content
SHALL NOT be overwritten.

#### Scenario: Obstruction yields the spill error

- **WHEN** a value sits in a cell the spill would need
- **THEN** the anchor shows the blocked-spill error and the obstructing value is untouched

#### Scenario: Obstruction location is reported

- **WHEN** the user or an automation client asks why the spill is blocked
- **THEN** the first obstructing cell is named

#### Scenario: Clearing the obstruction restores the spill

- **WHEN** the obstructing content is deleted
- **THEN** the formula recalculates and the spill appears

#### Scenario: Spilling past the grid is also blocked

- **WHEN** a spill would extend beyond the grid's last row or column
- **THEN** the anchor shows the blocked-spill error naming the bound

### Requirement: Spill ranges resize as their results change

When a spilling formula's result changes shape, its spill range SHALL grow or shrink accordingly,
clearing cells it no longer occupies and reporting a blocked spill if growth is obstructed.

#### Scenario: Shrinking releases cells

- **WHEN** a spill of ten rows recalculates to three
- **THEN** the seven released cells become blank and are available again

#### Scenario: Growth into an obstruction blocks

- **WHEN** a spill of three rows recalculates to ten and a value sits in the seventh
- **THEN** the anchor shows the blocked-spill error and the previously spilled values are cleared

#### Scenario: Resize is one undo step with its trigger

- **WHEN** an edit causes a spill to resize and the user undoes
- **THEN** both the edit and the spill's previous shape are restored together

### Requirement: A spill range can be referenced as a whole

A formula SHALL be able to reference an entire spill range through a notation that names the
anchor, resolving to whatever the spill currently covers, so a dependent formula does not need to
be edited when the spill resizes.

#### Scenario: Reference follows the spill's size

- **WHEN** a formula aggregates a spill range by its anchor notation and the spill grows
- **THEN** the aggregate includes the new values without the formula being edited

#### Scenario: Reference to a non-spilling cell errors

- **WHEN** the anchor notation is used on a cell that does not spill
- **THEN** the result is the reference error

### Requirement: Scalar operations lift over arrays

An operator or a scalar function given an array SHALL be applied element by element, producing an
array of the same shape. Two arrays of different shapes SHALL be broadcast where one dimension is
1, and SHALL yield the wrong-value-type error where neither is.

#### Scenario: Operator lifts over a range

- **WHEN** a range of ten numbers is multiplied by a single number
- **THEN** the result is an array of ten products

#### Scenario: Row and column broadcast to a rectangle

- **WHEN** a one-row array is added to a one-column array
- **THEN** the result is a rectangle whose dimensions are the row's width by the column's height

#### Scenario: Incompatible shapes error

- **WHEN** a three-element array is added to a four-element array in the same orientation
- **THEN** the result is the wrong-value-type error

#### Scenario: Errors inside an array are preserved per element

- **WHEN** one element of a lifted operation is an error
- **THEN** the corresponding result element is that error and the others are computed

### Requirement: Implicit intersection applies only where documented

When a reference spanning several cells is used where a single value is required, and the context
is one the documented behaviour defines as implicit intersection, the value SHALL be taken from
the cell in the same row or column as the formula. Everywhere else, a multi-cell reference in a
scalar position SHALL lift into an array.

#### Scenario: Legacy context intersects

- **WHEN** a formula in a documented implicit-intersection context references a whole column
- **THEN** it uses the value from that column in its own row

#### Scenario: Modern context lifts instead

- **WHEN** a formula outside such a context references a whole column where a single value would
  fit
- **THEN** the result is an array that spills

#### Scenario: No matching row or column errors

- **WHEN** implicit intersection applies and the formula's row lies outside the referenced range
- **THEN** the result is the wrong-value-type error

### Requirement: Spill behaviour is available and reported headless

Entering a spilling formula, reading a spill's extent, and discovering why a spill is blocked
SHALL all be available through the command line and the agent interface, with the same outcomes
as the interface.

#### Scenario: Automation reads the spill extent

- **WHEN** an automation client reads a spilling formula's cell
- **THEN** the result reports the anchor's formula, the spill's range and its values

#### Scenario: Automation sees the block reason

- **WHEN** an automation client enters a formula whose spill is obstructed
- **THEN** the result is a blocked-spill outcome naming the obstructing cell, not a plain success

### Requirement: Array size limits are documented and enforced

A spill and an intermediate array SHALL each be bounded by a documented maximum cell count, and
exceeding it SHALL produce an error naming the limit rather than attempting the allocation.

#### Scenario: Oversized spill is refused

- **WHEN** a formula would spill more cells than the documented limit
- **THEN** the anchor holds an error naming the limit and no allocation is attempted

#### Scenario: Limit is stated in the documentation

- **WHEN** the documented limits are compared with the enforced constants
- **THEN** a test asserts they match
