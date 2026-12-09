# analysis/what-if Specification

## Purpose

Answers the question "what input would give me this answer" — by solving for a single cell, by
tabulating a formula across one or two varying inputs, by saving named sets of inputs, and by
optimizing under constraints.

## Requirements

### Requirement: Goal seeking solves one input for a target result

Goal seeking SHALL take a formula cell, a target value and one input cell, and SHALL find an input
value that brings the formula to the target within a documented tolerance. It SHALL report the
iterations used and whether it converged, and SHALL NOT leave a non-converged value in place
without saying so.

#### Scenario: A solvable case converges

- **WHEN** goal seeking is run on a monotonic formula with a reachable target
- **THEN** the input cell holds a value bringing the formula within the documented tolerance, and
  the result reports convergence and the iteration count

#### Scenario: Non-convergence is reported and reversible

- **WHEN** the target is unreachable
- **THEN** the result reports non-convergence, names the closest value found, and the user can
  accept it or restore the original input

#### Scenario: Automation must choose explicitly

- **WHEN** an automation client runs goal seeking that does not converge
- **THEN** the result is a non-success outcome, and the input cell is restored unless the caller
  asked to keep the closest value

#### Scenario: A non-formula target is refused

- **WHEN** goal seeking targets a cell that holds no formula, or an input cell the formula does not
  depend on
- **THEN** the command fails explaining which, in the interface language

### Requirement: Data tables tabulate a formula over one or two varying inputs

A one-variable data table SHALL compute a formula for each value in a row or column of inputs; a
two-variable data table SHALL compute one formula over a row and a column of inputs. Results
SHALL fill the table's interior and SHALL recompute when the formula or the inputs change.

#### Scenario: One-variable table fills its column

- **WHEN** a one-variable data table is created over a column of input values
- **THEN** each row holds the formula's result for its input

#### Scenario: Two-variable table fills its grid

- **WHEN** a two-variable data table is created over a row and a column of inputs
- **THEN** each interior cell holds the formula's result for that pair

#### Scenario: Results recompute on change

- **WHEN** the formula the table references is edited
- **THEN** the table's results recompute

#### Scenario: An erroring combination is reported per cell

- **WHEN** one input combination makes the formula error
- **THEN** that cell holds the error and the rest are computed

### Requirement: Scenarios save and restore named sets of input values

A scenario SHALL be a named set of values for a chosen set of changing cells, with an optional
comment. Showing a scenario SHALL write its values into those cells as one undoable step, and a
summary report SHALL compare scenarios against chosen result cells.

#### Scenario: Showing a scenario is one undo step

- **WHEN** a scenario with five changing cells is shown and the user undoes once
- **THEN** all five cells return to their previous values

#### Scenario: Summary report compares scenarios

- **WHEN** a summary is produced over three scenarios and two result cells
- **THEN** a new sheet shows each scenario's changing values and the resulting values, with
  translated headings

#### Scenario: A scenario referring to deleted cells is reported

- **WHEN** a changing cell of a saved scenario has been deleted
- **THEN** the scenario is reported as broken and showing it fails rather than writing to the wrong
  cells

#### Scenario: Vietnamese scenario names and comments round-trip

- **WHEN** a scenario is named and commented in Vietnamese, saved and reopened
- **THEN** both are unchanged

### Requirement: The optimizer maximizes or minimizes an objective under constraints

A constrained optimizer SHALL take an objective cell, a goal of maximize, minimize or a target
value, a set of variable cells, and constraints including bounds, equalities, inequalities,
integer and binary restrictions. It SHALL report the solution, the objective value, and whether
the constraints are satisfied.

#### Scenario: A linear problem is solved

- **WHEN** the optimizer is run on a linear objective with linear constraints and a feasible
  region
- **THEN** the variable cells hold a solution satisfying every constraint, and the result reports
  the objective value

#### Scenario: Integer restrictions are honoured

- **WHEN** a variable is restricted to integers
- **THEN** the reported solution's value for it is an integer

#### Scenario: Constraint violation is never reported as success

- **WHEN** the returned solution violates a constraint beyond the documented tolerance
- **THEN** the result reports the violation naming the constraint, and is not a success

### Requirement: The optimizer reports its method, its limits and its failure modes

The optimizer SHALL document its method and its stopping criteria, and SHALL distinguish in its
result: an optimum found, a feasible solution found but optimality not proven, no feasible
solution found, the iteration or time limit reached, and the model being outside the method's
scope. It SHALL NOT present any of the latter as an optimum.

#### Scenario: Infeasible model is named as infeasible

- **WHEN** the constraints cannot all be satisfied
- **THEN** the result says no feasible solution was found, and the variable cells are restored

#### Scenario: Limit reached is distinguished from optimal

- **WHEN** the iteration or time limit stops the search with a feasible solution in hand
- **THEN** the result says the limit was reached and optimality is not proven

#### Scenario: Out-of-scope model is refused

- **WHEN** the model's structure is outside the documented scope of the available methods
- **THEN** the result says so rather than returning a local result as though it were optimal

#### Scenario: The method is documented

- **WHEN** the documentation is compared against the implemented stopping criteria and tolerances
- **THEN** a test asserts they match

### Requirement: Optimizer reports are produced on request

The optimizer SHALL be able to produce, on a new sheet, an answer report listing the objective and
each variable and constraint with its final value and slack, and a sensitivity report where the
method supports one. A report the method cannot produce SHALL be refused with a reason.

#### Scenario: Answer report lists constraints and slack

- **WHEN** an answer report is requested after a successful run
- **THEN** a sheet lists the objective, each variable's initial and final value, and each
  constraint's value, status and slack, with translated headings

#### Scenario: Unsupported report is refused with a reason

- **WHEN** a sensitivity report is requested for a model whose method does not support one
- **THEN** the command fails saying why, rather than producing an empty or meaningless sheet

### Requirement: What-if models are saved with the workbook

Goal-seek settings are transient, but scenarios, data table definitions and optimizer models —
objective, variables, constraints and options — SHALL be stored in the workbook and SHALL survive
a save and reopen. Several named optimizer models SHALL be storable per sheet.

#### Scenario: Optimizer model survives a round trip

- **WHEN** a workbook with a saved optimizer model is saved and reopened
- **THEN** the objective, variables, constraints and options are unchanged and the model runs

#### Scenario: Data table definition survives

- **WHEN** a workbook containing a two-variable data table is saved and reopened
- **THEN** the table recomputes to the same results

#### Scenario: Models follow structural edits

- **WHEN** rows are inserted inside a range an optimizer model's constraints reference
- **THEN** the model's references are adjusted, and a fully deleted reference leaves the model
  reported as broken rather than silently changed

### Requirement: What-if operations are commands available headless and bounded

Goal seeking, data tables, scenarios and the optimizer SHALL each be registered commands with
headless paths, with documented limits on variables, constraints, iterations and time, and SHALL
report the limit reached rather than running unbounded.

#### Scenario: Optimizer from automation

- **WHEN** an automation client defines and runs an optimizer model
- **THEN** the outcome, the objective value and the variable values are reported, with
  non-convergence reported as a non-success outcome

#### Scenario: Time limit is enforced and reported

- **WHEN** a run exceeds the documented time limit
- **THEN** it stops, the result says the time limit was reached, and the session stays responsive

#### Scenario: Variable and constraint limits are named

- **WHEN** a model exceeds the documented variable or constraint count
- **THEN** the command fails naming the limit before starting the search
