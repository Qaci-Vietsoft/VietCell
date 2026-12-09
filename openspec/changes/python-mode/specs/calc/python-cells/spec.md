# Spec Delta

## Purpose

Lets a cell compute its value with a few lines of Python over ranges the author names, so analysis
that a formula cannot express stays inside the sheet and recalculates like everything else.

## ADDED Requirements

### Requirement: A Python cell is cell content that returns one value

A cell MAY hold Python source instead of a formula. Its result SHALL be converted to an ordinary
cell value — blank, number, text, logical or error — and SHALL be readable by other formulas exactly
as any value is. A result that cannot be converted SHALL become an error with a stated reason.

#### Scenario: A returned number is an ordinary value

- **WHEN** a Python cell returns a number and another formula references it
- **THEN** the formula reads that number with no special handling

#### Scenario: An unconvertible result is an error with a reason

- **WHEN** a Python cell returns an object that has no cell-value equivalent
- **THEN** the cell holds an error stating that the result could not be converted

#### Scenario: Returning a sequence spills, or is refused as documented

- **WHEN** a Python cell returns a rectangular sequence of values
- **THEN** the documented behaviour applies — spilling as a dynamic array with the existing spill
  rules, or being refused — and the documentation states which

#### Scenario: Python source round-trips

- **WHEN** a workbook with Python cells is saved and reopened
- **THEN** each cell's source text is unchanged

### Requirement: Inputs are declared ranges, and nothing else is reachable

A Python cell SHALL receive its inputs from ranges its author declares, bound to named variables.
The code SHALL have no other access to the workbook: it cannot read an undeclared cell, write any
cell, or call a command.

#### Scenario: Declared inputs arrive as values

- **WHEN** a Python cell declares a range as an input
- **THEN** the code receives that range's values in the documented shape

#### Scenario: An undeclared cell is unreachable

- **WHEN** the code attempts to reach a cell outside its declared inputs
- **THEN** the attempt fails inside the sandbox and the cell reports the error

#### Scenario: Writing is impossible

- **WHEN** the code attempts to set a cell value or invoke a command
- **THEN** no such interface exists, which a test asserts over the exposed surface

#### Scenario: Declared inputs are the dependency edges

- **WHEN** a declared input range changes
- **THEN** the Python cell is marked dirty and recalculated, like any formula reading that range

### Requirement: Python cells participate in recalculation like formulas

A Python cell SHALL be a node in the dependency graph, evaluated in topological order with its
inputs computed first, marked dirty when an input changes, and included in cycle detection. It
SHALL be treated as non-volatile unless the author declares otherwise.

#### Scenario: Order is respected

- **WHEN** a Python cell reads a formula cell that reads another Python cell
- **THEN** all three evaluate in dependency order in one pass

#### Scenario: A cycle through a Python cell is detected

- **WHEN** a Python cell's declared input range contains its own cell
- **THEN** the cycle is reported naming the cells, and nothing loops

#### Scenario: Unaffected Python cells are not re-run

- **WHEN** an unrelated cell changes
- **THEN** Python cells whose inputs did not change are not executed, which a counter demonstrates

#### Scenario: Declared volatility re-runs every pass

- **WHEN** a Python cell is declared volatile
- **THEN** it executes on every recalculation together with its dependents

### Requirement: A cell that did not run says so, and is never shown as a value

A Python cell that has not executed — because the mode is off, consent was not given, the runtime is
unavailable, or a limit was reached — SHALL display a distinct not-run state, SHALL NOT display its
last cached value as though current, and SHALL report the reason.

#### Scenario: Mode off shows the not-run state

- **WHEN** a workbook with Python cells is opened with the mode off
- **THEN** each such cell shows the not-run state with the reason, not a number

#### Scenario: A cached value is not passed off as current

- **WHEN** such a workbook carries values from a previous run
- **THEN** those values are shown as stale and marked, or withheld, as documented — never as the
  current result

#### Scenario: Dependents of a not-run cell report the same

- **WHEN** a formula reads a Python cell that did not run
- **THEN** it reports the dependency on an unrun cell rather than computing from a stale value

#### Scenario: Automation sees the state

- **WHEN** an automation client reads such a cell
- **THEN** it receives the not-run state and the reason, not a plain value

### Requirement: Failures report the error and the line

A Python cell whose code raises, times out, exceeds memory, or produces too much output SHALL hold
an error carrying the kind of failure, the message and the line number in the cell's source, and
SHALL leave no partial result.

#### Scenario: An exception reports its line

- **WHEN** the code raises on its third line
- **THEN** the cell reports the exception type, the message and line three

#### Scenario: A timeout is distinguishable from an exception

- **WHEN** the code exceeds the documented time limit
- **THEN** the cell reports a timeout naming the limit, distinctly from a raised error

#### Scenario: No partial result is written

- **WHEN** a failure occurs after the code has computed intermediate values
- **THEN** the cell holds the error and nothing else changed

#### Scenario: The error text is translated around the Python message

- **WHEN** the failure is shown with the interface language set to Vietnamese
- **THEN** VietCell's framing is Vietnamese while the Python exception message is unchanged

### Requirement: The available library surface is a declared list

VietCell SHALL declare which Python modules a cell may use. A module outside the list SHALL be
unavailable, and an attempt to use one SHALL fail naming the module. There SHALL be no mechanism to
add a module from inside a workbook.

#### Scenario: The list is enumerable

- **WHEN** the available modules are listed
- **THEN** every permitted module is reported

#### Scenario: An unlisted module fails by name

- **WHEN** the code imports a module outside the list
- **THEN** the cell reports that the module is unavailable, naming it

#### Scenario: A workbook cannot extend the list

- **WHEN** a workbook's content attempts to add a module or a path
- **THEN** nothing is added and the attempt is reported

### Requirement: Python cells are editable and auditable like formulas

A Python cell's source SHALL be editable in a code editor with the cell's content, SHALL be findable
by search in formulas, SHALL be listable with its declared inputs, and SHALL be reported by the
workbook inspection report as executable content the workbook carries.

#### Scenario: Search in formulas finds Python source

- **WHEN** the user searches formulas for a term appearing in Python source
- **THEN** the cell is found

#### Scenario: Inputs are listable

- **WHEN** an automation client lists a sheet's Python cells
- **THEN** each is reported with its cell, its declared inputs and its current state

#### Scenario: Inspection names it as executable content

- **WHEN** the workbook inspection report runs
- **THEN** Python cells are listed as executable content the workbook carries

#### Scenario: Editing is one undo step

- **WHEN** a Python cell's source is edited and the user undoes
- **THEN** the previous source returns in one step
