# Spec Delta

## ADDED Requirements

### Requirement: A workbook records a time zone independent of its data locale
`workbook.settings` SHALL accept and store a time zone alongside locale and recalculation mode,
defaulting to Asia/Ho_Chi_Minh when none was set. The time zone SHALL be settable without
changing the data locale or recalculation mode, and SHALL NOT be rewritten by changing either of
the other two.

#### Scenario: Time zone defaults to Asia/Ho_Chi_Minh
- **WHEN** `workbook.settings` is read on a workbook that never set a time zone
- **THEN** its time zone is Asia/Ho_Chi_Minh

#### Scenario: Setting the time zone leaves locale and recalculation mode alone
- **WHEN** `workbook.settings` sets only the time zone
- **THEN** the data locale and recalculation mode remain whatever they were before the call

#### Scenario: Changing locale or recalculation mode leaves the time zone alone
- **WHEN** `workbook.settings` changes the recalculation mode without naming a time zone
- **THEN** the stored time zone is unchanged

#### Scenario: An empty time zone is refused
- **WHEN** `workbook.settings` is called with an explicitly empty time zone
- **THEN** it fails in Vietnamese rather than storing a blank value
