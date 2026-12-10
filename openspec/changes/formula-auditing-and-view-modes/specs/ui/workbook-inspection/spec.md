# Spec Delta

## Purpose

Answers "what is actually in this file, and what will I be sending?" — the counts and costs, the
content that is hidden, and the identifying details a workbook carries — before it goes to someone
else.

## ADDED Requirements

### Requirement: A content report states what the workbook contains

A command SHALL report, for the workbook, counts of sheets, used cells, formulas, distinct styles,
defined names, tables, pivot tables, objects, charts, conditional rules, validation rules and
annotations, plus the file's size on disk when it has one. Every figure SHALL be measured, not
estimated.

#### Scenario: Counts match an independent count

- **WHEN** the report is generated for a workbook
- **THEN** each count matches an independent traversal, which a test asserts

#### Scenario: The report changes nothing

- **WHEN** the report runs
- **THEN** no cell, setting or style changes and no undo step is added

#### Scenario: It is available headless

- **WHEN** an automation client requests the report
- **THEN** it receives the figures as structured data

### Requirement: The report names what is hidden or easily missed

The report SHALL list hidden and very hidden sheets, hidden rows and columns, cells whose font
colour matches their fill, objects positioned outside the used range, zero-width and zero-height
columns and rows, and formulas whose result is an error.

#### Scenario: Very hidden sheets are listed

- **WHEN** the workbook contains a hidden and a very hidden sheet
- **THEN** both are listed, distinguished by their visibility state

#### Scenario: Invisible text is found

- **WHEN** a cell's font colour matches its fill
- **THEN** it is listed, because its content is present but unreadable

#### Scenario: Off-sheet objects are found

- **WHEN** an object is anchored far outside the used range
- **THEN** it is listed with its anchor

### Requirement: The report names identifying and external detail

The report SHALL list the author names recorded in comment threads and in workbook properties, the
authoring locale, every external hyperlink target, every reference to another workbook, and any
retained part VietCell preserved without modelling.

#### Scenario: Author names are listed

- **WHEN** the workbook contains comment threads by two authors
- **THEN** both names are listed with the threads that carry them

#### Scenario: External targets are listed

- **WHEN** the workbook contains hyperlinks to outside addresses
- **THEN** each target is listed with its cell

#### Scenario: Unmodelled retained parts are named

- **WHEN** the workbook was opened from a file containing parts VietCell preserved opaquely
- **THEN** each is listed, so the user knows content they cannot see is travelling with the file

### Requirement: Removal happens only on the user's explicit choice

The user SHALL be able to remove listed items — author names, comments, hidden sheets, personal
properties — selecting what goes. Removal SHALL be one undoable command per selection, SHALL report
exactly what it removed, and SHALL NOT happen automatically on save, on export or on open.

#### Scenario: Nothing is removed without a choice

- **WHEN** the report is generated and closed
- **THEN** nothing was removed

#### Scenario: Removal is selective and reported

- **WHEN** the user chooses to remove author names but keep comments
- **THEN** the names are cleared, the comment text remains, and the result states what was removed

#### Scenario: Removal undoes in one step

- **WHEN** a removal affecting many items is undone
- **THEN** every removed item returns

#### Scenario: Saving never strips silently

- **WHEN** a workbook with author names is saved and exported
- **THEN** the names are still there, because removal is a separate explicit action

### Requirement: The report is bounded and honest about what it cannot see

The report SHALL impose a documented time and size bound, SHALL state when a figure was truncated or
skipped, and SHALL state that it reports only what VietCell models plus the retained parts it
names — not a guarantee that a file carries nothing else.

#### Scenario: A huge workbook reports truncation

- **WHEN** the report exceeds its documented bound on a very large workbook
- **THEN** it returns the figures it completed and names what it skipped

#### Scenario: The limit of the guarantee is stated

- **WHEN** the report is read
- **THEN** it states that it covers modelled content and named retained parts, and is not a
  certification that the file contains nothing further

#### Scenario: The report is reproducible

- **WHEN** the report runs twice on an unchanged workbook
- **THEN** the figures are identical
