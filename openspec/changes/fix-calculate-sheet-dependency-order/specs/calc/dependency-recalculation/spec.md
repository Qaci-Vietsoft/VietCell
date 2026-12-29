## MODIFIED Requirements

### Requirement: Calculation mode is explicit and reportable

A workbook SHALL support automatic and manual calculation modes, and in manual mode SHALL report
that values are stale until a recalculation is requested. A full-recalculation command SHALL
re-evaluate every formula regardless of dirty state.

#### Scenario: Manual mode shows staleness

- **WHEN** calculation is manual and a referenced cell changes
- **THEN** the dependent values are marked stale in the interface and in automation results

#### Scenario: Full recalculation ignores the cache

- **WHEN** a full recalculation is requested
- **THEN** every formula is re-evaluated, which a counter demonstrates

#### Scenario: Automation can set and read the mode

- **WHEN** an automation client sets manual mode and reads it back
- **THEN** the mode is reported as manual

#### Scenario: Calculating one sheet evaluates its chains in order

- **WHEN** calculation is manual, a cell feeds a chain of formulas on the same sheet (`A1`, `B1 =A1*10`,
  `C1 =B1+1`), `A1` is changed from 1 to 3 and the user calculates the active sheet only
- **THEN** every formula on that sheet is evaluated after the formulas it reads, so `B1` is 30 and
  `C1` is 31, formulas on other sheets keep the values they had, and the sheet's formulas are no
  longer reported stale

