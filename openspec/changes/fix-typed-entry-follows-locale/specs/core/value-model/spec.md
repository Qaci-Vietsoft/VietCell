## MODIFIED Requirements

### Requirement: Typed entry resolves what the user meant

When a user types into a cell, VietCell SHALL decide the resulting value kind from the text
using the active locale: a leading equals sign starts a formula, text matching a locale date or
time pattern becomes a serial with a matching number format, text matching a locale number
becomes a number, the logical literals become logicals, and anything else stays text.

#### Scenario: Vietnamese date order is recognized

- **WHEN** the active locale is vi-VN and the user types the last day of 2026 in day-month-year
  order with slashes
- **THEN** the cell holds the matching serial with a day-month-year number format

#### Scenario: Ambiguous date is read in locale order

- **WHEN** the active locale is vi-VN and the user types a date whose first two components are
  both valid as a day and as a month
- **THEN** the first component is read as the day, following Vietnamese convention

#### Scenario: Leading apostrophe forces text

- **WHEN** the user types an apostrophe followed by a Vietnamese phone number with a leading zero
- **THEN** the cell holds that number as text with its leading zero intact, and the apostrophe is
  not part of the value

#### Scenario: US English entry follows its own conventions

- **WHEN** the active data locale is en-US and the user types `8.5`, `1,234.5` and `2/17/2026` into
  cells, or sends the same text through the command line, a script or the automation gateway
- **THEN** the cells hold the numbers 8.5 and 1234.5 and the serial of 17 February 2026 with a date
  format, and a formula adding 1 to the first gives 9.5

#### Scenario: Switching the locale changes how later entry is read, not stored values

- **WHEN** a number is typed under vi-VN, the data locale is switched to en-US, and `8.5` is typed into
  another cell
- **THEN** the first cell's value is unchanged and the second holds the number 8.5

