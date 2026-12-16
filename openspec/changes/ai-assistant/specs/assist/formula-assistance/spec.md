# Spec Delta

## Purpose

Lets a user describe in Vietnamese what they want computed and get a formula to review, and lets
them ask what someone else's formula actually does — both as suggestions they accept or reject,
never as edits made on their behalf.

## ADDED Requirements

### Requirement: A drafted formula is a proposal, never an applied edit

Drafting SHALL return a formula for review. It SHALL NOT write to any cell. Writing SHALL happen
only through the ordinary cell-entry command, invoked by an explicit user action, and SHALL then be
undoable as that command.

#### Scenario: Drafting changes nothing

- **WHEN** a formula is drafted for a selected cell
- **THEN** the cell's content is unchanged and no undo step was added

#### Scenario: Accepting goes through the normal command

- **WHEN** the user accepts the draft
- **THEN** the cell-entry command runs with that formula, its outcome is reported, and one undo
  reverts it

#### Scenario: Rejecting leaves no trace

- **WHEN** the user rejects or dismisses the draft
- **THEN** the document, the selection and the history are unchanged

#### Scenario: Automation cannot apply a draft in one step

- **WHEN** an automation client requests a draft
- **THEN** it receives the formula text and must issue a separate cell-entry command to apply it

### Requirement: Drafting is requested by an explicit key, never by ambient typing

A description SHALL be typable either after `=` in the formula bar or, without `=`, in a
dedicated description field opened from the formula bar's assistant control. Typing in either
place SHALL send no request by itself. A draft SHALL be requested only by an explicit trigger: a
dedicated key after `=` (distinct from the ordinary commit key), or Enter or the create control
in the description field, which never enters cell content.

#### Scenario: Typing a description alone sends nothing

- **WHEN** the user types `=` and a Vietnamese description into the formula bar, or a description
  with no `=` into the description field, without triggering a draft
- **THEN** no request is made, which the network-observing test from the fresh-install scenario
  also covers for these surfaces

#### Scenario: The trigger key requests a draft

- **WHEN** the user presses the trigger key after typing a description
- **THEN** exactly one request is composed for that description, subject to the same consent and
  payload rules as every other drafting request

#### Scenario: A description needs no leading equals sign in the description field

- **WHEN** the assistant is connected, the user opens the description field, types a Vietnamese
  description with no `=` and presses Enter
- **THEN** exactly one request is composed for the description as typed, and the resulting draft
  names the active cell it would be entered into

#### Scenario: Leaving the description field sends nothing

- **WHEN** the user closes the description field with Escape or its close control
- **THEN** no request is made and the active cell's content is unchanged

#### Scenario: Committing still works exactly as before

- **WHEN** the formula bar holds text that already parses as a formula and the user presses the
  ordinary commit key
- **THEN** the cell-entry command runs as it did before this requirement existed, and no draft
  request is made

### Requirement: A draft is validated and reported before it is offered

A drafted formula SHALL be parsed and checked before being shown. A draft that does not parse, that
names a function or a defined name that does not exist, or that references outside the grid SHALL be
reported as unusable with the reason, rather than shown as a usable suggestion.

#### Scenario: An unparseable draft is not offered

- **WHEN** the model returns text that does not parse as a formula
- **THEN** the task reports that no usable formula was produced, and nothing is shown as a draft

#### Scenario: An invented function is caught

- **WHEN** a draft calls a function that is not in the registry
- **THEN** the draft is reported as unusable naming the unknown function

#### Scenario: A valid draft shows its references

- **WHEN** a usable draft is offered
- **THEN** the ranges it references are outlined on the sheet so the user can see what it reads
  before accepting

#### Scenario: The draft is shown in the user's dialect

- **WHEN** a draft is shown with the data locale set to vi-VN
- **THEN** its arguments are separated by semicolons and its decimals by commas, while the formula
  stored on acceptance uses the interchange form

### Requirement: A draft is labelled as a draft and never as verified

The interface SHALL present a drafted formula as an unverified suggestion, SHALL state that it may
compute the wrong thing, and SHALL NOT display a correctness claim, a score, or a confidence figure
originating from the model as though VietCell had checked it.

#### Scenario: The label is explicit

- **WHEN** a draft is shown
- **THEN** it is labelled as a suggestion that has not been checked for correctness, in the
  interface language

#### Scenario: A model-reported confidence is not presented as a guarantee

- **WHEN** the provider returns a confidence value
- **THEN** VietCell does not display it as a correctness measure

#### Scenario: A preview of the computed result is marked as a preview

- **WHEN** the draft's result is previewed before acceptance
- **THEN** the preview is labelled as computed from an unaccepted suggestion

### Requirement: Explanation describes the formula without claiming it is right

Explaining a formula SHALL produce a Vietnamese description of what the formula does, structured
from the formula's own parse tree where possible, and SHALL state that the explanation may be
incomplete or wrong. It SHALL NOT assert that the formula is correct for the user's intent.

#### Scenario: The explanation follows the real structure

- **WHEN** a nested formula is explained
- **THEN** the explanation names the functions and ranges the formula actually contains, which a
  test asserts against the parse tree

#### Scenario: Correctness is not claimed

- **WHEN** an explanation is shown
- **THEN** it describes behaviour and carries the caveat, and nowhere states that the formula is
  correct

#### Scenario: A broken formula is explained as broken

- **WHEN** the explained formula contains a reference error
- **THEN** the explanation says so rather than describing what it would have done

#### Scenario: Explanation works on a formula with no context sent

- **WHEN** the referenced ranges are excluded from the assistant
- **THEN** the task is refused naming the exclusion, consistent with the consent rules

### Requirement: Assistance draws on the real function catalogue

The context a drafting task sends SHALL be built from the registry's own function list and the
workbook's own defined names and tables, so the assistant is steered toward functions that exist.
VietCell SHALL NOT rely on the model knowing which functions it has.

#### Scenario: Context names available functions

- **WHEN** a drafting payload is composed
- **THEN** it includes function names drawn from the registry, which the payload test asserts

#### Scenario: Extension functions are offered where relevant

- **WHEN** the description asks for an amount in words
- **THEN** the context includes the Vietnamese extension function, so the draft can use it

#### Scenario: Names and tables in the workbook are available

- **WHEN** the workbook defines names and tables
- **THEN** they appear in the context and a draft may reference them

### Requirement: Assistance is available headless with the same guarantees

Drafting and explaining SHALL be registered commands reachable from the command line and the agent
interface, returning the draft or explanation as data with its caveat, under the same consent,
exclusion and limit rules.

#### Scenario: The command line returns a draft as text

- **WHEN** a user drafts a formula from the command line
- **THEN** the formula text and the unverified caveat are printed, and no cell is written

#### Scenario: Consent applies headless

- **WHEN** the assistant is disabled and an automation client requests a draft
- **THEN** the command returns an unsupported outcome naming the disabled state

#### Scenario: The caveat is in the structured output

- **WHEN** the structured output form is used
- **THEN** the result carries a field marking the content as unverified model output
