# calc/function-coverage Specification

## Purpose

Says which function categories VietCell covers, how coverage is measured honestly, and what
accuracy a numeric function owes, so the project can report where it stands without overstating
it and a user is never handed a plausible-looking wrong number.

## Requirements

### Requirement: Covered categories are declared

VietCell SHALL declare the function categories it covers — at least mathematics and
trigonometry, statistics, lookup and reference, text, logic, date and time, financial,
information, engineering, and database — and SHALL assign every registered function to exactly
one of them.

#### Scenario: Every function has a category

- **WHEN** the catalogue is enumerated
- **THEN** each function reports exactly one declared category

#### Scenario: An unassigned category fails a test

- **WHEN** a function is registered with a category outside the declared set
- **THEN** a test fails naming the function and the category

### Requirement: Coverage is measured against a cited published list, not estimated

Coverage SHALL be computed by comparing the registry against a published function list whose
source and retrieval date are recorded in the repository. The report SHALL state the list's
source, so the number can be checked.

#### Scenario: Coverage report cites its source

- **WHEN** the coverage report is generated
- **THEN** it names the published list, its retrieval date, and the counts on both sides

#### Scenario: A stale source is visible

- **WHEN** the recorded list is older than the documented refresh interval
- **THEN** the report says the source is stale rather than presenting the number as current

### Requirement: Coverage distinguishes present from working

The coverage report SHALL report three numbers: functions present by name, functions that compute
their documented result for every case they claim, and functions present but incomplete. A
function SHALL NOT be counted as working on the strength of its name alone.

#### Scenario: An incomplete function is counted separately

- **WHEN** a function is registered but handles only part of its documented behaviour
- **THEN** the report counts it as present and incomplete, not as working

#### Scenario: Report totals are consistent

- **WHEN** the report is generated
- **THEN** present equals working plus incomplete, which a test asserts

### Requirement: An incomplete function reports its limits instead of guessing

A function that cannot compute its documented result for a given input SHALL return an error that
says the case is unsupported, and the interface, the command line and the agent interface SHALL
present it as unsupported. It SHALL NOT return a plausible value, a zero, or a silently
approximated result.

#### Scenario: Unsupported case is named

- **WHEN** a registered function receives an input case it does not implement
- **THEN** it returns an unsupported result naming the function and the case, in the interface
  language

#### Scenario: Automation sees the same refusal

- **WHEN** an automation client evaluates that case
- **THEN** the result is an unsupported outcome, not a value

#### Scenario: A placeholder implementation cannot ship silently

- **WHEN** a function is registered whose body does not implement its declared behaviour and is
  not marked incomplete
- **THEN** a test fails naming the function

### Requirement: Functions reaching outside the workbook are absent, not stubbed

Functions whose documented behaviour requires a web request, an external data connection, or a
cube query SHALL be absent from the registry until a change implements them, and their absence
SHALL be listed in the coverage report. They SHALL NOT be registered as stubs.

#### Scenario: Absence is documented

- **WHEN** the coverage report is generated
- **THEN** each deliberately absent function is listed with the reason

#### Scenario: A formula using an absent function reports the name error

- **WHEN** a workbook containing such a function is opened
- **THEN** the cell shows the unknown-name error, and the open result reports the unsupported
  function by name

### Requirement: Numeric functions state and meet an accuracy expectation

Each numeric function SHALL document the accuracy expected of it, and SHALL be tested against
independently computed reference values at that accuracy. Where results are inherently
approximate, the documentation SHALL say so rather than implying exactness.

#### Scenario: Reference values are independent

- **WHEN** a statistical function's tests are reviewed
- **THEN** its expected values come from a cited reference computed independently of VietCell's
  own implementation

#### Scenario: Accuracy is asserted as a tolerance, not an exact equality

- **WHEN** a floating-point result is tested
- **THEN** the assertion is against the documented tolerance rather than an exact value VietCell
  happened to produce

#### Scenario: Approximation is disclosed

- **WHEN** a function uses an iterative or approximate method
- **THEN** its documentation states the method's limits and the function reports non-convergence
  as an error rather than returning its last iterate

### Requirement: Every function has edge-case tests

A function SHALL ship with tests covering its documented edge behaviour: empty input, blanks,
text that looks numeric, logicals, errors in range arguments, boundary numbers, and the omitted
and maximum argument counts its declaration allows.

#### Scenario: Edge coverage is enforced per function

- **WHEN** a function is added without tests for the edge cases its declaration implies
- **THEN** a coverage check fails naming the function and the missing case class

#### Scenario: Date functions are tested under both date systems

- **WHEN** a date or time function's tests run
- **THEN** they cover both the 1900 and the 1904 date systems

#### Scenario: Text functions are tested with Vietnamese text

- **WHEN** a text function's tests run
- **THEN** they include Vietnamese input with diacritics, and assert character-based rather than
  byte-based behaviour

### Requirement: Coverage and parity reporting is a repository command

A repository command SHALL regenerate the coverage report into a committed document, and the
check SHALL fail when the committed document is out of date, so the published number cannot drift
from the registry.

#### Scenario: Stale committed report fails the check

- **WHEN** a function is added and the report is not regenerated
- **THEN** the repository check fails naming the stale document

#### Scenario: Report is regenerated deterministically

- **WHEN** the command runs twice with no change
- **THEN** the output is byte-identical
