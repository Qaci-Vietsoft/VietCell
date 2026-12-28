## MODIFIED Requirements

### Requirement: A chart is a typed set of series bound to ranges

A chart SHALL have a type, one or more series, and an optional category source. Each series SHALL
bind its values, its optional name and its optional category override to ranges or to literal
arrays, and SHALL recalculate when those ranges change.

#### Scenario: Chart follows its data

- **WHEN** a value in a series range changes
- **THEN** the chart's drawn result reflects the new value on the next render

#### Scenario: Series name comes from a cell

- **WHEN** a series name is bound to a cell containing Vietnamese text
- **THEN** the legend shows that text, and it updates when the cell changes

#### Scenario: A deleted series range is reported

- **WHEN** the range a series binds to is deleted
- **THEN** the series is marked as having a broken reference and the chart reports it, rather than
  drawing nothing silently

#### Scenario: Series ranges and the chart anchor follow inserted rows

- **WHEN** a column chart over C5:D6 is anchored at F5 and two rows are inserted above row 1
- **THEN** the chart's data range becomes C7:D8, its anchor F7, it draws the same values, and saving and
  reopening keeps the adjusted range and anchor
