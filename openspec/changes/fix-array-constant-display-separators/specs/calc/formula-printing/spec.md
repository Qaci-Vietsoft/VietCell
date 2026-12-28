## MODIFIED Requirements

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

#### Scenario: Array constants print in the vi-VN entry form

- **WHEN** stored formulas containing the array constants `{1,2,3}` and `{1,2;3,4}` are printed for
  display with the vi-VN dialect
- **THEN** they print as `{1\2\3}` and `{1\2;3\4}`, and typing the displayed text back gives a
  formula with the same meaning (same array shape and values)
