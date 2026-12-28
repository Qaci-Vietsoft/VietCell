## MODIFIED Requirements

### Requirement: Entry uses the locale's separators; storage uses the interchange form

A typed formula SHALL be parsed using the active data locale's list separator for function
arguments, the locale's array column and row separators inside array constants, and the locale's
decimal separator inside numeric literals. Under vi-VN the array column separator SHALL be the
backslash and the array row separator the semicolon, as Excel does for comma-decimal locales. The
stored formula SHALL always use the interchange comma and the interchange decimal point.

#### Scenario: Semicolon-separated arguments under vi-VN

- **WHEN** a vi-VN user types a function call whose arguments are separated by semicolons
- **THEN** it parses with those arguments, and the stored formula separates them with commas

#### Scenario: Comma decimal under vi-VN

- **WHEN** a vi-VN user types a numeric literal with a comma decimal separator
- **THEN** it parses as that number, and the stored formula writes it with a decimal point

#### Scenario: Ambiguous separator is refused with guidance

- **WHEN** a vi-VN user separates function arguments with commas, making the formula ambiguous
- **THEN** entry fails with a message naming the expected separator, in the interface language,
  and the cell keeps its previous content

#### Scenario: Interchange form parses regardless of locale

- **WHEN** a stored formula using commas is loaded with the data locale set to vi-VN
- **THEN** it parses correctly, and the formula bar displays it with semicolons

#### Scenario: Array constant separators under vi-VN

- **WHEN** a vi-VN user types `=COLUMNS({1\2\3})` and `=ROWS({1;2;3})`
- **THEN** both evaluate to 3, and the stored formulas are `COLUMNS({1,2,3})` and `ROWS({1;2;3})`
