# Delta cho model/workbook-structure

## ADDED Requirements

### Requirement: Every cell write path honours sheet protection

Every command that writes a cell's value, formula, format or merge state SHALL apply the same
sheet-protection check before writing. No command SHALL write to a locked cell on a protected
sheet unless a protection option allows that kind of action.

#### Scenario: Every write path refuses a locked cell

- **GIVEN** a protected sheet with default options where A1 holds 10 and is locked
- **WHEN** any of replace, fill down, fill series, clear contents, clear formats, cut, sort,
  merge, text to columns, bold, number format, conditional format, data validation, hyperlink,
  note, checkbox or table creation targets a range that includes A1
- **THEN** the command fails with the protection reason in the interface language, A1 still
  holds 10 with its old format, and no undo step is added

#### Scenario: Mixed range is refused as a whole except for paste

- **GIVEN** a protected sheet where A1 is locked and A2 is unlocked
- **WHEN** fill, clear or a format command targets A1:A2
- **THEN** the command fails and neither A1 nor A2 changes

#### Scenario: Protection option allows the matching action only

- **GIVEN** a sheet protected with the format-cells option allowed
- **WHEN** the user makes a locked cell bold, then types a value into it
- **THEN** the bold succeeds and the value is refused

#### Scenario: Automation write paths are checked too

- **WHEN** an automation client runs any cell-writing command against a locked cell on a
  protected sheet
- **THEN** the command fails the same way it does through the interface

### Requirement: Workbook protection needs its password to turn off

When workbook protection was turned on with a password, turning it off SHALL require that same
password.

#### Scenario: Wrong or empty password keeps the workbook protected

- **GIVEN** workbook protection turned on with a password
- **WHEN** the user turns it off with a wrong or empty password
- **THEN** the command fails with a reason in the interface language, and adding a sheet is still
  refused

#### Scenario: Correct password turns workbook protection off

- **GIVEN** workbook protection turned on with a password
- **WHEN** the user turns it off with the same password
- **THEN** the command succeeds and adding a sheet is allowed

#### Scenario: Protection without a password turns off freely

- **GIVEN** workbook protection turned on without a password
- **WHEN** the user turns it off without a password
- **THEN** the command succeeds
