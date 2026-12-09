# model/cell-storage Specification

## Purpose

Stores the cells of a sheet so that a mostly-empty million-row grid costs almost nothing, a real
workbook opens without exhausting memory, and taking a snapshot for undo is cheap enough to do
on every edit.

## Requirements

### Requirement: Storage is sparse in rows and columns

A sheet SHALL store only the cells that have content, a style, or an attribute. Memory SHALL grow
with the number of such cells, not with the grid's dimensions, and the full grid SHALL be
addressable without pre-allocating it.

#### Scenario: One cell at the far corner

- **WHEN** a single value is written to the last cell of the grid on an otherwise empty sheet
- **THEN** the sheet's memory is proportional to one cell, and reading any other cell returns
  blank

#### Scenario: Reading an unwritten cell allocates nothing

- **WHEN** a range spanning a million empty rows is read
- **THEN** every cell reads as blank and the sheet's memory is unchanged

#### Scenario: Clearing content reclaims storage

- **WHEN** a large written range is cleared of content, styles and attributes
- **THEN** the sheet's memory returns to approximately its state before the range was written

### Requirement: A snapshot is cheap and independent

Taking a snapshot of a sheet for undo SHALL NOT copy unchanged cells, and SHALL complete in time
proportional to the number of regions already modified rather than to the sheet's size. A
snapshot SHALL be independent: later edits SHALL NOT change what a snapshot holds.

#### Scenario: Snapshot of a large sheet is fast

- **WHEN** a snapshot is taken of a sheet holding a million cells with no pending modifications
- **THEN** it completes without copying the cell data, which a benchmark demonstrates

#### Scenario: Snapshot is unaffected by later edits

- **WHEN** a snapshot is taken and a cell it covers is then changed
- **THEN** reading that cell from the snapshot returns the pre-change value

#### Scenario: Sharing is released with the snapshot

- **WHEN** every snapshot covering a region is dropped
- **THEN** the region's storage is no longer shared and subsequent edits do not copy it

### Requirement: Writing a region copies only that region

An edit SHALL copy at most the bounded region of storage it touches, so writing one cell in a
large shared sheet does not duplicate the sheet. The region granularity SHALL be documented.

#### Scenario: One-cell edit after a snapshot

- **WHEN** one cell is written on a sheet whose storage is shared with a snapshot
- **THEN** only the region containing that cell is copied, which a memory assertion demonstrates

#### Scenario: Bulk write to one region copies it once

- **WHEN** every cell in a single region is written in sequence
- **THEN** the region is copied once, not once per cell

### Requirement: A cell holds content, a style reference and optional attributes

A stored cell SHALL hold its content — a value or a formula — a reference to an interned style,
and optional per-cell attributes. A cell that has only a style and no content SHALL be blank for
value purposes while retaining its formatting.

#### Scenario: Styled empty cell stays styled

- **WHEN** a cell is given a fill colour and no content
- **THEN** it reads as blank, counts as empty for functions that test emptiness, and keeps its
  fill

#### Scenario: Clearing content keeps the style

- **WHEN** a cell's content is cleared with the clear-contents operation
- **THEN** its value is blank and its style is unchanged

#### Scenario: Clearing all removes both

- **WHEN** a cell is cleared with the clear-all operation
- **THEN** its value is blank, its style returns to the default, and its storage is reclaimed

### Requirement: The used range is reported and bounded

A sheet SHALL report its used range — the smallest rectangle containing every stored cell — and
that report SHALL shrink when content is removed. Operations that iterate a sheet SHALL use the
used range rather than the grid bounds.

#### Scenario: Used range shrinks after deletion

- **WHEN** the bottom-most written rows of a sheet are cleared entirely
- **THEN** the used range reports the smaller rectangle

#### Scenario: Styled cells extend the used range

- **WHEN** a cell far from any content is given a style
- **THEN** the used range extends to include it, so saving and iteration do not lose it

### Requirement: Large sheets have stated, measured limits

VietCell SHALL document the workbook size it supports on a stated reference machine, measured
rather than estimated, and SHALL report a clear out-of-memory failure rather than crashing when
that is exceeded. The figures SHALL be re-measured when the storage changes.

#### Scenario: A documented large workbook opens

- **WHEN** a workbook of the documented supported size is opened on the reference machine
- **THEN** it opens successfully within the documented time, which a benchmark records

#### Scenario: Exceeding memory fails cleanly

- **WHEN** an operation would exceed available memory
- **THEN** it fails with an out-of-memory result naming the operation, the session stays usable,
  and the document is unchanged

### Requirement: Iteration order is deterministic

Iterating the stored cells of a sheet SHALL yield them in a deterministic order, row-major by
default, so saving a file twice produces identical output and a test can assert on sequence.

#### Scenario: Two saves are byte-identical

- **WHEN** an unchanged workbook is saved twice
- **THEN** the two outputs are byte-identical

#### Scenario: Iteration skips blanks

- **WHEN** the stored cells of a sparse sheet are iterated
- **THEN** only cells with content, a style or an attribute are yielded, in row-major order
