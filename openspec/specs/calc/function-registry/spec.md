# calc/function-registry Specification

## Purpose

Declares every worksheet function in one enumerable registry with its arity, argument shapes and
volatility, and fixes the argument-handling rules all functions inherit, so hundreds of functions
behave consistently instead of each inventing its own treatment of blanks and errors.

## Requirements

### Requirement: Every function is declared in one registry

A function SHALL be declared with its interchange name, its category, its argument list, its
return shape, whether it is volatile, and a translatable description with per-argument help. The
registry SHALL be enumerable at run time and SHALL be the only source the interface, the command
line and the agent interface read.

#### Scenario: Registry is enumerable

- **WHEN** the catalogue is listed at run time
- **THEN** every function is reported with its name, category, arguments and description

#### Scenario: Duplicate declarations are rejected

- **WHEN** two declarations share a function name
- **THEN** a test fails naming the duplicate, rather than one silently winning

#### Scenario: One catalogue for every surface

- **WHEN** the interface, the command line and the agent interface each list functions
- **THEN** all three report the same set, which a test asserts

### Requirement: Function names are an interchange contract and are not translated

A function's name SHALL be its interchange name in every locale, including vi-VN. Entry SHALL
accept the name case-insensitively and store it in its canonical case. Descriptions and argument
help SHALL be translated; names SHALL NOT be.

#### Scenario: Vietnamese interface uses interchange names

- **WHEN** a user with the interface language set to Vietnamese types a function name
- **THEN** the interchange name is accepted and the formula is stored with it

#### Scenario: Case is normalized on entry

- **WHEN** a function name is typed in lower case
- **THEN** the stored formula holds the canonical case

#### Scenario: Help is translated alongside the untranslated name

- **WHEN** a function's help is shown with the interface language set to Vietnamese
- **THEN** its description and argument help are Vietnamese and its name is unchanged

### Requirement: Arity covers required, optional and repeating arguments

A declaration SHALL state each argument as required, optional, or the start of a repeating group,
with a documented maximum count. A call with too few or too many arguments SHALL fail at parse
time with a message naming the function and the expected count.

#### Scenario: Too few arguments is a parse-time error

- **WHEN** a function requiring two arguments is called with one
- **THEN** entry fails naming the function and the expected count, and the cell keeps its content

#### Scenario: Repeating group accepts many arguments

- **WHEN** a function with a repeating group is called with eight arguments
- **THEN** it parses and receives them in order

#### Scenario: Exceeding the maximum is reported

- **WHEN** a repeating group is called beyond its documented maximum
- **THEN** entry fails naming the maximum

### Requirement: An omitted middle argument differs from an omitted trailing one

An argument omitted by leaving its position empty between separators SHALL be passed as omitted,
distinct from a blank value and from not being supplied at all. A trailing argument not supplied
SHALL take its documented default.

#### Scenario: Empty middle position is omitted, not zero

- **WHEN** a three-argument call leaves the middle position empty
- **THEN** the function receives that argument as omitted and applies its documented behaviour
  for omission, which is not necessarily zero

#### Scenario: Trailing omission takes the default

- **WHEN** an optional trailing argument is not supplied
- **THEN** the function receives its documented default

#### Scenario: A blank cell is not an omission

- **WHEN** an argument is a reference to a blank cell
- **THEN** the function receives a blank value, not an omission

### Requirement: Argument shape is declared and enforced by the engine

Each argument SHALL declare the shape it takes — a scalar value, a reference, a range of values,
or an array — and the engine SHALL deliver that shape, coercing or erroring before the function
body runs. A function body SHALL NOT perform its own coercion of a declared scalar argument.

#### Scenario: Declared scalar receives a coerced value

- **WHEN** a scalar numeric argument is given a single-cell reference holding locale-parsable text
- **THEN** the function receives a number, coerced by the engine

#### Scenario: Declared reference receives the reference

- **WHEN** a reference argument is given a range
- **THEN** the function receives the reference, not flattened values

#### Scenario: Shape violation errors before the body

- **WHEN** a scalar numeric argument is given text that does not parse
- **THEN** the call yields the wrong-value-type error and the function body is not entered

### Requirement: Range arguments and direct arguments treat non-numbers differently

In an argument that is a range, text and logical values SHALL be ignored by numeric aggregation
rather than coerced, and blanks SHALL be ignored. In a direct scalar argument, text that parses
coerces and a logical coerces. Errors inside a range SHALL propagate.

#### Scenario: Text in a range is ignored

- **WHEN** a numeric aggregation reads a range containing numbers and text
- **THEN** only the numbers contribute

#### Scenario: Logical in a range is ignored but coerces when direct

- **WHEN** the same aggregation receives a logical inside a range, and separately as a direct
  argument
- **THEN** the range case ignores it and the direct case counts it as one or zero

#### Scenario: An error inside a range propagates

- **WHEN** an aggregated range contains an error value
- **THEN** the result is that error

#### Scenario: Blanks are ignored, not zero

- **WHEN** an averaging aggregation reads a range with blank cells
- **THEN** the blanks are excluded from both the sum and the count

### Requirement: Scalar functions lift over arrays automatically

A function declared with scalar arguments SHALL be applied element by element when given an array
or a multi-cell reference, producing an array of the broadcast shape, without the function body
knowing. A function declared to take a range or an array SHALL NOT be lifted.

#### Scenario: A scalar function lifts over a range

- **WHEN** a single-argument scalar function is given a range of ten cells
- **THEN** the result is a ten-element array

#### Scenario: Two array arguments broadcast

- **WHEN** a two-argument scalar function is given a row array and a column array
- **THEN** the result is the broadcast rectangle

#### Scenario: A range-taking function is not lifted

- **WHEN** an aggregation declared to take a range is given a range
- **THEN** it is called once and returns a single value

#### Scenario: Lifting preserves per-element errors

- **WHEN** one cell in the lifted range holds an error
- **THEN** the corresponding result element is that error and the rest are computed

### Requirement: Volatility and purity are declared and enforced

A function SHALL declare whether it is volatile. A non-volatile function SHALL NOT read the
clock, a random source, the filesystem, the network, or any environment state, and SHALL NOT
modify the workbook. A test SHALL enforce this rather than relying on review.

#### Scenario: Undeclared volatility fails a test

- **WHEN** a function reads the clock or a random source without declaring volatility
- **THEN** the purity test fails naming the function

#### Scenario: No function performs input or output

- **WHEN** the whole catalogue is exercised under a harness that fails on filesystem or network
  access
- **THEN** no function triggers it

#### Scenario: No function mutates the workbook

- **WHEN** the catalogue is exercised against a workbook
- **THEN** no cell, name, style or setting changes

### Requirement: Function implementations are bounded and never panic

A function SHALL return a value or an error for every input the engine can deliver, including
values at the grid bounds, maximum-size arrays, hostile text, and extreme numbers. A function
SHALL respect the engine's array-size and time limits rather than allocating or looping without
bound.

#### Scenario: Hostile input sweep covers the catalogue

- **WHEN** every function is called with the hostile-argument sweep (empty ranges, maximum arrays,
  one-megabyte text, infinities, subnormals, maximum and minimum serials)
- **THEN** each returns a value or an error, and none panics

#### Scenario: A function respects the array limit

- **WHEN** a function would produce an array larger than the documented limit
- **THEN** it returns the limit error rather than attempting the allocation

#### Scenario: An empty range is handled explicitly

- **WHEN** an aggregation receives a range with no numeric values
- **THEN** it returns the documented result for that case — a value or a named error — not zero by
  accident
