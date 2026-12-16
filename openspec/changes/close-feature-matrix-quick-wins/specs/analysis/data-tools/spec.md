# Spec Delta

## ADDED Requirements

### Requirement: Advanced Filter evaluates a separate criteria range
VietCell SHALL support filtering a list against a criteria range held apart from the data: within
one criteria row every populated column SHALL combine with AND, and multiple criteria rows SHALL
combine with OR. The result SHALL be producible in place or copied to a destination, and MAY be
restricted to unique rows.

#### Scenario: Two criteria rows are combined with OR, columns within a row with AND
- **WHEN** a criteria range has one row requiring region "Bắc" and quantity over 10, and a second
  row requiring region "Nam" alone
- **THEN** a row matching the first row's two conditions together, or matching the second row's
  one condition, is kept; a row matching only one condition of the first row is not

#### Scenario: Filtering to a destination leaves the source list untouched
- **WHEN** Advanced Filter runs with a destination cell instead of filtering in place
- **THEN** matching rows are copied there with the header, and the source list's rows and
  visibility are unchanged

### Requirement: Column stats reports counts and numeric aggregates
VietCell SHALL report, for a selected range through a command available headless: the total cell
count, the non-empty count, the number of distinct values, the numeric count, and — when at least
one numeric value is present — the minimum, maximum and mean of the numeric values.

#### Scenario: A mixed range reports both counts and numeric aggregates
- **WHEN** Column stats runs over a range holding two numbers, one text value and one blank cell
- **THEN** it reports total 4, non-empty 3, numeric 2, and the numeric minimum, maximum and mean
  computed from the two numbers only

#### Scenario: An entirely blank range reports zeroed counts, not an error
- **WHEN** Column stats runs over a range with no non-blank cells
- **THEN** it reports the total cell count with every other count at zero and no numeric
  aggregates, rather than failing
