## MODIFIED Requirements

### Requirement: Validation rules restrict what a cell accepts

A cell MAY carry a validation rule restricting its value: a numeric or date range, a length
range, a list of allowed values from a literal list or a range, or a formula that must evaluate
to true. A rule SHALL state whether it blocks the entry or only warns.

#### Scenario: A blocking rule refuses an entry

- **WHEN** a value outside a blocking numeric range is typed
- **THEN** the entry is refused, the cell keeps its previous value, and the error message is shown

#### Scenario: A warning rule allows an override

- **WHEN** a value failing a warning rule is typed
- **THEN** the user is warned and may confirm, and confirming stores the value

#### Scenario: A list rule offers its values

- **WHEN** a cell carries a list rule sourced from a range of Vietnamese labels
- **THEN** the cell offers those labels for selection and accepts only them

#### Scenario: A custom formula rule is evaluated with the new value

- **WHEN** a blocking rule on A1:A10 uses the formula `=A1<=B1`, B2 holds 5, and 7 is entered into A2
  by typing, by the command line or by paste
- **THEN** the entry is refused, while 3 is accepted, because the formula is evaluated for A2 (as
  `A2<=B2`) with the new value in place; a rule whose formula gives an error refuses the entry too

### Requirement: Validation applies to every path that writes a cell

Validation SHALL be enforced for typed entry, paste, fill and automation writes alike. A path
that bypasses validation SHALL do so only when explicitly asked, and SHALL report that it did.

#### Scenario: Paste is validated

- **WHEN** values violating a blocking rule are pasted over validated cells
- **THEN** the paste reports which cells were rejected and does not store the invalid values

#### Scenario: Automation write is validated

- **WHEN** an automation client writes a value violating a blocking rule
- **THEN** the command fails naming the rule and the cell

#### Scenario: Explicit bypass is reported

- **WHEN** a command is explicitly asked to write without validation
- **THEN** it writes and its result states that validation was bypassed

#### Scenario: Fill is validated

- **WHEN** a value violating a blocking rule is filled down or right over validated cells
- **THEN** the cells that would violate the rule keep their previous values and the result names them;
  if no cell could be written, the fill fails and adds no undo step

#### Scenario: A paste writes the valid cells and reports the rest

- **WHEN** a block of values, some valid and some violating a blocking rule, is pasted over validated
  cells
- **THEN** the valid values are stored, the violating cells keep their previous values, and the result
  lists the rejected cells; with a warning or information rule all values are stored and the result
  warns which cells violate it
