# automation/control-channel Specification

## Purpose

Lets a developer or a test drive an already-running VietCell window — run a command, read state,
take a screenshot — without replacing the application with a headless one.

## Requirements

### Requirement: The control channel is off by default and enabled per run

The control channel SHALL NOT be active unless the application is started with an explicit option
enabling it. There SHALL be no setting that enables it persistently, and the running application
SHALL indicate when it is active.

#### Scenario: Default start has no channel

- **WHEN** the application is started normally
- **THEN** no control channel is listening, which an inspection of the process confirms

#### Scenario: Enabling is explicit per run

- **WHEN** the application is started with the enabling option
- **THEN** the channel is active for that run only

#### Scenario: Activity is visible to the user

- **WHEN** the channel is active
- **THEN** the application indicates it, so a user cannot be driven without knowing

### Requirement: The channel binds to the local machine only

The channel SHALL accept connections only from the local machine, SHALL NOT bind to a
network-reachable address, and SHALL refuse a non-local connection attempt with a reported
refusal.

#### Scenario: Binding is local

- **WHEN** the channel is active and the process's bindings are inspected
- **THEN** it is bound only to a local address

#### Scenario: A remote attempt is refused and reported

- **WHEN** a connection is attempted from another machine
- **THEN** it is refused and the refusal is reported in the application's log

### Requirement: A connection is authorized before it can act

A client SHALL present a token issued by the starting process for that run before any method is
accepted. An unauthorized connection SHALL be refused without revealing whether a workbook is
open or what it contains.

#### Scenario: Unauthorized connection cannot act

- **WHEN** a client connects without the token and sends a method
- **THEN** it is refused and nothing about the session is disclosed

#### Scenario: The token is per run

- **WHEN** the application is restarted with the channel enabled
- **THEN** the previous run's token is not accepted

### Requirement: The channel drives commands, it does not add capability

Methods available over the channel SHALL be: executing a registered command with parameters,
reading session and document state, requesting a render or screenshot, and querying the
accessibility tree. The channel SHALL NOT offer behaviour the command registry does not already
provide.

#### Scenario: Any command is executable

- **WHEN** a client executes a registered command with parameters
- **THEN** it runs in the live application and its outcome is returned

#### Scenario: The surface is bounded by the registry

- **WHEN** the channel's method list is compared with the registry plus the documented state and
  capture methods
- **THEN** a test asserts there is nothing else

#### Scenario: Screenshots come with the accessibility tree

- **WHEN** a screenshot is requested
- **THEN** the accessibility tree for the same frame is available alongside it

### Requirement: The channel is subject to the sandbox when it performs file operations

A command driven over the channel that reads or writes a file SHALL be subject to the same
filesystem containment the automated interfaces use, configured for that run. A channel-driven
file operation SHALL NOT have wider access than the application's own.

#### Scenario: Out-of-root save is refused

- **WHEN** a channel client drives a save to a path outside the configured write roots
- **THEN** it is refused with the containment error

#### Scenario: Configuration is reportable

- **WHEN** a channel client asks for the active configuration
- **THEN** the configured roots are reported

### Requirement: Outcomes and warnings are returned faithfully

The channel SHALL return the outcome variant, the result data and every warning, exactly as the
command line and the agent interface do, so a test can assert on partial and unsupported outcomes.

#### Scenario: A partial outcome is visible to a test

- **WHEN** a channel-driven command completes partially
- **THEN** the response states the partial outcome and what was not done

#### Scenario: Unsupported is distinguishable

- **WHEN** an unsupported command is driven
- **THEN** the response identifies it as unsupported rather than as a failure or a success

### Requirement: The channel is bounded, never panics, and never blocks the interface

The channel SHALL impose documented limits on message size and concurrent connections, SHALL
process requests without blocking the application's frame loop beyond the documented budget, and
SHALL never panic or hang the application on any input.

#### Scenario: Hostile messages do not break the application

- **WHEN** the hostile channel corpus is sent — oversized messages, invalid encodings, truncated
  frames, rapid reconnection
- **THEN** each is rejected, the application stays interactive, and none panics

#### Scenario: The interface stays responsive

- **WHEN** a channel request is being processed
- **THEN** the application's frame time stays within the documented budget

#### Scenario: Limits are reported

- **WHEN** a message exceeds the documented size or the connection count is exceeded
- **THEN** the refusal names the limit

### Requirement: The protocol is documented and versioned

The channel's methods, their parameters and their responses SHALL be documented, and the protocol
SHALL carry a version a client can check. An incompatible client SHALL be refused with a message
naming both versions.

#### Scenario: Version mismatch is explained

- **WHEN** a client of an incompatible protocol version connects
- **THEN** it is refused with a message naming the client's and the application's versions

#### Scenario: Documentation matches the implementation

- **WHEN** the documented method list is compared with the implemented one
- **THEN** a test asserts they match
