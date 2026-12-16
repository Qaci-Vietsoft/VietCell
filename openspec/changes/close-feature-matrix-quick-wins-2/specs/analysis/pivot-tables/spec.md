# Spec Delta

## ADDED Requirements

### Requirement: A source range can be recommended as a PivotTable layout

Given a source range, a recommendation SHALL propose a row field and a summarized value field
using a deterministic rule, without calling an AI provider: the first text column becomes the row
field, and the first numeric column becomes the value field, summed. The result SHALL state in
words why each field was chosen, not just what was chosen.

#### Scenario: A text column and a numeric column are both present

- **WHEN** a recommendation is requested for a range whose header row names at least one text
  column and at least one numeric column
- **THEN** the first text column is recommended as the row field, the first numeric column is
  recommended as the summed value field, and the result explains both choices

#### Scenario: No numeric column is present

- **WHEN** a recommendation is requested for a range with no numeric column
- **THEN** the command reports that there is no numeric column to summarize, and no row/value
  recommendation is made

#### Scenario: The same source gives the same recommendation

- **WHEN** a recommendation is requested twice on an unchanged source range
- **THEN** both recommendations name the same row field and value field
