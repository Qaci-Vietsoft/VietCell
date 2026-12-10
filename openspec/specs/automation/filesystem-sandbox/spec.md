# automation/filesystem-sandbox Specification

## Purpose

Confines what an automated caller can read and write to directories the person starting it named
explicitly, so a workbook or an agent cannot reach the rest of the machine.

## Requirements

### Requirement: Read and write roots are explicit, mandatory and separate

The sandbox SHALL be configured by one or more read roots and one or more write roots, supplied
explicitly at start-up. Read access SHALL be confined to the read roots and write access to the
write roots, and the two sets SHALL be independent so read-only operation is expressible.

#### Scenario: Read-only configuration cannot write

- **WHEN** only read roots are configured for an interface that permits it, and a write is
  attempted
- **THEN** the write is refused naming the missing write root

#### Scenario: Writing outside the write roots is refused

- **WHEN** a save targets a path inside a read root but outside every write root
- **THEN** it is refused, and the refusal names the attempted path and the configured roots

#### Scenario: Roots are reported

- **WHEN** a caller asks for the active configuration
- **THEN** the configured read and write roots are reported

### Requirement: Path resolution cannot escape a root

Every path SHALL be resolved — including relative segments, symbolic links, platform path
aliases, and case differences on case-insensitive filesystems — and checked for containment within
a configured root *after* resolution. A path resolving outside SHALL be refused.

#### Scenario: Relative traversal is refused

- **WHEN** a path containing parent-directory segments resolves outside a root
- **THEN** it is refused naming the resolved path

#### Scenario: A symbolic link out of the root is refused

- **WHEN** a path inside a root is a symbolic link whose target lies outside every root
- **THEN** access is refused naming the resolved target

#### Scenario: Case-insensitive bypass is refused

- **WHEN** a path differing from a root only in letter case is used on a case-insensitive
  filesystem in an attempt to evade containment
- **THEN** containment is evaluated on the resolved path and the attempt is refused

#### Scenario: A link created during the operation is still caught

- **WHEN** a path is validated and then replaced by a link pointing outside before it is used
- **THEN** the operation fails rather than following the link, because containment is enforced at
  use rather than only at validation

### Requirement: Refusals are explicit, located and reported identically everywhere

A refused path SHALL produce an error naming the attempted path, the resolved path and the
configured roots, in the interface language for human output and in the documented structured form
for machine output. It SHALL NOT be reported as a missing file.

#### Scenario: Refusal is not confused with absence

- **WHEN** an out-of-root path is requested
- **THEN** the error says access is outside the configured roots, distinct from a not-found error

#### Scenario: Both interfaces report it the same way

- **WHEN** the same out-of-root path is requested through the command line and the agent interface
- **THEN** both report a containment refusal with the same identifying information

### Requirement: No operation can widen the sandbox at run time

There SHALL be no command, parameter, protocol message, environment variable read at run time, or
workbook content that adds a root, removes a root or disables containment. Changing the roots
SHALL require restarting the process.

#### Scenario: No widening command exists

- **WHEN** the command registry and the protocol surface are searched for an operation that
  changes the roots
- **THEN** none exists, which a test asserts

#### Scenario: Content cannot widen it

- **WHEN** a workbook's cells or comments instruct the interface to add a root
- **THEN** nothing changes and the text is returned as data

#### Scenario: Restart is the only way

- **WHEN** a different root set is needed
- **THEN** the process must be restarted with new options, as the documentation states

### Requirement: Temporary and recovery files stay inside the write roots

Any temporary file, atomic-save intermediate, recovery record or exported artefact an automated
interface creates SHALL be placed inside a configured write root, never in a system temporary
directory or beside a file outside the roots.

#### Scenario: Atomic save uses the write root

- **WHEN** a save is performed through an automated interface
- **THEN** its temporary intermediate is created inside the write root containing the target

#### Scenario: No system temporary directory is used

- **WHEN** the process's file creations are observed during a full save and export
- **THEN** none is outside the configured write roots

#### Scenario: A write root that cannot hold a temporary file fails early

- **WHEN** the write root is not writable
- **THEN** the operation fails before any work, naming the root

### Requirement: Containment is verified by adversarial tests

The project SHALL maintain an adversarial test suite over path containment, covering traversal,
links, aliases, case differences, unusual encodings, very long paths and platform-specific path
forms, and that suite SHALL run on every change.

#### Scenario: The suite runs in continuous integration

- **WHEN** the repository check command runs
- **THEN** the containment suite runs and is reported as passed, failed or skipped

#### Scenario: Every case is refused or contained

- **WHEN** the suite executes
- **THEN** every adversarial path is either refused or resolved to a contained path, and none
  reaches outside a root

#### Scenario: Platform forms are covered

- **WHEN** the suite runs on each supported platform
- **THEN** it includes that platform's own path forms and aliases

### Requirement: A containment defect is handled as a vulnerability

A defect allowing access outside the configured roots SHALL be treated as a security
vulnerability: reported through the project's private channel, not in a public issue, and fixed
with a regression test added to the adversarial suite.

#### Scenario: The process is documented

- **WHEN** the security documentation is read
- **THEN** it names the private reporting channel and states that containment defects go through
  it

#### Scenario: A fix adds a regression case

- **WHEN** a containment defect is fixed
- **THEN** the adversarial suite gains a case that fails without the fix
