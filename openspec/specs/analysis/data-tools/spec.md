# analysis/data-tools Specification

## Purpose

The small operations that turn messy data into usable data — splitting a column, dropping
duplicates, consolidating ranges, subtotalling an outline — specified so each one says exactly
what it changed and what it could not.

## Requirements

### Requirement: Text to columns splits by delimiter or fixed width

Splitting SHALL accept a chosen delimiter with optional consecutive-delimiter collapsing and a
text qualifier, or fixed column positions, with a preview and per-column typing identical to the
delimited-text import. It SHALL report how many columns it will need before overwriting anything.

#### Scenario: Overwrite is reported before it happens

- **WHEN** a split would need more columns than are empty to the right
- **THEN** the user is told how many cells will be overwritten and must confirm, and an automation
  call fails unless overwriting was requested

#### Scenario: Qualified field keeps its delimiter

- **WHEN** a field is wrapped in the text qualifier and contains the delimiter
- **THEN** it becomes one cell containing that character

#### Scenario: Column typing preserves leading zeros

- **WHEN** a resulting column is typed as text
- **THEN** Vietnamese phone numbers in it keep their leading zeros

#### Scenario: Fixed-width split respects character positions

- **WHEN** fixed positions are set over Vietnamese text
- **THEN** the split happens at character positions, not byte positions

### Requirement: Duplicate removal compares chosen columns and reports counts

Removing duplicates SHALL compare a chosen set of columns, keep the first occurrence in the
current order, and report how many rows were removed and how many remain. Comparison SHALL use
the locale's case-insensitive, diacritic-sensitive text equality.

#### Scenario: Counts are reported

- **WHEN** duplicates are removed from a range
- **THEN** the result reports the number removed and the number of unique rows remaining

#### Scenario: Case-insensitive comparison

- **WHEN** two rows differ only in the letter case of a compared Vietnamese column
- **THEN** they are treated as duplicates

#### Scenario: Diacritics distinguish rows

- **WHEN** two rows differ only by a Vietnamese diacritic in a compared column
- **THEN** they are not duplicates, consistent with the diacritic-sensitive default

#### Scenario: Removal is one undo step

- **WHEN** a removal of two hundred rows is undone
- **THEN** every removed row returns in its original position

### Requirement: Consolidation combines several ranges by position or by label

Consolidation SHALL combine several source ranges, aligning them by position or by matching row
and column labels, applying a chosen aggregation, with an option to link to the sources. A label
present in some sources and not others SHALL appear with the sources that have it and SHALL be
reported.

#### Scenario: Consolidation by label aligns different orders

- **WHEN** two ranges have the same Vietnamese row labels in different orders and are consolidated
  by label
- **THEN** each label's values are combined correctly regardless of order

#### Scenario: A label missing from one source is reported

- **WHEN** a label appears in only one of three sources
- **THEN** its row shows the contribution of that source and the result reports the partial
  coverage

#### Scenario: Linked consolidation updates

- **WHEN** consolidation is created with links and a source value changes
- **THEN** the consolidated result updates on recalculation

#### Scenario: Non-numeric cells are reported, not coerced

- **WHEN** a source range contains text where a number is expected
- **THEN** those cells are excluded and reported with their locations

### Requirement: Outline subtotals insert aggregate rows and group them

Subtotalling SHALL sort or assume sorted data, insert a subtotal row at each change of a chosen
grouping column, apply a chosen aggregation to chosen value columns, add a grand total, and create
an outline so the detail can be collapsed. Replacing existing subtotals SHALL be an explicit
choice.

#### Scenario: Subtotal rows appear at group changes

- **WHEN** subtotals are applied on a sorted Vietnamese category column
- **THEN** a subtotal row appears after each category with translated captions and a grand total
  at the end

#### Scenario: Outline collapses the detail

- **WHEN** the resulting outline is collapsed to the subtotal level
- **THEN** only subtotal and grand total rows are visible

#### Scenario: Subtotals exclude hidden detail where documented

- **WHEN** the aggregation is one documented to respect hidden rows and some detail is hidden
- **THEN** the subtotal reflects only visible rows, and the behaviour is documented

#### Scenario: Unsorted data is reported

- **WHEN** subtotals are applied to data not sorted by the grouping column
- **THEN** the user is warned that groups will repeat, and an automation call reports it

### Requirement: Pattern fill infers a transformation and reports its confidence

A pattern fill SHALL infer a text transformation from one or more worked examples and apply it to
the remaining rows, SHALL report which rows it filled and which it could not, and SHALL leave
unfilled rows empty rather than guessing. It SHALL be undoable as one step.

#### Scenario: A consistent pattern fills

- **WHEN** two examples show a full name split to a given name and the data is consistent
- **THEN** the remaining rows are filled and the result reports how many

#### Scenario: Rows that do not match are left empty and reported

- **WHEN** some rows do not fit the inferred pattern
- **THEN** those rows are left empty and the result names them

#### Scenario: No inferable pattern is refused

- **WHEN** the examples admit no consistent transformation
- **THEN** the command fails saying no pattern could be inferred, and nothing is written

#### Scenario: Vietnamese text is handled by character

- **WHEN** the pattern involves taking a number of leading characters from Vietnamese text
- **THEN** the transformation operates on characters, keeping diacritics intact

### Requirement: Range and table conversion preserves content

Converting a range to a table SHALL create a table over it, detecting a header row with the
detection reported. Converting a table back to a range SHALL keep the values, the resolved
formatting and the formulas, replacing structured references with equivalent range references and
reporting the rewrite.

#### Scenario: Header detection is reported

- **WHEN** a range is converted to a table
- **THEN** whether a header row was detected is reported and can be overridden before confirming

#### Scenario: Structured references are rewritten on conversion back

- **WHEN** a table referenced by structured references is converted to a range
- **THEN** those formulas are rewritten to equivalent range references in one undo step, and the
  result reports how many were rewritten

#### Scenario: Formatting is preserved as resolved formats

- **WHEN** a banded table is converted to a range
- **THEN** the resulting cells keep their appearance as ordinary formatting

### Requirement: Every data tool is a command available headless and reports its effect

Each operation in this capability SHALL be a registered command reachable from the command line
and the agent interface, SHALL be a single undo step, and SHALL report in its result what it
changed, what it skipped and why — never a bare success.

#### Scenario: Automation receives the full effect report

- **WHEN** an automation client removes duplicates and consolidates ranges
- **THEN** each result reports the counts, the skipped cells and the reasons

#### Scenario: Each operation is one undo step

- **WHEN** any of these operations is performed and undone once
- **THEN** the workbook returns to its exact previous state

#### Scenario: A partial outcome is not reported as success

- **WHEN** an operation completes but skipped rows or cells
- **THEN** its outcome is success with warnings or partial, naming what was skipped
