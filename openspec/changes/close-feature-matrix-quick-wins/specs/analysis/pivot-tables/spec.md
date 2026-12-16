# Spec Delta

## ADDED Requirements

### Requirement: A chart may be bound to a PivotTable's output and follows its reshaping
A chart MAY be created bound to a PivotTable rather than to a plain range. When the bound
PivotTable refreshes and its output grows, shrinks or otherwise changes shape, the chart's source
range SHALL be updated to the PivotTable's new output range, not left pointing at the old one. A
chart bound to a PivotTable that no longer exists SHALL be refused, naming the missing PivotTable.

#### Scenario: Refreshing the PivotTable reshapes its chart's source range
- **WHEN** a chart is created bound to a PivotTable, and a source edit followed by a refresh
  changes the number of rows the PivotTable's output occupies
- **THEN** the chart's source range is updated to match the PivotTable's new output range

#### Scenario: Creating a chart for a deleted PivotTable is refused
- **WHEN** a chart-insert command names a PivotTable id that has been deleted
- **THEN** the command fails, naming that the PivotTable was not found, and no chart is created
