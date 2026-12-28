## MODIFIED Requirements

### Requirement: A name refers to a range, a constant or a formula

A name's definition SHALL be a reference, a constant value, or a formula. A name whose definition
cannot be resolved SHALL be kept rather than deleted, and formulas using it SHALL report the
unknown-name error.

#### Scenario: A name holding a constant

- **WHEN** a name is defined as a numeric constant and used in a formula
- **THEN** the formula evaluates using that constant

#### Scenario: A broken name is kept and reported

- **WHEN** the sheet a name refers to is deleted
- **THEN** the name remains with a reference error in its definition, formulas using it report the
  unknown-name error, and the name manager shows it as broken

#### Scenario: Renaming a name updates formulas

- **WHEN** a name in use is renamed
- **THEN** every formula referring to it is updated to the new spelling in one undo step

#### Scenario: A named lambda is defined from parameters and a body

- **WHEN** a user defines a named lambda by giving a name, a list of parameter names and a body
  written in the active locale's formula form, with the parameters separated by the locale's list
  separator, by commas or by spaces
- **THEN** the name is defined as a lambda with those parameters in that order, a formula calling
  it with matching arguments evaluates the body (under vi-VN, name `Cong`, parameters `a;b`, body
  `a+b*2` makes `=Cong(1;2)` give 5), and a single parameter or no parameter works the same way

