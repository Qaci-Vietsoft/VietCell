# calc/reference-adjustment Specification

## Purpose

Decides what happens to the references inside a formula when the formula moves or when the sheet
around it changes shape, so copying a column of formulas does the obvious thing and deleting a
row does not quietly produce wrong answers.

## Requirements

### Requirement: Copying shifts relative components by the offset

When a formula is copied, each reference's relative row and column components SHALL shift by the
offset from source to destination, and absolute components SHALL NOT move. Mixed anchoring SHALL
shift only its relative half.

#### Scenario: Relative reference keeps its relationship

- **WHEN** a formula referring to the cell above it is copied down five rows
- **THEN** the copy refers to the cell above its own position

#### Scenario: Mixed anchoring shifts one component

- **WHEN** a reference with an absolute column and a relative row is copied right and down
- **THEN** its column is unchanged and its row shifts by the row offset

#### Scenario: Copying to another sheet keeps the sheet qualification

- **WHEN** a formula with a sheet-qualified reference is copied to a different sheet
- **THEN** the reference still names the original sheet

### Requirement: A shifted reference leaving the grid becomes a reference error

When a copy or fill would shift a reference past the grid bounds, that reference SHALL become the
reference error in the resulting formula. It SHALL NOT wrap to the opposite edge and SHALL NOT be
clamped to the bound.

#### Scenario: Reference above the first row errors

- **WHEN** a formula referring to the cell above is copied into the first row
- **THEN** that reference is the reference error and the operation warns about it

#### Scenario: Only the offending reference is affected

- **WHEN** such a formula also contains an absolute reference
- **THEN** the absolute reference is intact and only the shifted one is an error

### Requirement: Fill adjusts like copy and extends series separately

Filling SHALL adjust references exactly as copying does. Series extension SHALL apply to literal
values, not to references: a filled formula is adjusted, never incremented as a series.

#### Scenario: Filled formula is adjusted, not sequenced

- **WHEN** a cell holding a formula is filled down
- **THEN** each filled cell holds the adjusted formula, not a numeric series

#### Scenario: Fill right adjusts columns

- **WHEN** a formula summing the three cells above is filled right
- **THEN** each copy sums the three cells above its own column

### Requirement: Moving a range rewrites references that point into it

Moving a range — by cut and paste or by dragging — SHALL rewrite every formula in the workbook
that references cells inside the moved range so they follow it, and SHALL adjust the moved
formulas' own relative references as if they had not moved.

#### Scenario: Referring formula follows the move

- **WHEN** a referenced cell is moved to a new location
- **THEN** formulas that referenced it now reference the new location

#### Scenario: A moved formula keeps its targets

- **WHEN** a formula referencing a cell outside the moved range is moved
- **THEN** it still references that same cell

#### Scenario: Move into a referenced area reports the overwrite

- **WHEN** a move would overwrite cells that other formulas reference
- **THEN** the operation reports which cells will be overwritten before proceeding

### Requirement: Inserting rows, columns or cells shifts references past the insertion

Inserting SHALL shift any reference that points at or beyond the insertion point by the inserted
amount, in the direction of the shift. A range reference spanning the insertion point SHALL grow
to include the inserted cells.

#### Scenario: Reference beyond the insertion shifts

- **WHEN** a row is inserted above a referenced cell
- **THEN** the formula's reference moves down by one row

#### Scenario: Spanning range grows

- **WHEN** a row is inserted inside a referenced range
- **THEN** the range reference grows by one row

#### Scenario: Reference before the insertion is unchanged

- **WHEN** a row is inserted below a referenced cell
- **THEN** the reference is unchanged

### Requirement: Deleting rows, columns or cells errors references into the deletion

Deleting SHALL shift references beyond the deletion back by the deleted amount, SHALL shrink a
range that spans the deletion, and SHALL make a reference that pointed *into* the deleted cells
the reference error. A range reduced to nothing SHALL become the reference error.

#### Scenario: Reference into deleted cells errors

- **WHEN** a row containing a referenced cell is deleted
- **THEN** the formula's reference is the reference error

#### Scenario: Spanning range shrinks

- **WHEN** one row inside a referenced multi-row range is deleted
- **THEN** the range reference covers one fewer row and still evaluates

#### Scenario: Fully deleted range errors

- **WHEN** every row of a referenced range is deleted
- **THEN** the reference is the reference error

#### Scenario: Whole-column reference survives a row deletion

- **WHEN** a row is deleted and a formula references an entire column
- **THEN** the reference is unchanged

### Requirement: Sheet operations adjust sheet qualification

Renaming a sheet SHALL rewrite every reference naming it. Deleting a sheet SHALL make references
to it the reference error. Moving a sheet SHALL adjust sheet-range references so they still cover
the intended sheets, and SHALL report when a sheet-range reference's meaning changes.

#### Scenario: Rename rewrites references

- **WHEN** a referenced sheet is renamed to a Vietnamese name
- **THEN** every formula referencing it uses the new name, quoted if required, in one undo step

#### Scenario: Sheet deletion errors its references

- **WHEN** a referenced sheet is deleted
- **THEN** formulas referencing it hold the reference error

#### Scenario: Moving a sheet out of a sheet range is reported

- **WHEN** a sheet inside a sheet-range reference is moved outside that range
- **THEN** the adjustment is reported, naming the formulas whose coverage changed

### Requirement: Names, structured references and whole-range references adjust by rule

A defined name's definition SHALL be adjusted by the same rules as a formula's references. A
structured reference SHALL follow its table rather than its coordinates, so a table that moves or
resizes does not break it.

#### Scenario: Structured reference survives a table move

- **WHEN** a table is moved to another part of the sheet
- **THEN** structured references to it resolve to its new location unchanged in text

#### Scenario: Name definition is adjusted

- **WHEN** rows are inserted inside the range a defined name covers
- **THEN** the name's definition grows accordingly

#### Scenario: Name whose range is deleted becomes broken, not removed

- **WHEN** every cell a name refers to is deleted
- **THEN** the name remains with a reference error in its definition

### Requirement: Adjustment is one atomic, reported, undoable pass

All adjustment for a single structural operation SHALL happen as one pass, SHALL be one undo
step, and SHALL report a summary of what changed — how many formulas were adjusted and how many
became errors — through the interface and through automation alike.

#### Scenario: One undo reverts the whole adjustment

- **WHEN** a deletion that errors fifty formulas is undone
- **THEN** all fifty formulas and every adjusted reference return to their previous state

#### Scenario: Summary reports newly broken formulas

- **WHEN** a structural operation makes some references errors
- **THEN** its result reports the count and the locations, so the user is not left to discover
  them

#### Scenario: Automation receives the same summary

- **WHEN** an automation client performs the same operation
- **THEN** its result carries the same counts and locations
