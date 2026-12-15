# Spec Delta

## Purpose

Reads a data range and reports a quick numeric summary plus a suggested chart and PivotTable
shape, from fixed column-scanning rules rather than an AI provider, so a user gets an instant
starting point for a block of data without waiting on or trusting a model's guess.

## ADDED Requirements

### Requirement: Analyze Data classifies columns and summarises the numeric ones
Analyze Data SHALL read a range's first row as headers, classify each remaining column as
numeric or text by sampling its cells, and report each numeric column's sum, average, minimum
and maximum. A range with no numeric column SHALL be reported as a warning naming that, not a
silent empty result.

#### Scenario: A text-and-numeric range summarises the numeric column
- **WHEN** Analyze Data runs on a range with one text column and one numeric column
- **THEN** the numeric column's sum, average, minimum and maximum are reported

#### Scenario: A range with no numeric column is reported as a warning
- **WHEN** Analyze Data runs on a range whose columns are all text
- **THEN** it completes with a warning naming the absence, not a crash or an empty success

#### Scenario: A header-only range is refused
- **WHEN** Analyze Data runs on a range with a header row and no data row beneath it
- **THEN** it fails naming that at least one data row is required

### Requirement: Analyze Data suggests one chart shape and one PivotTable shape
From the same column classification, Analyze Data SHALL suggest a chart shape — a column chart
when there is exactly one text column and one numeric column, a line chart comparing columns
when there are two or more numeric columns — and a PivotTable shape using the first text column
as the row field and the first numeric column as the value field, summed.

#### Scenario: One category and one measure suggest a column chart
- **WHEN** Analyze Data runs on a range with one text column and one numeric column
- **THEN** the suggested chart is a column chart and the suggested PivotTable rows on the text
  column and sums the numeric one

#### Scenario: Two measures suggest a line chart instead
- **WHEN** Analyze Data runs on a range with two numeric columns and no text column
- **THEN** the suggested chart compares both numeric columns as lines, not a column chart
  against a category that does not exist

### Requirement: Analyze Data never edits the workbook
Analyze Data SHALL be read-only: it reports a summary and suggestions and makes no change to
any cell, style or structure.

#### Scenario: Running Analyze Data leaves the workbook unchanged
- **WHEN** Analyze Data runs on any valid range
- **THEN** the workbook's content before and after the call is identical

### Requirement: Analyze Data is a command available headless
Analyze Data SHALL be a registered command, reachable from the command line and the agent
interface with the same parameters and report as the interface control.

#### Scenario: Analyze Data runs the same way from every interface
- **WHEN** Analyze Data is invoked with the same source range from the GUI, the command line and
  the agent interface
- **THEN** all three report the same summary and suggestions
