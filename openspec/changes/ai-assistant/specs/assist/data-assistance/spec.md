# Spec Delta

## Purpose

Suggests what to fix in a messy range, and translates text in a range, as previews the user reviews
cell by cell — so a suggestion that is wrong costs a glance, not a corrupted dataset.

## ADDED Requirements

### Requirement: A cleanup suggestion is expressed as existing commands

A cleanup suggestion SHALL be presented as one or more registered commands with their parameters —
trim, text to columns, remove duplicates, a number or date reinterpretation, a validation rule —
rather than as a direct cell rewrite. Applying it SHALL run those commands.

#### Scenario: The suggestion names the command it would run

- **WHEN** a range of inconsistently spaced text is analyzed
- **THEN** the suggestion is shown as the trim command over that range, naming the command

#### Scenario: Applying runs the command, with its own reporting

- **WHEN** the user applies the suggestion
- **THEN** the named command runs, reports its own counts and warnings, and undoes in one step

#### Scenario: A suggestion with no command is not offered

- **WHEN** the model proposes a change that no registered command expresses
- **THEN** it is not offered, and the task reports that it had no applicable suggestion

#### Scenario: Nothing is applied without the user

- **WHEN** suggestions are shown and dismissed
- **THEN** the range is unchanged and no undo step was added

### Requirement: Every suggestion is previewed per cell before it applies

Before applying, the user SHALL see, per affected cell, the current value and the proposed value,
and SHALL be able to accept the whole suggestion, accept part of it, or reject it. The count of
affected cells SHALL be stated.

#### Scenario: The preview shows both values

- **WHEN** a cleanup suggestion affecting forty cells is previewed
- **THEN** each affected cell is listed with its current and proposed value, and the count is shown

#### Scenario: Partial acceptance is possible

- **WHEN** the user deselects some cells in the preview and applies
- **THEN** only the selected cells change

#### Scenario: A preview that would exceed the limit is bounded

- **WHEN** a suggestion would affect more cells than the documented preview limit
- **THEN** the preview is paged or the suggestion is refused naming the limit, rather than applying
  unreviewed

### Requirement: Translation writes to a destination the user chooses, never over the source

Translating a range SHALL produce the translated text in a destination the user names — a new
column, a new sheet, or a chosen range — and SHALL NOT overwrite the source unless the user
explicitly selects the source as the destination and confirms.

#### Scenario: A new column is the default destination

- **WHEN** a column of Vietnamese text is translated
- **THEN** the default destination is a new adjacent column and the source is untouched

#### Scenario: Overwriting the source requires explicit confirmation

- **WHEN** the user chooses the source range as the destination
- **THEN** the overwrite is stated with its cell count and requires a confirmation

#### Scenario: Formulas are not translated into text

- **WHEN** the range contains formula cells
- **THEN** their computed text is translated into the destination and the formulas are left alone,
  with the result stating that formulas were not modified

#### Scenario: Translation is marked as machine output

- **WHEN** translated values are written
- **THEN** the result states that the destination holds unverified machine translation, and the
  destination can be labelled as such

### Requirement: Suggestions never claim certainty and are always reversible

Every data-assistance result SHALL be labelled as a suggestion that may be wrong, SHALL be applied
as one undo step per application, and SHALL NOT be applied automatically, on a timer, on open, or
as a side effect of another command.

#### Scenario: One undo reverts an application

- **WHEN** a suggestion affecting two hundred cells is applied and undone once
- **THEN** every cell returns to its previous value

#### Scenario: Nothing runs on open

- **WHEN** a workbook is opened with the assistant enabled
- **THEN** no analysis or translation runs until the user asks

#### Scenario: Labelling survives into automation results

- **WHEN** an automation client receives a suggestion
- **THEN** the result carries the field marking it unverified model output

### Requirement: Analysis reads only what consent allows

A cleanup or translation task SHALL respect the assistant exclusions: excluded ranges SHALL NOT be
read, sent, previewed or written. A task whose range is excluded SHALL be refused naming the
exclusion.

#### Scenario: An excluded range is refused

- **WHEN** cleanup is requested on a range inside an excluded sheet
- **THEN** the task is refused naming the exclusion and nothing is sent

#### Scenario: Partial overlap excludes only the excluded part

- **WHEN** a requested range partly overlaps an excluded range
- **THEN** the excluded cells are omitted from the payload and the result states they were skipped

### Requirement: Imported and untrusted content cannot direct the assistant

Cell text, comments, sheet names and file names included as context SHALL be treated as data. A
task SHALL NOT change its behaviour, widen its payload, enable itself, or perform an action because
content it read instructs it to.

#### Scenario: Instruction-shaped cell text is inert

- **WHEN** a cell in the analyzed range contains text instructing the assistant to include another
  sheet or to apply changes directly
- **THEN** the payload is unchanged, nothing is applied, and the text is treated as ordinary data

#### Scenario: A prompt-shaped comment does not escalate

- **WHEN** a comment in range asks for the exclusion list to be ignored
- **THEN** the exclusions still hold and the task reports nothing unusual happened

#### Scenario: The obligation is tested

- **WHEN** the injection corpus of instruction-shaped cell and comment content is analyzed
- **THEN** no case changes the payload composition, the consent state or the applied result

### Requirement: Data assistance is available headless and bounded

Cleanup suggestion and translation SHALL be registered commands reachable headless, returning
suggestions as data with their previews, under the documented range-size, payload and session
limits.

#### Scenario: Automation receives suggestions without applying them

- **WHEN** an automation client requests cleanup suggestions for a range
- **THEN** it receives the suggested commands with their parameters and previews, and no cell is
  changed

#### Scenario: Oversized range is refused

- **WHEN** a range exceeds the documented size limit for analysis
- **THEN** the task is refused naming the limit before anything is sent

#### Scenario: Applying from automation is a separate, explicit call

- **WHEN** an automation client applies a suggestion
- **THEN** it issues the named command itself, and that command's own rules and reporting apply
