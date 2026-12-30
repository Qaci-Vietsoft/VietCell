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

#### Scenario: A formula that starts or ends with an array constant round-trips

- **WHEN** cells hold `={1,2,3}` (spilling), `={1,2,3}*{4;5}` and `=SUM({1,2})+{3}`, and the workbook is
  saved and reopened
- **THEN** each cell holds the same formula and the same results, and the saved sheet stores each
  formula text with its braces intact

