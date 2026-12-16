# Spec Delta

## MODIFIED Requirements

### Requirement: Validation rules restrict what a cell accepts

A cell MAY carry a validation rule restricting its value: a numeric range (optionally restricted
to whole numbers), a date range, a time range, a length range, a list of allowed values from a
literal list or a range, or a formula that must evaluate to true. A rule SHALL state one of three
levels: it blocks the entry, it warns but allows an override, or it is informational only and
never blocks.

#### Scenario: A blocking rule refuses an entry

- **WHEN** a value outside a blocking numeric range is typed
- **THEN** the entry is refused, the cell keeps its previous value, and the error message is shown

#### Scenario: A warning rule allows an override

- **WHEN** a value failing a warning rule is typed
- **THEN** the user is warned and may confirm, and confirming stores the value

#### Scenario: An informational rule never blocks

- **WHEN** a value failing an informational-only rule is typed
- **THEN** the value is stored without requiring confirmation, and the violation is reported for
  information

#### Scenario: A list rule offers its values

- **WHEN** a cell carries a list rule sourced from a range of Vietnamese labels
- **THEN** the cell offers those labels for selection and accepts only them

#### Scenario: An integer rule rejects a fraction

- **WHEN** a cell carries a whole-number rule bounded between 1 and 10 and a value of 5.5 is typed
- **THEN** the entry is refused as not a whole number, distinct from a decimal rule with the same
  bounds, which would accept it
