# Spec Delta

## Purpose

Lets a user find out why a number is what it is: which cells feed it, which cells depend on it, what
every formula on the sheet says, and what a nested expression computes one step at a time.

## ADDED Requirements

### Requirement: Tracing shows precedents and dependents from the real graph

Tracing SHALL list and mark the cells a selected formula reads, and the formulas that read a
selected cell, taken from the engine's own dependency graph rather than by re-parsing. Tracing SHALL
NOT change the document and SHALL add no undo step.

#### Scenario: Precedents match the graph

- **WHEN** precedents are traced for a formula reading three ranges
- **THEN** exactly those ranges are listed and marked, which a test asserts against the dependency
  graph

#### Scenario: Dependents are found across sheets

- **WHEN** dependents are traced for a cell read by formulas on another sheet
- **THEN** those formulas are listed with their sheet and reference

#### Scenario: Tracing is read-only

- **WHEN** tracing runs and is then cleared
- **THEN** the document is unchanged, no undo step was added, and a saved workbook holds no trace
  marks

#### Scenario: Indirect levels are reachable one step at a time

- **WHEN** tracing is stepped a further level
- **THEN** the precedents of the precedents are added, and the level reached is stated

#### Scenario: A reference error is traced as an error

- **WHEN** precedents are traced for a formula holding a reference error
- **THEN** the result states that the reference is broken rather than listing a plausible range

### Requirement: Marks are visible without colour alone and are announced

Traced cells and the arrows or indicators between them SHALL be distinguishable by shape or label as
well as colour, SHALL meet the contrast requirement against the sheet background, and the trace
result SHALL be available as a list for assistive technology and for automation.

#### Scenario: The trace is readable as a list

- **WHEN** assistive technology inspects a trace
- **THEN** it reports the traced references as a list rather than relying on drawn arrows

#### Scenario: Marks are not colour alone

- **WHEN** precedent and dependent marks are drawn together
- **THEN** they differ by shape or label, and each meets the glyph contrast requirement in both
  themes

### Requirement: Showing formulas replaces displayed results across a sheet

A mode SHALL display each cell's formula text instead of its computed value, across the active
sheet, without changing any cell. Column widths SHALL NOT be altered by it, and leaving the mode
SHALL restore the previous display exactly.

#### Scenario: Formulas appear and values return

- **WHEN** the mode is turned on and then off
- **THEN** formula text is shown while on, the computed values return when off, and no cell or
  column width changed

#### Scenario: Formulas are shown in the user's dialect

- **WHEN** the mode is on with the data locale set to vi-VN
- **THEN** formulas display with semicolon argument separators, matching how they are typed

#### Scenario: The mode is per window

- **WHEN** two windows show the same workbook and the mode is turned on in one
- **THEN** the other window still shows values

### Requirement: The formula check lists suspicious formulas with a reason

A check SHALL scan a scope and report formulas that are likely mistakes, each with its cell and a
translated reason, covering at least: a formula inconsistent with its neighbours in a filled range,
a range that omits adjacent numbers, a reference to an empty cell, a number stored as text in a
calculation, and a formula whose result is an error. The check SHALL change nothing.

#### Scenario: An inconsistent formula in a filled column is found

- **WHEN** one formula in a column of otherwise identical formulas reads a different range
- **THEN** it is reported with its cell and the inconsistency as the reason

#### Scenario: A sum omitting adjacent numbers is found

- **WHEN** a sum's range stops one row short of the numbers above it
- **THEN** it is reported with the omitted cells named

#### Scenario: The check never edits

- **WHEN** the check runs over a workbook
- **THEN** no cell, format or setting changes and no undo step is added

#### Scenario: A finding can be dismissed per cell

- **WHEN** the user marks a reported formula as intended
- **THEN** it is not reported again for that workbook, and that choice is stored in the workbook

#### Scenario: Findings are available headless

- **WHEN** an automation client runs the check on a workbook
- **THEN** it receives each finding with its cell, kind and reason, and nothing is changed

### Requirement: Step evaluation walks one formula's evaluation without side effects

Stepping SHALL evaluate a selected formula one sub-expression at a time, showing at each step the
expression being evaluated and the value it produced, until the final result. It SHALL NOT write to
the document, SHALL NOT trigger a recalculation of anything else, and SHALL be abandonable at any
step.

#### Scenario: Each step shows expression and value

- **WHEN** a nested formula is stepped
- **THEN** each step names the sub-expression and the value it produced, ending at the formula's
  result

#### Scenario: Stepping changes nothing

- **WHEN** stepping is abandoned part-way
- **THEN** the document, the selection and the history are unchanged

#### Scenario: A volatile function is evaluated once per step, and said so

- **WHEN** a formula containing a volatile function is stepped
- **THEN** the step reports that the value may differ from the cell's current value, rather than
  implying the cell will recompute to it

#### Scenario: An erroring sub-expression is shown as the error

- **WHEN** a sub-expression evaluates to an error
- **THEN** that step shows the error and the walk continues or stops as documented

### Requirement: The watch list shows chosen cells while working elsewhere

A user SHALL be able to add cells to a watch list that shows, for each, its workbook, sheet,
reference, name if it has one, current value and formula, updating as values change. The list SHALL
be session state, not workbook content.

#### Scenario: A watched cell updates while editing elsewhere

- **WHEN** a watched cell's value changes because of an edit on another sheet
- **THEN** the watch list shows the new value without the user navigating there

#### Scenario: The list is not saved in the workbook

- **WHEN** a workbook is saved with cells watched and the file is inspected
- **THEN** it contains no watch list

#### Scenario: Watching a deleted cell is reported

- **WHEN** a watched cell's row is deleted
- **THEN** the entry reports the cell as gone rather than showing a stale value

#### Scenario: The list is keyboard reachable and announced

- **WHEN** the watch list is open
- **THEN** its rows are reachable by keyboard, each exposing its reference, value and formula, and a
  value change is announced at the non-interruptive urgency

### Requirement: Auditing is bounded and never blocks the session

Tracing, the formula check and stepping SHALL impose documented limits on traced cells, reported
findings, step count and scan time, SHALL report the limit when reached, and SHALL remain
interruptible without leaving marks or state behind.

#### Scenario: A huge dependency fan-out is bounded

- **WHEN** dependents are traced for a cell read by more formulas than the documented limit
- **THEN** the trace reports the limit and lists the first findings rather than marking the sheet
  exhaustively

#### Scenario: The check on a large workbook is interruptible

- **WHEN** the formula check runs on a workbook of a million formulas and is interrupted
- **THEN** it stops, reports which scope was scanned, and leaves no marks

#### Scenario: Step depth is capped

- **WHEN** a formula's evaluation would exceed the documented step count
- **THEN** stepping reports the cap rather than continuing indefinitely
