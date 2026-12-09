# automation/scripts-and-recording Specification

## Purpose

Lets a user capture a sequence of actions and play it back — the useful part of a macro — without
introducing a language that evaluates code, so a recording can be read, reviewed and trusted.

## Requirements

### Requirement: A script is a sequence of commands with parameters, not code

A script SHALL be an ordered list of entries, each naming a registered command and its parameters.
There SHALL be no expression evaluation, no control flow beyond a documented repeat count, and no
mechanism to invoke anything outside the command registry.

#### Scenario: A script is readable as a list

- **WHEN** a script is inspected
- **THEN** it reads as command ids with parameters, with no code to interpret

#### Scenario: An unknown command id is refused before running

- **WHEN** a script names a command that is not registered
- **THEN** running it fails naming the entry and the unknown id, before any entry executes

#### Scenario: There is no escape to arbitrary execution

- **WHEN** the script format is inspected for a way to execute code or a process
- **THEN** none exists, which a test asserts

### Requirement: Recording captures what the user did as commands

Recording SHALL capture each executed command with the parameters it ran with, in order. A command
declared non-recordable SHALL be omitted. Selection changes SHALL be captured only where a command
expresses them.

#### Scenario: A session records as commands

- **WHEN** a user records a session of formatting and editing
- **THEN** the script holds those commands with their parameters in order

#### Scenario: The stop action is not recorded

- **WHEN** the user stops a running script while recording
- **THEN** the stop command is absent from the recording, so replaying cannot stop its own run

#### Scenario: A failed command is not recorded as successful

- **WHEN** a command fails during recording
- **THEN** it is either omitted or recorded with a marker that it failed, as documented, and never
  as a plain success

### Requirement: Replay runs as one undo step and rolls back on failure

Replaying a script SHALL run its entries inside one undo group, so a single undo reverts the whole
replay. If an entry fails, the replay SHALL stop, roll the group back, and report which entry
failed and why.

#### Scenario: A replay undoes as one

- **WHEN** a thirty-entry script is replayed and the user undoes once
- **THEN** every change is reverted

#### Scenario: Failure rolls back and names the entry

- **WHEN** the twelfth entry fails
- **THEN** the first eleven are reverted and the result names entry twelve and the failure

#### Scenario: Continue-on-failure is explicit

- **WHEN** a replay is requested with the documented continue-on-failure option
- **THEN** it proceeds past failures and the result lists every failed entry, and the outcome is
  partial rather than success

### Requirement: Replay can be stepped and inspected

A script SHALL be runnable one entry at a time, reporting after each the entry executed, its
outcome and the resulting selection, so a user or a test can inspect progress. Stepping SHALL be
available headless.

#### Scenario: Stepping reports after each entry

- **WHEN** a script is stepped
- **THEN** each step reports the entry, its outcome and the resulting selection

#### Scenario: A stepped run can be abandoned

- **WHEN** a stepped run is abandoned part-way
- **THEN** the open group is rolled back and undo works normally again

#### Scenario: Stepping is available headless

- **WHEN** an automation client steps a script
- **THEN** it receives the same per-entry reports

### Requirement: A running script can be stopped and the state recovered

A running or abandoned script SHALL be stoppable by the user through a command that rolls back the
groups it left open. That command SHALL NOT be recordable and SHALL NOT be invocable as a script
entry.

#### Scenario: Stopping restores undo

- **WHEN** a long replay is stopped
- **THEN** its changes are rolled back and undo works on that document again

#### Scenario: A script cannot stop itself

- **WHEN** a script entry names the stop command
- **THEN** loading the script fails naming that entry as not permitted

### Requirement: Scripts are stored as readable files and are portable

A script SHALL be stored in a documented, human-readable text format that a reviewer can read and
a version-control system can diff, and SHALL be portable between machines and platforms. Paths
inside a script SHALL be resolved relative to a documented base and SHALL be subject to the
sandbox.

#### Scenario: A script is reviewable in a diff

- **WHEN** a script is committed and changed
- **THEN** the diff shows the command entries that changed

#### Scenario: Paths in a script are sandboxed

- **WHEN** a script entry names a file outside the configured roots
- **THEN** that entry is refused with the containment error and the replay reports it

#### Scenario: Vietnamese parameters round-trip

- **WHEN** a script holds Vietnamese text parameters, is saved and reloaded
- **THEN** the parameters are unchanged, with diacritics intact

### Requirement: Scripts respect locale explicitly

A script SHALL record the data locale its parameters were captured under, and replay SHALL use the
recorded locale unless overridden, so a script recorded under vi-VN behaves identically on a
machine configured differently.

#### Scenario: A vi-VN recording replays identically elsewhere

- **WHEN** a script recorded under vi-VN is replayed on a machine whose locale differs
- **THEN** the results match the original run, and the result reports the locale used

#### Scenario: Override is explicit and reported

- **WHEN** a replay overrides the recorded locale
- **THEN** the result states which locale was used

### Requirement: Script execution is bounded and never panics

Script loading and replay SHALL impose documented limits on entry count, repeat count, parameter
size and total run time, SHALL report an error naming the limit, and SHALL never panic or hang on
any script file, including malformed and hostile ones.

#### Scenario: Entry limit is named

- **WHEN** a script exceeds the documented entry count
- **THEN** loading fails naming the limit before any entry runs

#### Scenario: A hostile script file is rejected cleanly

- **WHEN** the hostile script corpus is loaded — malformed syntax, enormous parameters, deeply
  nested structures, absurd repeat counts
- **THEN** each is rejected with an error and none panics

#### Scenario: Run time limit stops and reports

- **WHEN** a replay exceeds the documented run time
- **THEN** it stops, rolls back or reports a partial outcome as documented, and names the limit
