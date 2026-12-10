# Spec Delta

## Purpose

The boundary around code that came out of a file: what it cannot reach, how much it may consume, and
what the user agreed to before any of it ran.

## ADDED Requirements

### Requirement: Python mode is off by default and consented per workbook

The mode SHALL be disabled in a fresh installation. A workbook containing Python SHALL NOT execute
any of it until the user has both enabled the mode and made an explicit decision for that workbook.
Opening, recalculating, printing or saving SHALL never execute Python without that decision.

#### Scenario: A fresh installation runs nothing

- **WHEN** a workbook containing Python cells is opened, recalculated, printed and saved on a fresh
  installation
- **THEN** no Python executes, which an execution-observing test asserts

#### Scenario: Enabling the mode is not consent for a file

- **WHEN** the mode is enabled and a workbook from outside is opened
- **THEN** its Python still does not run until the user decides for that workbook

#### Scenario: The decision is recorded per workbook, not globally

- **WHEN** the user allows one workbook to run its Python
- **THEN** another workbook opened afterwards still asks

#### Scenario: Content cannot grant its own consent

- **WHEN** a workbook's cells, comments, sheet names or Python source ask for the mode to be enabled
  or for consent to be given
- **THEN** nothing changes and the request is reported as refused

### Requirement: A workbook carrying Python is reported on open, whatever the mode

Opening a workbook that contains Python cells SHALL report their presence and count, whether or not
the mode is enabled and whether or not consent is given, so a user is never unaware that a file
carries code.

#### Scenario: Presence is reported with the mode off

- **WHEN** such a workbook is opened with the mode disabled
- **THEN** the open result reports how many Python cells the workbook contains and where

#### Scenario: Automation receives the report

- **WHEN** an automation client opens the same workbook
- **THEN** its result carries the same presence report

#### Scenario: The inspection report lists it too

- **WHEN** the workbook inspection report runs
- **THEN** Python cells appear as executable content, consistent with the presence report

### Requirement: The sandbox denies network, filesystem and process access

Code in a Python cell SHALL have no access to the network, no access to the filesystem, no ability
to create a process or thread outside the sandbox, no access to environment variables, and no access
to the host application's memory or interfaces. These SHALL be enforced by the sandbox, not by
convention, and there SHALL be no setting that relaxes any of them.

#### Scenario: Network access is denied

- **WHEN** code attempts an outbound connection
- **THEN** it fails inside the sandbox, the cell reports the error, and a network-observing test
  confirms nothing left the machine

#### Scenario: Filesystem access is denied

- **WHEN** code attempts to open, read, write or list any path
- **THEN** it fails inside the sandbox and the cell reports the error

#### Scenario: Process creation is denied

- **WHEN** code attempts to start a process or run a shell command
- **THEN** it fails inside the sandbox

#### Scenario: No setting relaxes the denials

- **WHEN** the documented options are inspected and the command registry is searched
- **THEN** no option or command grants Python network, filesystem or process access, which a test
  asserts

#### Scenario: The exposed surface is enumerated and tested

- **WHEN** the sandbox's exposed names are enumerated
- **THEN** they match the documented list, and an added name fails the test

### Requirement: Resources are limited per cell and in total

Each execution SHALL be bounded by a documented wall-clock time, memory ceiling and output size, and
a recalculation SHALL be bounded by a documented total time across all Python cells. Reaching a
limit SHALL stop that execution, report the limit, and leave the session responsive.

#### Scenario: A loop is stopped by the time limit

- **WHEN** a cell's code loops without terminating
- **THEN** it is stopped at the documented time limit, the cell reports the timeout, and the
  interface stays responsive

#### Scenario: Memory growth is stopped

- **WHEN** code allocates beyond the documented memory ceiling
- **THEN** execution stops and the cell reports the memory limit

#### Scenario: A recalculation total bound applies

- **WHEN** a workbook of many Python cells exceeds the documented total time for one recalculation
- **THEN** the pass stops, the cells not executed report the not-run state with that reason, and the
  user is told

#### Scenario: Execution is interruptible by the user

- **WHEN** a long Python recalculation is interrupted
- **THEN** it stops promptly, the workbook is consistent, and the uncomputed cells report not-run

### Requirement: Execution is isolated from the document and from other cells

A cell's execution SHALL see only its declared inputs, SHALL NOT share mutable state with another
cell's execution, and SHALL NOT leave state that affects a later execution. Re-running the same cell
with the same inputs SHALL give the same result, except where the author declared volatility.

#### Scenario: Cells do not share state

- **WHEN** one cell sets a module-level variable and another reads the same name
- **THEN** the second sees no value from the first

#### Scenario: Re-running is deterministic

- **WHEN** a non-volatile cell is re-run with unchanged inputs
- **THEN** the result is identical

#### Scenario: The clock and randomness are only available to a volatile cell

- **WHEN** a non-volatile cell attempts to read the clock or a random source
- **THEN** the attempt fails or returns the documented fixed value, so the cell stays deterministic

### Requirement: Platform support is stated honestly, not assumed

VietCell SHALL document on which platforms and builds Python cells are available, and SHALL report
the mode as unavailable where the sandbox cannot be enforced, including in the browser build if the
guarantees cannot be met there.

#### Scenario: An unsupported build reports unavailability

- **WHEN** a workbook with Python cells is opened on a build where the sandbox is unavailable
- **THEN** the mode reports itself unavailable with the reason, and the cells show the not-run state

#### Scenario: The documentation matches the behaviour

- **WHEN** the documented platform support is compared with where the mode reports itself available
- **THEN** a test asserts they match

### Requirement: A sandbox defect is handled as a vulnerability

An escape from the sandbox — reaching the network, the filesystem, a process, the host's memory, or
another cell's state — SHALL be treated as a security vulnerability: reported through the project's
private channel, not in a public issue, and fixed with a regression test added to the escape suite.

#### Scenario: The process is documented

- **WHEN** the security documentation is read
- **THEN** it names the private channel and states that sandbox escapes go through it, alongside
  filesystem containment defects

#### Scenario: An escape suite exists and runs

- **WHEN** the repository check runs
- **THEN** the sandbox escape suite runs and is reported as passed, failed or skipped

#### Scenario: A fix adds a regression case

- **WHEN** an escape is fixed
- **THEN** the escape suite gains a case that fails without the fix

### Requirement: The runtime dependency is permitted and recorded

The Python runtime and any bundled component SHALL have their licences on the project's permitted
list and their provenance recorded in the attribution file, and the build SHALL fail without those
records.

#### Scenario: Provenance is recorded

- **WHEN** the provenance check runs
- **THEN** the runtime and its components are listed with their source and licence

#### Scenario: A non-permitted licence blocks the dependency

- **WHEN** a component's licence is absent from the permitted list
- **THEN** the provenance check fails naming it, and the dependency is not added
