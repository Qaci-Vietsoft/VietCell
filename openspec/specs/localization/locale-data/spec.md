# localization/locale-data Specification

## Purpose

Holds the conventions that decide how a locale writes a number, a currency amount and a date, so
entry and display agree with what a user in that country expects, with Vietnamese supplied as a
first-class locale.

## Requirements

### Requirement: A locale defines a documented set of conventions

A locale SHALL supply the decimal separator, the grouping separator, the grouping pattern, the
list separator, the currency symbol with its position and spacing, short and long date patterns,
time patterns, month and day names in long and short form, the meridiem indicators, and the
first day of the week. Every one SHALL be data, not code.

#### Scenario: A locale is complete or rejected

- **WHEN** a locale definition omits one of the required conventions
- **THEN** loading it fails naming the missing convention, rather than falling back silently

#### Scenario: Conventions are reported to callers

- **WHEN** the display or entry path asks the active locale for its decimal separator
- **THEN** it receives the locale's value with no hard-coded default involved

### Requirement: Vietnamese locale values are specified

The vi-VN locale SHALL use a comma as the decimal separator, a dot as the grouping separator,
groups of three digits, a semicolon as the list separator, the đồng symbol placed after the
amount with a non-breaking space, day-month-year date order, 24-hour time, Vietnamese month and
day names, and Monday as the first day of the week.

#### Scenario: A Vietnamese amount displays conventionally

- **WHEN** one and a half million đồng is displayed under vi-VN currency conventions
- **THEN** the integer part is dot-grouped, the decimal separator is a comma, and the đồng symbol
  follows the amount

#### Scenario: Week starts on Monday

- **WHEN** a weekday calculation or a calendar surface uses the first day of the week under vi-VN
- **THEN** Monday is treated as the first day

#### Scenario: Vietnamese day names are used

- **WHEN** a long date is displayed under vi-VN
- **THEN** the weekday and month names are the Vietnamese ones

### Requirement: The list separator is the function argument separator

The locale's list separator SHALL also separate function arguments when a user types or reads a
formula, so a locale that uses a comma as the decimal separator does not make formulas
ambiguous. The separator stored in a file SHALL remain the interchange comma.

#### Scenario: A Vietnamese user types a semicolon

- **WHEN** the data locale is vi-VN and a user types a two-argument function separating the
  arguments with a semicolon
- **THEN** the formula parses, and the arguments are the two the user intended

#### Scenario: Stored formula keeps the interchange separator

- **WHEN** that formula is saved and the file is inspected
- **THEN** its arguments are separated by a comma, so another application reads it correctly

#### Scenario: The wrong separator is reported, not guessed

- **WHEN** the data locale is vi-VN and a user separates arguments with a comma that is also the
  decimal separator, making the formula ambiguous
- **THEN** entry fails with a message naming the expected separator, in the interface language

### Requirement: A workbook records the locale its content was authored in

A workbook SHALL store the data locale it was authored under. Opening it SHALL keep stored values
and format codes unchanged and display them under the reader's active data locale, and SHALL
report in the file's open result which locale the content was authored in.

#### Scenario: Opening a foreign-locale workbook

- **WHEN** a workbook authored under a comma-grouping locale is opened by a vi-VN user
- **THEN** the numbers are unchanged and display with dot grouping, and the open result names the
  authoring locale

#### Scenario: Authoring locale is preserved on save

- **WHEN** a vi-VN user edits and saves a workbook authored elsewhere
- **THEN** the stored authoring locale is updated to vi-VN and no stored value is rewritten

### Requirement: The data locale is selectable and independent of the interface language

The data locale SHALL be settable by the user, SHALL default to the operating system's regional
setting, and SHALL be changeable without restarting. Changing it SHALL NOT change the interface
language, and SHALL NOT rewrite stored values or format codes.

#### Scenario: Locale change redisplays without rewriting

- **WHEN** the user switches the data locale while a workbook is open
- **THEN** displayed numbers and dates follow the new locale immediately and no cell value changes

#### Scenario: Interface language is unaffected

- **WHEN** the data locale changes to vi-VN with the interface language set to English
- **THEN** the interface stays English

#### Scenario: Locale change is undoable only if it changed content

- **WHEN** the data locale changes and no content changed
- **THEN** no undo step is added, as the session-state requirement in
  `engine/session-and-history` requires

### Requirement: An unsupported locale degrades visibly

When the operating system reports a locale VietCell has no definition for, VietCell SHALL fall
back to a documented default, and SHALL tell the user which locale was requested and which was
used, rather than appearing to support it.

#### Scenario: Unknown system locale is reported

- **WHEN** VietCell starts on a system whose locale has no definition
- **THEN** the documented default locale is active and a notice names the requested locale and
  the substitute

#### Scenario: Fallback is not silent in automation

- **WHEN** an automation client reads the active locale after such a fallback
- **THEN** the result reports the substitution, not merely the substitute
