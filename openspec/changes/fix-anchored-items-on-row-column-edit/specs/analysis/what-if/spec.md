## MODIFIED Requirements

### Requirement: Scenarios save and restore named sets of input values

A scenario SHALL be a named set of values for a chosen set of changing cells, with an optional
comment. Showing a scenario SHALL write its values into those cells as one undoable step, and a
summary report SHALL compare scenarios against chosen result cells.

#### Scenario: Showing a scenario is one undo step

- **WHEN** a scenario with five changing cells is shown and the user undoes once
- **THEN** all five cells return to their previous values

#### Scenario: Summary report compares scenarios

- **WHEN** a summary is produced over three scenarios and two result cells
- **THEN** a new sheet shows each scenario's changing values and the resulting values, with
  translated headings

#### Scenario: A scenario referring to deleted cells is reported

- **WHEN** a changing cell of a saved scenario has been deleted
- **THEN** the scenario is reported as broken and showing it fails rather than writing to the wrong
  cells

#### Scenario: Vietnamese scenario names and comments round-trip

- **WHEN** a scenario is named and commented in Vietnamese, saved and reopened
- **THEN** both are unchanged

#### Scenario: Inserting rows moves a scenario's changing cells

- **WHEN** a scenario saved for A1:A2 with values 10 and 20 has a row inserted above row 1 and is then
  shown
- **THEN** the values are written to A2:A3, the original values moved to A2:A3 are what is replaced, and
  A1 is untouched
