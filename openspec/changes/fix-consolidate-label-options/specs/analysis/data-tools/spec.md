## MODIFIED Requirements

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

#### Scenario: Consolidation by left-column labels only

- **WHEN** range 1 holds `Hà Nội 100` and `Huế 50`, range 2 holds `Cần Thơ 9` and `Huế 1`, and they are
  consolidated with sum by labels using the left column as labels and the top row not as labels
- **THEN** the result lists Hà Nội 100, Huế 51 and Cần Thơ 9 (every row is data, none is taken as a
  header), and it reports that Hà Nội and Cần Thơ appear in only one source

