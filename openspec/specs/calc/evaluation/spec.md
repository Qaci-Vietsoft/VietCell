# calc/evaluation Specification

## Purpose

Turns a parsed formula into a value: resolving what each reference contributes, applying the
documented coercion and error rules, looking up names and tables, and handling the forms whose
arguments are not ordinary values.

## Requirements

### Requirement: Evaluation is deterministic and side-effect free

Evaluating a formula SHALL depend only on the workbook's state, the active locale and, for
functions documented as volatile, the clock or the random source. It SHALL NOT modify the
workbook, perform input or output, or depend on evaluation order among independent cells.

#### Scenario: Same state gives the same result

- **WHEN** a non-volatile formula is evaluated twice with no intervening change
- **THEN** both evaluations return the same value

#### Scenario: Evaluation does not write

- **WHEN** any formula in the corpus is evaluated
- **THEN** no cell, name, style or setting is modified

#### Scenario: Independent cells are order-insensitive

- **WHEN** two formulas with no dependency between them are evaluated in either order
- **THEN** both results are identical in each case

### Requirement: An operand is a value, a reference or an array

Evaluation SHALL distinguish three operand shapes: a single value, a reference to cells, and an
array. A function SHALL receive the shape its signature declares, and a reference SHALL be
resolved to values only when a value is required, so functions that need the reference itself
still receive it.

#### Scenario: A reference-taking function receives the reference

- **WHEN** a function documented to take a reference is given a range
- **THEN** it receives the reference, not a flattened list of values

#### Scenario: A value-taking function receives values

- **WHEN** a function documented to take a number is given a single-cell reference
- **THEN** it receives that cell's value coerced to a number

#### Scenario: An array operand keeps its shape

- **WHEN** a function receives an array constant of two rows by three columns
- **THEN** its argument has those dimensions

### Requirement: Coercion and error handling follow the value model

Evaluation SHALL apply the coercion rules and the error propagation order defined by the value
model, using the active locale where the rules are locale-dependent. A function documented to
inspect errors SHALL receive them rather than being short-circuited.

#### Scenario: Text operand coerces under the locale

- **WHEN** an arithmetic operation receives text that parses as a number in the active locale
- **THEN** it coerces and the arithmetic proceeds

#### Scenario: Error propagates in argument order

- **WHEN** an operation receives two error arguments
- **THEN** the result is the error of the first in evaluation order

#### Scenario: An error-inspecting function is not short-circuited

- **WHEN** a function documented to test for errors is given an erroring argument
- **THEN** it is called and returns its own result

### Requirement: Comparison and arithmetic operators have defined semantics

Arithmetic operators SHALL coerce their operands to numbers; concatenation SHALL coerce to text;
comparison SHALL use the value model's cross-kind ordering with case-insensitive, locale-collated
text comparison. Division by zero SHALL yield the division error, not infinity.

#### Scenario: Division by zero is an error value

- **WHEN** a formula divides by a cell holding zero
- **THEN** the result is the division error

#### Scenario: Text comparison is case-insensitive

- **WHEN** two Vietnamese words differing only in case are compared for equality
- **THEN** the result is true

#### Scenario: Overflow produces a number error

- **WHEN** an arithmetic result exceeds the representable range
- **THEN** the result is the invalid-number error rather than an infinity

### Requirement: Names and table references resolve at evaluation time

A defined name SHALL be resolved when the formula is evaluated, using sheet scope before workbook
scope, and a structured reference SHALL be resolved against the table's current range. An
unresolvable name SHALL yield the unknown-name error and an unresolvable structured reference the
reference error.

#### Scenario: Name resolves to its current definition

- **WHEN** a name's definition is changed and dependent formulas recalculate
- **THEN** they use the new definition

#### Scenario: Structured reference follows table growth

- **WHEN** a table gains rows and a formula aggregates one of its columns through a structured
  reference
- **THEN** the aggregate includes the new rows

#### Scenario: A deleted table errors its structured references

- **WHEN** a referenced table is deleted
- **THEN** structured references to it yield the reference error

### Requirement: Special forms control their own argument evaluation

Forms whose arguments must not all be evaluated eagerly — conditional selection, reference
construction from text, offsetting a reference, aggregating while respecting hidden rows, and
error-trapping wrappers — SHALL be evaluated as special forms that decide which arguments to
evaluate and in what shape.

#### Scenario: Only the taken branch is evaluated

- **WHEN** a conditional form's untaken branch would produce an error
- **THEN** the result is the taken branch's value and the error does not appear

#### Scenario: A reference built from text resolves at evaluation

- **WHEN** a form constructs a reference from a text address
- **THEN** it resolves against the workbook at evaluation time, and an invalid address yields the
  reference error

#### Scenario: An error-trapping wrapper substitutes its fallback

- **WHEN** a wrapper form's first argument evaluates to an error
- **THEN** the wrapper returns its fallback argument

### Requirement: Local bindings and user-defined lambdas evaluate correctly

A formula SHALL be able to bind local names to values for use within itself, and to define an
anonymous function with parameters that can be applied, including passing it to forms that call
it per element. A binding SHALL shadow an outer name of the same spelling within its scope only.

#### Scenario: A local binding is used twice without recomputation

- **WHEN** a formula binds an expensive expression to a local name and uses it twice
- **THEN** the result is correct, and the bound expression is evaluated once

#### Scenario: Shadowing is scoped

- **WHEN** a local binding uses the same spelling as a workbook-defined name
- **THEN** the local value applies inside the formula and the defined name is unaffected elsewhere

#### Scenario: A lambda applied per element

- **WHEN** an anonymous function is passed to a form that applies it to each element of a range
- **THEN** the result is an array of its results in the same shape

#### Scenario: Recursion is bounded and reported

- **WHEN** a lambda recurses beyond the documented depth
- **THEN** evaluation returns the invalid-number error naming the depth limit rather than
  overflowing the stack

### Requirement: Evaluation is bounded in time and memory and never panics

Evaluation SHALL impose documented limits on recursion depth, intermediate array size and total
cells produced, and SHALL return an error naming the limit when one is reached. No formula,
including hostile input, SHALL cause a panic, a stack overflow or an unbounded allocation.

#### Scenario: Oversized intermediate array is refused

- **WHEN** a formula would construct an intermediate array larger than the documented limit
- **THEN** it returns an error naming the limit

#### Scenario: Hostile formula corpus is safe

- **WHEN** the hostile-formula corpus is evaluated
- **THEN** every case returns a value or an error, and none panics or overflows the stack

#### Scenario: A long evaluation is interruptible

- **WHEN** a recalculation runs longer than the documented responsiveness threshold
- **THEN** it can be interrupted, leaving the workbook consistent with the values computed so far
  marked as needing recalculation
