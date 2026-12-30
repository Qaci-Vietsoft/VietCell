## MODIFIED Requirements

### Requirement: Copy and cut capture a complete picture of a range

Copying a range SHALL capture its values, formulas, formats, number formats, validation,
conditional rules, annotations, and row and column sizes. Cutting SHALL capture the same and mark
the source for removal on paste, leaving the source intact until the paste happens.

#### Scenario: Cut source survives until paste

- **WHEN** a range is cut and the user presses escape instead of pasting
- **THEN** the source range is unchanged

#### Scenario: Cut moves references rather than adjusting them

- **WHEN** a range referenced by a formula elsewhere is cut and pasted to a new location
- **THEN** the referring formula points at the new location

#### Scenario: Copy preserves annotations

- **WHEN** a range containing a comment thread is copied and pasted
- **THEN** the pasted range carries the thread

#### Scenario: Cutting and pasting moves the cells, their notes and the references to them

- **WHEN** A1 holds 5 with a note, C1 holds `=A1*10`, A1 is cut, and nothing else happens
- **THEN** A1 still holds 5 and C1 still shows 50
- **WHEN** the cut cell is then pasted at E5
- **THEN** E5 holds 5 with the note, A1 is empty with no note, C1 holds `=E5*10` showing 50, and one
  undo restores A1, the note and `=A1*10`

#### Scenario: A cut formula moves with its own references

- **WHEN** A1 holds 2 and A2 holds `=A1*3`, A1:A2 is cut and pasted on another sheet at B1
- **THEN** that sheet's B2 holds a formula referring to its B1 and shows 6, the source cells are empty,
  and a formula elsewhere that referred to A2 now refers to the other sheet's B2

