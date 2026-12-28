## MODIFIED Requirements

### Requirement: Every data tool is a command available headless and reports its effect

Each operation in this capability SHALL be a registered command reachable from the command line
and the agent interface, SHALL be a single undo step, and SHALL report in its result what it
changed, what it skipped and why — never a bare success.

#### Scenario: Automation receives the full effect report

- **WHEN** an automation client removes duplicates and consolidates ranges
- **THEN** each result reports the counts, the skipped cells and the reasons

#### Scenario: Each operation is one undo step

- **WHEN** any of these operations is performed and undone once
- **THEN** the workbook returns to its exact previous state

#### Scenario: A partial outcome is not reported as success

- **WHEN** an operation completes but skipped rows or cells
- **THEN** its outcome is success with warnings or partial, naming what was skipped

#### Scenario: A tool that writes a result block does not overwrite data silently

- **WHEN** descriptive statistics are asked for A1:A3 with the result placed at C1 while C2 holds text,
  or placed at A3 so the result would cover the input
- **THEN** the command fails naming the destination, nothing is written and no undo step is added;
  with an empty destination the result is written and the command reports the range it wrote

