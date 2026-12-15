# Spec Delta

## ADDED Requirements

### Requirement: AutoSum inserts a total over the adjacent numeric run
AutoSum SHALL be its own registered command, distinct from typing a SUM formula by hand. Invoked
on an empty cell, it SHALL detect the contiguous run of numeric cells immediately above it in the
same column, or immediately to its left in the same row when the column above is empty, and
insert a formula totalling that run.

#### Scenario: AutoSum sums the column above
- **WHEN** AutoSum runs on an empty cell directly below a contiguous run of numbers
- **THEN** the cell receives a SUM formula over exactly that run

#### Scenario: AutoSum falls back to the row to the left
- **WHEN** AutoSum runs on an empty cell whose column above is empty but whose row to the left
  holds a contiguous run of numbers
- **THEN** the cell receives a SUM formula over that row run instead

#### Scenario: AutoSum is reachable without a GUI
- **WHEN** AutoSum is invoked from the command line or the agent interface with no adjacent
  numeric run to detect
- **THEN** it reports that no run was found rather than inserting an empty or wrong total
