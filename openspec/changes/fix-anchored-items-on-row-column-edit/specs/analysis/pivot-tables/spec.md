## MODIFIED Requirements

### Requirement: Pivot tables follow structural edits and report conflicts

A pivot table's source range, its own output range and its cache SHALL be adjusted by structural
edits. A pivot table whose output would overlap another pivot table or existing content SHALL
refuse to refresh and report the conflict rather than overwriting.

#### Scenario: Insertion adjusts the source range

- **WHEN** rows are inserted inside the source range
- **THEN** the pivot table's source grows and a refresh includes the new rows

#### Scenario: Overlapping output is refused

- **WHEN** a refresh would expand the output over existing content
- **THEN** the refresh fails naming the conflicting cells and the previous output remains

#### Scenario: Pivot ranges are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** pivot source, output and cache ranges are among the subsystems it asserts are visited

#### Scenario: A refresh after inserting a source row replaces the old output

- **WHEN** a pivot over A1:B3 (groups X 5 and Y 2) has a row inserted at row 3, Z 10 is typed into the
  new row, and the pivot is refreshed
- **THEN** the output lists X 5, Z 10 and Y 2 with a grand total of 17, and no row of the previous output
  is left behind
