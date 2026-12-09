# model/conditional-formatting-and-validation Specification

## Purpose

Lets a sheet react to its own data — colouring cells that meet a condition, drawing bars and
icons inside cells — and lets it refuse data that does not belong, with messages the user can
read in their own language.

## Requirements

### Requirement: Conditional rules apply to ranges in priority order

A sheet SHALL hold conditional formatting rules, each applying to one or more ranges and carrying
a priority. For a given cell, rules SHALL be evaluated in priority order and their effects
combined, with a later rule's attribute overriding an earlier one only where both set the same
attribute.

#### Scenario: Two rules combine

- **WHEN** a higher-priority rule sets a font colour and a lower-priority rule sets a fill on the
  same cell
- **THEN** the cell shows both

#### Scenario: Same attribute is won by priority

- **WHEN** two rules both set the fill of the same cell
- **THEN** the higher-priority rule's fill is shown

#### Scenario: Stop-if-true halts evaluation

- **WHEN** a rule marked stop-if-true matches a cell
- **THEN** no lower-priority rule is applied to that cell

### Requirement: Rule kinds cover value, text, date, rank, average and formula tests

Rule conditions SHALL include comparisons against a value or a cell, text containment and
beginning and ending tests, blank and error tests, date-period tests relative to today, top and
bottom rank by count or percent, above and below average, duplicate and unique values, and an
arbitrary formula that evaluates to a logical.

#### Scenario: A formula rule evaluates per cell

- **WHEN** a formula rule using a relative reference is applied to a range
- **THEN** the formula is evaluated once per cell with the reference adjusted to that cell

#### Scenario: Text containment respects locale rules

- **WHEN** a text containment rule tests for a Vietnamese substring
- **THEN** matching follows the locale's case-insensitive, diacritic-sensitive default

#### Scenario: Date-period rules move with the day

- **WHEN** a rule tests for dates in the current month and the system date moves to the next month
- **THEN** the set of matching cells changes accordingly on the next recalculation

### Requirement: Visual rule kinds draw inside the cell

Data bars, colour scales and icon sets SHALL be rule kinds that draw within the cell rather than
changing its text appearance. A data bar SHALL support a minimum and maximum derived from the
range or stated explicitly, a direction, and a bar-only mode that hides the number.

#### Scenario: Data bar scales across the range

- **WHEN** a data bar rule is applied to a range of positive values
- **THEN** each bar's length is proportional to its value relative to the range's extremes

#### Scenario: Negative values draw from the axis

- **WHEN** the range contains negative values
- **THEN** the bars for negative values draw in the opposite direction from a visible axis

#### Scenario: Colour alone is not the only signal

- **WHEN** an icon set or colour scale conveys a ranking
- **THEN** the cell's value remains readable, or the rule is bar-only by explicit choice, so the
  information is not carried by colour alone

### Requirement: Rule management is headless and reportable

Creating, listing, reordering, editing and deleting conditional rules SHALL each be a registered
command available headless. Listing SHALL report each rule's kind, ranges, priority,
stop-if-true flag and formatting, so a rule set can be inspected without the interface.

#### Scenario: Listing rules from automation

- **WHEN** an automation client lists a sheet's conditional rules
- **THEN** each rule is reported with its kind, ranges, priority and effects

#### Scenario: Reordering changes priority

- **WHEN** a rule is moved up in the list
- **THEN** its priority changes and the displayed result on overlapping cells changes accordingly

### Requirement: Validation rules restrict what a cell accepts

A cell MAY carry a validation rule restricting its value: a numeric or date range, a length
range, a list of allowed values from a literal list or a range, or a formula that must evaluate
to true. A rule SHALL state whether it blocks the entry or only warns.

#### Scenario: A blocking rule refuses an entry

- **WHEN** a value outside a blocking numeric range is typed
- **THEN** the entry is refused, the cell keeps its previous value, and the error message is shown

#### Scenario: A warning rule allows an override

- **WHEN** a value failing a warning rule is typed
- **THEN** the user is warned and may confirm, and confirming stores the value

#### Scenario: A list rule offers its values

- **WHEN** a cell carries a list rule sourced from a range of Vietnamese labels
- **THEN** the cell offers those labels for selection and accepts only them

### Requirement: Validation messages are authored and translated appropriately

A validation rule SHALL carry an optional input message and an optional error message, both
authored by the workbook's author and stored as written. VietCell's own validation messages —
those it generates when a rule has no authored message — SHALL be shown in the interface
language.

#### Scenario: Authored message is shown as written

- **WHEN** an author supplies a Vietnamese error message and the interface language is English
- **THEN** the author's Vietnamese message is shown unchanged

#### Scenario: Generated message follows the interface language

- **WHEN** a rule with no authored message is violated and the interface language is Vietnamese
- **THEN** VietCell's generated message is in Vietnamese and names the constraint

### Requirement: Validation applies to every path that writes a cell

Validation SHALL be enforced for typed entry, paste, fill and automation writes alike. A path
that bypasses validation SHALL do so only when explicitly asked, and SHALL report that it did.

#### Scenario: Paste is validated

- **WHEN** values violating a blocking rule are pasted over validated cells
- **THEN** the paste reports which cells were rejected and does not store the invalid values

#### Scenario: Automation write is validated

- **WHEN** an automation client writes a value violating a blocking rule
- **THEN** the command fails naming the rule and the cell

#### Scenario: Explicit bypass is reported

- **WHEN** a command is explicitly asked to write without validation
- **THEN** it writes and its result states that validation was bypassed

### Requirement: Invalid existing data is findable

VietCell SHALL be able to report every cell whose current value violates its validation rule,
including values that predate the rule, through a command available headless.

#### Scenario: Pre-existing violations are listed

- **WHEN** a validation rule is applied to a range already holding non-conforming values and the
  user asks to circle or list invalid data
- **THEN** every violating cell is reported, and the values are not changed

#### Scenario: Report is empty when data conforms

- **WHEN** the same command runs on conforming data
- **THEN** it reports no violations, distinctly from failing
