# ui/theming Specification

## Purpose

Every colour in the interface named once, with a light and a dark value, so a theme change
restyles the whole application and no pair of colours can quietly fall below readable contrast.

## Requirements

### Requirement: Every interface colour comes from a named token

The interface SHALL draw every colour from a named token, each with a light and a dark value. No
colour literal SHALL appear outside the token definitions, enforced by a repository check rather
than by review.

#### Scenario: A hard-coded colour fails the check

- **WHEN** a colour literal is introduced outside the token definitions
- **THEN** the repository check fails naming the file and the literal

#### Scenario: A token change restyles everywhere

- **WHEN** a token's value is changed
- **THEN** every surface using it changes, with no second definition to update

#### Scenario: Tokens are enumerable

- **WHEN** the token set is enumerated
- **THEN** every token reports its name and both values

### Requirement: Light and dark are both complete and selectable

The interface SHALL support a light theme, a dark theme, and following the operating system's
preference. Every token SHALL have a value in both themes, and switching SHALL take effect without
a restart.

#### Scenario: Switching is immediate

- **WHEN** the theme is switched
- **THEN** the interface redraws in the new theme without a restart

#### Scenario: Following the system works

- **WHEN** the theme is set to follow the system and the system preference changes
- **THEN** the interface follows

#### Scenario: No token is missing a value

- **WHEN** the token completeness test runs
- **THEN** every token has both a light and a dark value, or the test fails naming the token

### Requirement: Every foreground and background pair meets contrast

A repository test SHALL enumerate every foreground-on-background token pair the interface actually
draws and SHALL assert text pairs meet a 4.5:1 ratio and glyph and control-boundary pairs meet
3:1, in both themes. A new pair SHALL be added to that enumeration.

#### Scenario: A failing pair fails the build

- **WHEN** a token value is changed so a drawn pair falls below its ratio
- **THEN** the contrast test fails naming the pair, the ratio and the theme

#### Scenario: A new pair must be enumerated

- **WHEN** a surface draws a foreground-on-background combination not in the enumeration
- **THEN** a check fails so the pair is added rather than going untested

#### Scenario: Both themes are covered

- **WHEN** the contrast test runs
- **THEN** every pair is asserted in the light and the dark theme

### Requirement: The sheet surface is specified independently of the interface theme

The sheet's own background SHALL be specified by the workbook, not by the interface theme. Colours
drawn on the sheet — reference outlines, selection, indicators, conditional visuals and object
content — SHALL be chosen to meet contrast against the sheet's background rather than against the
interface's.

#### Scenario: Dark interface keeps a light sheet readable

- **WHEN** the dark theme is active and the workbook's sheet background is light
- **THEN** sheet-drawn colours are chosen for contrast against the light sheet and remain readable

#### Scenario: Sheet-drawn colours are a separate token group

- **WHEN** the token set is inspected
- **THEN** sheet-drawn colours form their own group whose contrast is asserted against the sheet
  background

### Requirement: Colour is never the only carrier of information

Any state the interface conveys with colour SHALL also be conveyed by a second channel — a shape,
an icon, a pattern, a label or a position. This applies to selection, errors, warnings, staleness,
validation state, reference outlines and every drawn indicator.

#### Scenario: Error state has a second channel

- **WHEN** a cell or field is shown in an error state
- **THEN** an icon, a label or a shape conveys it in addition to the colour

#### Scenario: Staleness is not colour alone

- **WHEN** values are stale under manual calculation
- **THEN** the status is stated in text as well as indicated by colour

#### Scenario: The audit lists colour-only signals

- **WHEN** the colour-only audit runs over the interface's state indicators
- **THEN** it reports any indicator conveyed by colour alone, and the list is empty

### Requirement: Fonts, sizes and spacing come from theme tokens too

Text sizes, control sizes and spacing SHALL come from named tokens, so a density or
text-size preference changes them coherently. The interface SHALL honour the operating system's
text-scaling preference where the platform provides one.

#### Scenario: System text scaling is honoured

- **WHEN** the operating system's text scale is increased
- **THEN** interface text scales accordingly and layout adapts without overlap

#### Scenario: A size literal fails the check

- **WHEN** a text or control size literal is introduced outside the token definitions
- **THEN** the repository check fails naming it

#### Scenario: Layout survives the largest supported scale

- **WHEN** the interface is rendered at the largest supported text scale with Vietnamese labels
- **THEN** no label overlaps another and every control remains reachable

### Requirement: Theme changes do not alter the workbook

Changing the interface theme SHALL NOT modify any document, add an undo step, or change what is
saved. The workbook's own theme — the one chart and cell colours resolve against — SHALL be
separate and SHALL be changed only by a command.

#### Scenario: Theme switch leaves the document clean

- **WHEN** the interface theme is switched with a saved workbook open
- **THEN** the workbook is still reported as saved and no undo step was added

#### Scenario: Workbook theme is a command

- **WHEN** the workbook's theme is changed
- **THEN** it happens through a registered command and is undoable
