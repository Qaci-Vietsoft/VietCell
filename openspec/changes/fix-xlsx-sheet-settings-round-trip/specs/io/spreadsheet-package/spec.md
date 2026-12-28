## MODIFIED Requirements

### Requirement: Everything the model carries round-trips

A workbook saved by VietCell and reopened SHALL be equivalent in every modelled property: cell
values and formulas, styles and number formats, sheet structure, row and column attributes,
frozen panes and outlines, defined names, tables, conditional formatting, validation,
annotations, protection flags, and the authoring locale.

#### Scenario: Round trip preserves the model

- **WHEN** a workbook exercising every modelled property is saved and reopened
- **THEN** a structural comparison reports no difference

#### Scenario: Vietnamese text and names survive

- **WHEN** a workbook with Vietnamese sheet names, defined names, table column labels and cell
  text is saved and reopened
- **THEN** every string is unchanged, including its diacritics

#### Scenario: Formulas are written in the interchange form

- **WHEN** a workbook whose formulas were entered under vi-VN is saved
- **THEN** the stored formulas use the interchange separators, so another application reads them
  correctly

#### Scenario: Two saves are byte-identical

- **WHEN** an unchanged workbook is saved twice
- **THEN** the two files are byte-identical

#### Scenario: Validation rules survive and still enforce

- **GIVEN** a sheet with a list rule, a whole-number rule with bounds, a date rule, a text-length
  rule and a custom-formula rule, each with its own error style (stop, warning, information),
  error title and message, input message and drop-down setting
- **WHEN** the workbook is saved and reopened
- **THEN** every rule covers the same ranges with the same settings, and entering a value that
  breaks a stop rule is still refused

#### Scenario: The sheet view survives

- **GIVEN** a sheet with frozen rows and columns, a zoom other than 100%, gridlines hidden and
  headings hidden
- **WHEN** the workbook is saved and reopened
- **THEN** the same rows and columns are frozen, and the zoom, gridline and heading settings are
  unchanged

#### Scenario: Outlines survive with their collapsed state

- **GIVEN** a sheet with nested row groups, a column group, one group collapsed and the summary
  rows placed above their details
- **WHEN** the workbook is saved and reopened
- **THEN** the same groups exist at the same levels, the collapsed group is still collapsed with
  its detail lines hidden, and the summary position is unchanged

#### Scenario: Settings written by another application are read

- **WHEN** a file written by another spreadsheet application carrying validation, frozen panes,
  zoom and outlines is opened
- **THEN** those settings appear on the corresponding sheets

#### Scenario: An unreadable setting is reported, not fatal

- **WHEN** a file contains a validation rule or outline entry that cannot be interpreted
- **THEN** the file still opens, that setting is skipped, and the open result warns naming the
  sheet and range
