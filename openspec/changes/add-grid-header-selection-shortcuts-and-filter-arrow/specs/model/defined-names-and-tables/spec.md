# Spec Delta

## ADDED Requirements

### Requirement: A table's header row offers a filter control per column
Every column of a table with a header row SHALL draw a filter control in its header cell. The
control SHALL offer sorting the table ascending or descending by that column, and clearing a
filter on it, without the user needing to know the underlying command names.

#### Scenario: Every column gets its own control
- **WHEN** a table with a header row is shown
- **THEN** each of its columns draws a filter control in its header cell

#### Scenario: Sorting from the control reorders the table body
- **WHEN** a column's filter control is used to sort ascending
- **THEN** the table's body rows reorder by that column, the header row stays in place, and the
  result is identical to running the sort command directly with that column as the key
