## ADDED Requirements

### Requirement: A field prefilled from the selection is replaced by typing

When a parameter dialog fills a field from the current selection, the whole prefilled value SHALL
be selected whenever that field receives keyboard focus, including the initial focus given when the
dialog opens, so that typing replaces the suggestion instead of being appended to it.

#### Scenario: Typing into the initially focused prefilled field replaces it

- **GIVEN** cell A1 is selected
- **WHEN** a dialog whose first field is filled from the selection opens, the user types `B2:C3`
  without touching the pointer and confirms
- **THEN** the command runs with `B2:C3` for that field, not `A1B2:C3`

#### Scenario: Reaching a prefilled field by Tab selects it whole

- **GIVEN** a dialog with a second field filled from the selection
- **WHEN** the user moves to that field with Tab and types a reference
- **THEN** the typed reference replaces the prefilled value

#### Scenario: Clicking into a prefilled field from outside selects it whole

- **GIVEN** a dialog with a prefilled field that does not have focus
- **WHEN** the user clicks that field and types a reference
- **THEN** the typed reference replaces the prefilled value

#### Scenario: Clicking inside the focused field edits in place

- **GIVEN** the focused field shows `A1:A5` and its text is selected
- **WHEN** the user clicks between `A5`'s letter and digit and types `1`
- **THEN** the field shows `A1:A15`

#### Scenario: Empty fields are unaffected

- **WHEN** a dialog opens with no selection-derived value in its first field and the user types
- **THEN** the field contains exactly what was typed
