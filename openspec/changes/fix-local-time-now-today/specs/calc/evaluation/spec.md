## MODIFIED Requirements

### Requirement: Evaluation is deterministic and side-effect free

Evaluating a formula SHALL depend only on the workbook's state, the active locale and, for
functions documented as volatile, the clock or the random source. It SHALL NOT modify the
workbook, perform input or output, or depend on evaluation order among independent cells.
The clock a recalculation reads SHALL be the computer's local date and time in the operating
system's time zone, read once per recalculation, falling back to UTC only when the local offset
cannot be determined.

#### Scenario: Same state gives the same result

- **WHEN** a non-volatile formula is evaluated twice with no intervening change
- **THEN** both evaluations return the same value

#### Scenario: Evaluation does not write

- **WHEN** any formula in the corpus is evaluated
- **THEN** no cell, name, style or setting is modified

#### Scenario: Independent cells are order-insensitive

- **WHEN** two formulas with no dependency between them are evaluated in either order
- **THEN** both results are identical in each case

#### Scenario: NOW and TODAY use local time

- **WHEN** the operating system's time zone is ahead of UTC and a workbook containing `=NOW()` and
  `=TODAY()` is recalculated
- **THEN** `NOW()` equals the local date and time (to within the time the recalculation takes),
  not the UTC time, and `TODAY()` equals the local calendar date, including in the hours when the
  local date is already a day ahead of the UTC date

#### Scenario: One instant per recalculation

- **WHEN** several cells use `NOW()` in one recalculation
- **THEN** they all return the same value
