## ADDED Requirements

### Requirement: Every command bound to the ribbon has a ribbon control

Each command whose binding declares the ribbon as its path SHALL have a control on the ribbon, in a
group or behind a group's menu, so a ribbon redesign cannot drop a command silently.

#### Scenario: Recalculation controls are present

- **WHEN** the Formulas tab is open
- **THEN** the Calculation group offers "Tính lại sổ tính" and "Chế độ tính toán"

#### Scenario: Link and note removal are present

- **WHEN** the Insert tab is open
- **THEN** the Links and notes group offers "Xóa liên kết" and "Xóa ghi chú"
