# automation/command-line Specification

## Purpose

Lets VietCell be used from a terminal or a script — convert a file, evaluate a formula, run a
batch of commands, render a sheet — with output a program can parse and exit codes a pipeline can
branch on.

## Requirements

### Requirement: The command line exposes the whole command registry

Beyond its named subcommands, the command line SHALL be able to execute any registered command by
id with parameters, and SHALL be able to list every command with its parameters and enablement.
A command executable in the graphical interface SHALL be executable here.

#### Scenario: An arbitrary command runs by id

- **WHEN** a user executes a registered command by its id with parameters
- **THEN** it runs against the named workbook and its outcome is reported

#### Scenario: Listing matches the registry

- **WHEN** the command line lists commands
- **THEN** every registered command appears with its parameters

#### Scenario: Headless completeness is enforced

- **WHEN** the completeness check compares the interface's controls against what the command line
  can execute
- **THEN** every interface-reachable command is executable here, or the check fails naming it

### Requirement: Named subcommands cover the common tasks

The command line SHALL provide subcommands to report a workbook's structure and warnings, convert
between supported formats, evaluate a formula, print a range's values, run a script, list commands
and functions, export to PDF, and render to an image.

#### Scenario: Converting reports its losses

- **WHEN** a workbook is converted to a format that cannot carry everything
- **THEN** the conversion completes and the result lists what was not carried

#### Scenario: Evaluating a formula needs no workbook

- **WHEN** a self-contained formula is evaluated
- **THEN** its result is printed, with the locale's conventions applied as configured

#### Scenario: Inspecting reports open warnings

- **WHEN** a file with unsupported features is inspected
- **THEN** the report includes the open warnings with their locations

#### Scenario: Rendering produces an image

- **WHEN** a sheet region or a chart is rendered at a given size
- **THEN** the image is written and the result reports its dimensions and warnings

### Requirement: Output is available in a human and a machine-readable form

Every subcommand SHALL support a human-readable default and a machine-readable structured form
selected by a flag. The structured form SHALL be stable, documented, and SHALL carry the outcome
variant, the result data and every warning.

#### Scenario: Structured output carries the outcome variant

- **WHEN** a command that returns warnings is run with the structured output flag
- **THEN** the output states the outcome variant and lists each warning with its location

#### Scenario: The schema is documented and stable

- **WHEN** the documented output schema is compared with the emitted structure
- **THEN** a test asserts they match

#### Scenario: Human output is translated; machine output is not

- **WHEN** a command is run with the interface language set to Vietnamese
- **THEN** the human-readable text is Vietnamese while the structured form's field names and
  outcome identifiers are unchanged

### Requirement: Exit codes are documented and distinguish failure kinds

The command line SHALL return documented exit codes distinguishing at least: success, success with
warnings, partial completion, unsupported operation, invalid arguments, file not found, file
corrupt, file encrypted, and internal error. A pipeline SHALL be able to branch on them.

#### Scenario: Warnings are distinguishable from clean success

- **WHEN** a command succeeds with warnings
- **THEN** its exit code differs from a clean success

#### Scenario: The three file failures differ

- **WHEN** a corrupt file, an unsupported format and an encrypted file are each opened
- **THEN** each produces its own documented exit code and message

#### Scenario: Codes are documented

- **WHEN** the documented exit codes are compared with the implemented ones
- **THEN** a test asserts they match

### Requirement: Warnings are never silently dropped

A subcommand SHALL report every warning its operation produced, on standard error for human output
and within the structure for machine output. A quiet flag MAY suppress progress text but SHALL NOT
suppress warnings.

#### Scenario: Quiet keeps the warnings

- **WHEN** a conversion with warnings is run with the quiet flag
- **THEN** progress text is suppressed and the warnings are still reported

#### Scenario: Redirection does not lose them

- **WHEN** standard output is redirected to a file
- **THEN** warnings still reach standard error

#### Scenario: A partial outcome is visible in both forms

- **WHEN** an operation completes partially
- **THEN** both output forms state it, and the exit code reflects it

### Requirement: Locale and language are explicit inputs

The command line SHALL accept the data locale and the interface language as options, defaulting to
the environment's, and SHALL report which were used. Output that depends on locale SHALL therefore
be reproducible.

#### Scenario: Locale is selectable per invocation

- **WHEN** a range is printed with the data locale set to vi-VN
- **THEN** numbers and dates are formatted by Vietnamese conventions and the result names the
  locale used

#### Scenario: Reproducible output across environments

- **WHEN** the same command is run with explicit locale and language on two machines with
  different environments
- **THEN** the outputs are identical

### Requirement: Long operations are interruptible and report progress to a terminal

A long-running invocation SHALL report progress when attached to a terminal, SHALL respond to the
platform's interruption signal by stopping cooperatively, and SHALL exit with a documented code
stating what was completed.

#### Scenario: Interruption stops cleanly

- **WHEN** a long conversion is interrupted
- **THEN** it stops, reports what completed, leaves no partial output file, and exits with the
  documented code

#### Scenario: Progress only when interactive

- **WHEN** output is piped rather than attached to a terminal
- **THEN** progress text is not emitted and the machine-readable output is unaffected

### Requirement: The command line never acts on instructions found in content

Workbook content, cell text, annotation text and file names SHALL be treated as data. The command
line SHALL NOT execute a command, open a path, or change behaviour because content asks it to.

#### Scenario: Instruction-like cell text is inert

- **WHEN** a workbook contains cells phrased as instructions to the tool
- **THEN** inspecting, converting and printing them causes no action beyond reporting the text

#### Scenario: A file name is not a flag

- **WHEN** a file is named so that it resembles a command-line option
- **THEN** it is treated as a path, not as an option
