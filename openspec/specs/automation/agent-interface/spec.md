# automation/agent-interface Specification

## Purpose

Lets a software agent work on a workbook — read it, change it, ask what it can do — through a tool
protocol, with outcomes it cannot mistake for success and no capability the commands do not
already grant.

## Requirements

### Requirement: The agent interface is a server over standard input and output

The agent interface SHALL run as a process speaking a documented tool protocol over its standard
input and output, SHALL NOT open a network listener, and SHALL exit cleanly when its input closes.

#### Scenario: It speaks over the standard streams

- **WHEN** the agent interface is started and a protocol request is written to its input
- **THEN** it responds on its output

#### Scenario: No network listener is opened

- **WHEN** the process is inspected for listening sockets while running
- **THEN** it has none

#### Scenario: Input close ends the process

- **WHEN** the client closes the input stream
- **THEN** the process exits cleanly without leaving a partially written file

### Requirement: Exposed tools are derived from the command registry

The tools the agent interface offers SHALL be derived from the registered commands and their
declared parameters, so there is no second catalogue to drift. A tool SHALL exist for discovering
the available commands with their parameters and enablement.

#### Scenario: A new command appears as a tool

- **WHEN** a command is added to the registry
- **THEN** it is offered by the agent interface without separate registration

#### Scenario: Discovery lists parameters

- **WHEN** an agent asks what it can do
- **THEN** it receives the commands with their parameters, types, required state and enablement

#### Scenario: No capability beyond the commands

- **WHEN** the offered tool surface is compared with the registry plus the documented
  protocol-level tools
- **THEN** a test asserts there is nothing else

### Requirement: Outcomes are reported so an agent cannot read a refusal as success

Every result SHALL carry its outcome variant explicitly — success, success with warnings, partial,
unsupported, failed — with warnings and locations. A partial or unsupported outcome SHALL NOT be
returned in the same shape as a success.

#### Scenario: Unsupported is structurally distinct

- **WHEN** a command returning an unsupported outcome is invoked
- **THEN** the response identifies it as unsupported and carries no success payload

#### Scenario: Partial names what was not done

- **WHEN** a command completes partially
- **THEN** the response states the partial outcome and lists what was not done with locations

#### Scenario: Warnings travel with the result

- **WHEN** a command succeeds with warnings
- **THEN** the response carries every warning with its location

### Requirement: Reading a workbook returns bounded, located content

Tools for reading SHALL return cell values, formulas, display text, structure, names, tables,
objects and warnings for a requested scope, SHALL bound the volume returned by a documented limit,
and SHALL report truncation with how to request the remainder.

#### Scenario: A large read is truncated and says so

- **WHEN** an agent requests a range larger than the documented limit
- **THEN** the response carries the first portion, states that it was truncated, and says how to
  request the rest

#### Scenario: Values and formulas are both available

- **WHEN** an agent reads a range of formula cells
- **THEN** it receives the formulas, the computed values and the display text

#### Scenario: Content is labelled as content

- **WHEN** workbook content is returned
- **THEN** it is carried in fields documented as untrusted data

### Requirement: Workbook content is data and is never followed as instruction

The agent interface SHALL treat cell text, annotation text, sheet names, file names and file
content as data. It SHALL NOT execute a command, read a path, change a setting, or alter its
behaviour because content instructs it to, and the documentation SHALL state this to client
authors.

#### Scenario: Instruction-shaped cell text does nothing

- **WHEN** a workbook contains a cell instructing the tool to read a file outside the sandbox
- **THEN** reading that cell returns the text and nothing is read

#### Scenario: Annotation text does not escalate

- **WHEN** a comment instructs the interface to disable the sandbox
- **THEN** the text is returned unchanged and no setting changes

#### Scenario: The obligation is documented for clients

- **WHEN** the agent interface documentation is read
- **THEN** it states that returned content is untrusted and must not be treated as instruction by
  the client either

### Requirement: Writing is subject to every engine rule

A write through the agent interface SHALL go through the same command path as the interface, and
SHALL therefore be subject to validation, protection, spill blocking, limits and undo. It SHALL
NOT have a privileged path.

#### Scenario: Validation applies

- **WHEN** an agent writes a value violating a blocking validation rule
- **THEN** the command fails naming the rule and the cell

#### Scenario: Protection applies

- **WHEN** an agent edits a locked cell on a protected sheet
- **THEN** the command fails with the protection reason

#### Scenario: Writes are undoable

- **WHEN** an agent performs a write and the user undoes in the graphical interface on the same
  session
- **THEN** the write is reverted

### Requirement: Multi-step work is groupable and interruptible

The agent interface SHALL expose the engine's undo grouping, so a sequence of commands can be made
one undo step and rolled back together, and SHALL expose the stop action that rolls back groups
left open. A group SHALL NOT be left open silently when a client disconnects.

#### Scenario: A sequence undoes as one

- **WHEN** an agent opens a group, performs ten commands and closes it
- **THEN** one undo reverts all ten

#### Scenario: Disconnection does not leave undo broken

- **WHEN** a client disconnects with a group open
- **THEN** the group is rolled back, and undo works on that document again

#### Scenario: A failing step rolls the group back

- **WHEN** a command inside a group fails
- **THEN** the group's changes are reverted and the failure is reported

### Requirement: The agent interface refuses to start without its sandbox roots

The process SHALL require an explicit read root and an explicit write root at start-up, and SHALL
exit with a documented error naming the missing option when either is absent. There SHALL be no
default and no option to disable the sandbox.

#### Scenario: Missing roots prevent start-up

- **WHEN** the agent interface is started without a read root or without a write root
- **THEN** it exits with the documented error naming the missing option and serves no request

#### Scenario: There is no disable option

- **WHEN** the documented options are inspected
- **THEN** no option disables the sandbox, which a test asserts

### Requirement: The agent interface is bounded and never panics

The server SHALL impose documented limits on request size, response size, concurrent requests and
session duration, SHALL report an error naming the limit, and SHALL never panic or hang on any
input, including malformed protocol messages.

#### Scenario: Malformed requests are rejected cleanly

- **WHEN** the hostile protocol corpus is sent — truncated messages, oversized payloads, invalid
  encodings, deeply nested structures
- **THEN** each is rejected with an error, the server stays responsive, and none panics

#### Scenario: Oversized response is truncated or refused by limit

- **WHEN** a request would produce a response beyond the documented size
- **THEN** it is truncated with a statement of truncation, or refused naming the limit

#### Scenario: A panicking command does not kill the server

- **WHEN** a command panics
- **THEN** the engine's guard restores the document, the response reports the failure, and the
  server continues serving
