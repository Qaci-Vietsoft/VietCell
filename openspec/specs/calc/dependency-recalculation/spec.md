# calc/dependency-recalculation Specification

## Purpose

Recalculates only what a change affects, in an order where every formula sees its inputs already
computed, so editing one cell in a large model updates the dependent cells quickly and
predictably.

## Requirements

### Requirement: A dependency graph records what each formula reads

The engine SHALL maintain, per workbook, a graph from each formula cell to the cells, ranges,
names and tables it reads, and SHALL update that graph when a formula is entered, edited, copied,
moved or deleted.

#### Scenario: Entering a formula records its inputs

- **WHEN** a formula referencing two cells is entered
- **THEN** both cells are recorded as its dependencies

#### Scenario: Editing a formula updates its inputs

- **WHEN** a formula is edited to reference a different cell
- **THEN** the old dependency is removed and the new one recorded

#### Scenario: Deleting a formula removes its edges

- **WHEN** a formula cell's content is cleared
- **THEN** it has no dependencies and is no longer a dependent of anything

### Requirement: Range dependents are tracked without enumerating cells

A formula depending on a range SHALL be recorded against the range rather than against each cell
in it, so a formula aggregating a whole column costs one edge, and writing into that column marks
it dirty.

#### Scenario: Whole-column aggregate costs one edge

- **WHEN** a formula aggregates an entire column
- **THEN** the graph holds one range dependency, not one per cell, which a memory assertion
  demonstrates

#### Scenario: Writing inside the range marks the dependent dirty

- **WHEN** a value is written anywhere in that column
- **THEN** the aggregating formula is marked for recalculation

#### Scenario: Writing outside the range does not

- **WHEN** a value is written in a different column
- **THEN** the aggregating formula is not marked

### Requirement: Only dependents of a change are recalculated

Changing a cell SHALL mark its direct and transitive dependents dirty and SHALL recalculate only
those. Cells unaffected by the change SHALL keep their cached values and SHALL NOT be
re-evaluated.

#### Scenario: Unaffected formulas are not re-evaluated

- **WHEN** one cell is changed in a workbook of many independent formulas
- **THEN** a counter shows only its dependents were evaluated

#### Scenario: Transitive dependents update

- **WHEN** a cell feeds a formula that feeds another formula
- **THEN** changing the cell updates both formulas

#### Scenario: Recalculation is benchmarked

- **WHEN** the recalculation benchmark runs on the documented model sizes
- **THEN** it records a baseline that later changes are compared against

### Requirement: Evaluation order is topological

Dirty cells SHALL be evaluated in an order where each formula's dependencies are evaluated first.
The result of a recalculation SHALL NOT depend on the order cells were edited or stored in.

#### Scenario: A chain evaluates in order

- **WHEN** a chain of dependent formulas is recalculated
- **THEN** each is evaluated after its input, and the final value is correct in one pass

#### Scenario: Result is independent of insertion order

- **WHEN** the same model is built in two different cell orders and recalculated
- **THEN** every value matches between the two workbooks

### Requirement: Volatile functions recalculate on every pass

A function documented as volatile — one reading the clock, the random source, or
environment-dependent state — SHALL cause its formula to be dirty on every recalculation,
together with that formula's dependents.

#### Scenario: A clock-reading formula updates each pass

- **WHEN** a recalculation runs twice with the clock advancing
- **THEN** the volatile formula's value changes on the second pass

#### Scenario: Volatility propagates to dependents

- **WHEN** a formula depends on a volatile one
- **THEN** it is recalculated on every pass as well

#### Scenario: Volatility is declared, not inferred

- **WHEN** the function catalogue is inspected
- **THEN** each volatile function is marked, and a test asserts no undeclared function reads the
  clock or the random source

### Requirement: Circular references are detected and reported, not looped

A dependency cycle SHALL be detected before evaluation loops, and every cell in the cycle SHALL
be reported with a translated message and given a documented value. The session SHALL remain
responsive.

#### Scenario: A direct self-reference is caught

- **WHEN** a formula references its own cell
- **THEN** the cycle is reported naming that cell, and the session does not hang

#### Scenario: An indirect cycle lists its members

- **WHEN** three formulas reference each other in a loop
- **THEN** all three are reported as participating in the cycle

#### Scenario: Message is translated, references are not

- **WHEN** a cycle is reported with the interface language set to Vietnamese
- **THEN** the message is Vietnamese and the cell references it names are unchanged

### Requirement: Iterative calculation makes deliberate cycles usable

A workbook setting SHALL allow iterative calculation with a maximum iteration count and a
maximum change threshold. With it enabled, a cycle SHALL be evaluated repeatedly until either
limit is met, and the result SHALL report which limit stopped it.

#### Scenario: Convergence stops on the change threshold

- **WHEN** a converging cycle is calculated iteratively
- **THEN** iteration stops once the largest change falls below the threshold, and the result says
  so

#### Scenario: Non-convergence stops on the iteration limit

- **WHEN** a non-converging cycle is calculated iteratively
- **THEN** iteration stops at the maximum count, and the result reports that the limit was
  reached rather than presenting the values as converged

#### Scenario: Setting is off by default

- **WHEN** a new workbook is created
- **THEN** iterative calculation is off and a cycle is reported as an error

### Requirement: Calculation mode is explicit and reportable

A workbook SHALL support automatic and manual calculation modes, and in manual mode SHALL report
that values are stale until a recalculation is requested. A full-recalculation command SHALL
re-evaluate every formula regardless of dirty state.

#### Scenario: Manual mode shows staleness

- **WHEN** calculation is manual and a referenced cell changes
- **THEN** the dependent values are marked stale in the interface and in automation results

#### Scenario: Full recalculation ignores the cache

- **WHEN** a full recalculation is requested
- **THEN** every formula is re-evaluated, which a counter demonstrates

#### Scenario: Automation can set and read the mode

- **WHEN** an automation client sets manual mode and reads it back
- **THEN** the mode is reported as manual

### Requirement: Graph operations are bounded and never panic

The graph SHALL impose documented limits on dependency count per formula and on total edges, and
SHALL report an error naming the limit when one is exceeded. Building, updating and traversing the
graph SHALL NOT panic or overflow the stack on any workbook, including one with very deep chains.

#### Scenario: A very deep chain traverses without overflow

- **WHEN** a dependency chain at the documented maximum depth is recalculated
- **THEN** it completes, or reports the depth limit, without overflowing the stack

#### Scenario: Edge limit is reported

- **WHEN** a workbook would exceed the documented total edge limit
- **THEN** the operation fails naming the limit and the workbook stays consistent
