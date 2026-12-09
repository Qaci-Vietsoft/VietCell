# calc/formula-printing Specification

## Purpose

Turns a parsed formula back into text, in the notation and dialect the caller asks for, so the
formula bar, the file writers, the command line and the agent interface never disagree about how
a formula is written.

## Requirements

### Requirement: Printing round-trips with parsing

Printing a parsed formula and parsing the result SHALL yield an equivalent syntax tree. Round
-tripping SHALL preserve parentheses that affect evaluation, reference anchoring, text literal
escaping, and array constant shape.

#### Scenario: Round trip preserves meaning

- **WHEN** any formula in the test corpus is parsed, printed and parsed again
- **THEN** the two syntax trees are equivalent

#### Scenario: Anchoring survives the round trip

- **WHEN** a formula with mixed absolute and relative references is printed and reparsed
- **THEN** every reference keeps the same anchoring

#### Scenario: Redundant parentheses may be dropped

- **WHEN** a formula contains parentheses that do not change evaluation
- **THEN** printing may omit them, and the reparsed tree is still equivalent

### Requirement: Notation is chosen by the caller

A formula SHALL print in A1 or R1C1 notation at the caller's choice. R1C1 printing SHALL take a
base cell and express relative components as offsets from it.

#### Scenario: The same formula in both notations

- **WHEN** a formula with relative references is printed in A1 and in R1C1 from its own cell
- **THEN** both texts describe the same references, the second as offsets

#### Scenario: R1C1 without a base is refused

- **WHEN** R1C1 printing is requested with no base cell and the formula has relative references
- **THEN** printing fails saying a base cell is required, rather than guessing one

### Requirement: Dialect controls separators and decimal marks

Printing SHALL take a dialect that supplies the argument separator, the array row and column
separators and the decimal separator. The interchange dialect SHALL be used for storage and
files; a locale dialect SHALL be used for display.

#### Scenario: Display dialect under vi-VN

- **WHEN** a stored formula is printed for display with the vi-VN dialect
- **THEN** its function arguments are separated by semicolons and its numeric literals use comma
  decimals

#### Scenario: Interchange dialect for saving

- **WHEN** the same formula is printed for a file
- **THEN** its arguments are separated by commas and its literals use decimal points

#### Scenario: One formula, two surfaces, no drift

- **WHEN** the formula bar and the file writer print the same formula
- **THEN** both call the same printer with different dialects, and a test asserts the only
  difference is the separators

### Requirement: Names, structured references and sheet names print correctly

Printing SHALL emit defined names as written, structured references with their table and column
names, and sheet names quoted when they need it with embedded apostrophes doubled.

#### Scenario: Vietnamese sheet name is quoted when needed

- **WHEN** a reference to a sheet whose Vietnamese name contains spaces is printed
- **THEN** the sheet name is wrapped in apostrophes and reparses to the same reference

#### Scenario: Structured reference keeps its column label

- **WHEN** a structured reference to a Vietnamese column label is printed
- **THEN** the label appears as stored, with any required bracketing

### Requirement: An unresolvable reference prints as an error, not as a guess

A reference that has become invalid SHALL print as the reference-error text rather than as a
plausible address, so a user is never shown a reference the formula does not hold.

#### Scenario: Deleted range prints as an error

- **WHEN** a formula's referenced rows have been deleted and the formula is printed
- **THEN** the reference appears as the reference-error text

#### Scenario: Reparsing the error text keeps the error

- **WHEN** that printed text is parsed again
- **THEN** the reference is still the reference error, not a new address

### Requirement: Printing is bounded and never panics

Printing SHALL impose a documented output size limit and SHALL return an error when a tree would
exceed it. No syntax tree, including a maximally nested one, SHALL cause a panic or a stack
overflow while printing.

#### Scenario: Maximally nested tree prints or errors

- **WHEN** a tree at the parser's maximum nesting depth is printed
- **THEN** printing succeeds or returns a size error, without recursing past the stack

#### Scenario: Output limit is reported

- **WHEN** printing would exceed the documented output limit
- **THEN** it fails naming the limit rather than returning truncated text
