# Spec Delta

## ADDED Requirements

### Requirement: Basic formatting has a keyboard shortcut, not only a ribbon button
Ctrl+B, Ctrl+I and Ctrl+U SHALL run Bold, Italic and Underline on the active selection, the same
command a click on their ribbon button runs. They SHALL NOT fire while a cell's text is being
edited.

#### Scenario: Ctrl+B toggles bold the same way the ribbon button does
- **WHEN** Ctrl+B is pressed with a cell selected
- **THEN** the cell's bold state toggles exactly as it would from clicking the Bold button

#### Scenario: The shortcuts are inert while editing a cell's text
- **WHEN** Ctrl+B is pressed while a cell is in text-edit mode
- **THEN** the cell's style is unchanged
