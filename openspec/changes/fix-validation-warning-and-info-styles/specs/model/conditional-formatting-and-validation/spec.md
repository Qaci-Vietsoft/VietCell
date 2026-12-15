# Spec Delta

## MODIFIED Requirements

### Requirement: Validation rules restrict what a cell accepts
A cell MAY carry a validation rule restricting its value, and SHALL state one of three error
styles: Stop, Warning or Information.

#### Scenario: A blocking rule refuses an entry
- **WHEN** a value failing a Stop-style rule is entered
- **THEN** the write is refused and the cell keeps its previous value

#### Scenario: A warning rule allows an override
- **WHEN** a value failing a Warning-style rule is entered
- **THEN** the write succeeds and the result carries a warning naming the cell, rather than
  succeeding silently

#### Scenario: A list rule offers its values
- **WHEN** a cell carries a list-kind validation rule
- **THEN** its allowed values are offered to the user for selection

#### Scenario: An information rule allows an override with its own wording
- **WHEN** a value failing an Information-style rule is entered
- **THEN** the write succeeds and the result carries a warning with wording distinct from the
  Warning style's, naming the cell
