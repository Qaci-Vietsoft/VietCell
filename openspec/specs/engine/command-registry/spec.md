# engine/command-registry Specification

## Purpose

Makes every user-visible action in VietCell one named, parameterized, discoverable command, so
the interface, the command line and the agent interface all reach the same behaviour and no
feature exists that only a mouse can trigger.

## Requirements

### Requirement: Commands are the only way to change engine state

Every change to a document SHALL happen by executing a registered command. Interface panels,
menus, keyboard shortcuts, the command line and the agent interface SHALL all call the same
execution entry point, and SHALL NOT mutate document state by any other path.

#### Scenario: A panel applies a change

- **WHEN** a user changes a setting in an interface panel
- **THEN** the panel executes the registered command for that change and renders the result,
  rather than writing to the document directly

#### Scenario: Direct mutation is rejected in review

- **WHEN** code outside the command layer writes to document state
- **THEN** the repository check for that boundary fails and names the call site

### Requirement: Stable command identity

Each command SHALL have a unique, stable, machine-readable identifier that does not change with
the interface language or layout. Identifiers SHALL be namespaced by the area they belong to,
and primitive data operations SHALL have identifiers independent of any menu placement.

#### Scenario: Identifier is language-independent

- **WHEN** the interface language changes from English to Vietnamese
- **THEN** every command identifier is unchanged, and a saved automation script keeps working

#### Scenario: A primitive has its own identifier

- **WHEN** an automation client needs to set a range of values without reference to a menu
- **THEN** a primitive command for setting range values exists with its own identifier

### Requirement: Declared parameters with defaults

Each command SHALL declare its parameters, each parameter's type, and whether it is required.
A command invoked with no parameters SHALL either run with documented defaults or return an
error naming the missing parameter. It SHALL NOT silently do nothing.

#### Scenario: Omitted optional parameter uses its default

- **WHEN** a command with an optional parameter is executed without it
- **THEN** it runs using the documented default and the result reports which default was applied

#### Scenario: Missing required parameter is named

- **WHEN** a command is executed without a required parameter
- **THEN** execution fails with an error naming that parameter, and the document is unchanged

### Requirement: Invocation with no parameters does not open a dialog

Executing a command programmatically SHALL run it. A dialog SHALL appear only when the command
is invoked through the interface in a way documented to collect input first, and the dialog
SHALL be requested by the command result rather than opened by the engine.

#### Scenario: Automation call runs without a dialog

- **WHEN** the agent interface executes a command that the interface normally presents with a
  dialog, supplying its parameters
- **THEN** the command runs to completion and no dialog is involved

#### Scenario: Menu invocation requests input

- **WHEN** the user picks that command from a menu without supplying parameters
- **THEN** the result asks the interface to collect the parameters, and nothing changes until
  the user confirms

### Requirement: Enablement is declared and queryable

Each command SHALL declare a predicate that reports whether it can run in the current state.
The interface SHALL use that predicate to disable controls, and executing a disabled command
SHALL fail with a reason rather than corrupt state.

#### Scenario: Interface disables an inapplicable command

- **WHEN** the selection makes a command inapplicable
- **THEN** its control is disabled and exposes the reason to assistive technology

#### Scenario: Disabled command executed anyway

- **WHEN** an automation client executes a command whose predicate reports it cannot run
- **THEN** execution fails with that reason and the document is unchanged

### Requirement: Commands are discoverable and self-describing

The registry SHALL be enumerable at run time, listing each command's identifier, its translated
label, its parameters and its enablement state. The command line and the agent interface SHALL
expose this listing, so a client can discover what VietCell can do without reading the source.

#### Scenario: Listing from the command line

- **WHEN** a user asks the command line to list commands
- **THEN** every registered command is listed with its identifier and parameters

#### Scenario: Listing is translated

- **WHEN** the listing is requested with the interface language set to Vietnamese
- **THEN** each label is Vietnamese while each identifier is unchanged

### Requirement: Results report warnings and unsupported outcomes

A command result SHALL distinguish success, success with warnings, partial completion, refusal
because the operation is unsupported, and failure. Partial or unsupported outcomes SHALL be
reported in the interface and in command-line and automation results alike, and SHALL NOT be
presented as success.

#### Scenario: Import loses data

- **WHEN** a command completes but could not preserve part of its input
- **THEN** the result is success with warnings, each warning naming what was affected, and the
  interface shows them

#### Scenario: Unsupported feature is requested

- **WHEN** a command is asked for behaviour VietCell does not implement yet
- **THEN** the result is a refusal saying so, identically through the interface, the command line
  and the agent interface

#### Scenario: Warnings are translated

- **WHEN** a warning is displayed with the interface language set to Vietnamese
- **THEN** the warning text is Vietnamese while any cell reference or identifier it quotes is
  unchanged

### Requirement: Commands declare undo and recording behaviour

Each command SHALL declare whether it changes the document and is therefore undoable, and
whether it is recordable into a script. A command whose purpose is to interrupt a running script
SHALL NOT be recordable, so replaying a recording cannot stop its own run.

#### Scenario: A document change is undoable

- **WHEN** a command declared undoable completes successfully
- **THEN** one undo step exists that returns the document to its prior state

#### Scenario: A view-only command adds no undo step

- **WHEN** a command that only changes what is displayed completes
- **THEN** no undo step is added

#### Scenario: Recording omits the interrupt command

- **WHEN** the user stops a running script while recording
- **THEN** the recording does not contain the stop command
