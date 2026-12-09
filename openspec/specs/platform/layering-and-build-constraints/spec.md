# platform/layering-and-build-constraints Specification

## Purpose

Keeps VietCell's engine independent of any GUI toolkit and its sources free of unvetted code,
so the user interface stays replaceable, the engine stays usable headless, and every asset and
dependency in the product has recorded, permitted provenance.

## Requirements

### Requirement: Declared layer graph

The workspace SHALL assign every crate exactly one layer, and a crate SHALL depend only on
crates in strictly lower layers. The layer assignment SHALL be declared in a file in the
repository rather than inferred, so a reviewer can read the intended architecture without
reading every manifest.

#### Scenario: Same-layer dependency is rejected

- **WHEN** a crate declares a dependency on another crate assigned the same layer
- **THEN** the layer check fails and names both crates and their shared layer

#### Scenario: Upward dependency is rejected

- **WHEN** a crate declares a dependency on a crate in a higher layer
- **THEN** the layer check fails and names the offending edge

#### Scenario: Undeclared crate is rejected

- **WHEN** a crate exists in the workspace with no layer assignment
- **THEN** the layer check fails and names the crate

### Requirement: Engine is free of user-interface dependencies

No crate below the user-interface layer SHALL depend, directly or transitively, on a GUI
toolkit, windowing, graphics-surface, or native file-dialog crate. This keeps the engine usable
from the CLI and the agent interface and lets the interface be replaced without touching it.

#### Scenario: Forbidden dependency reaches a lower layer

- **WHEN** a crate below the user-interface layer gains a dependency on a crate on the
  forbidden list, directly or through another crate
- **THEN** the layer check fails and reports the dependency path from the crate to the
  forbidden crate

#### Scenario: Engine builds without the interface crates

- **WHEN** the engine crate and every crate below it are built as the only workspace members
- **THEN** the build succeeds with no GUI, windowing or dialog crate in the resolved graph

### Requirement: Unsafe code is forbidden

The workspace SHALL forbid `unsafe` code in every crate, enforced at compile time rather than
by review. VietCell declares no module exempt from this rule.

#### Scenario: Unsafe block fails the build

- **WHEN** any crate in the workspace contains an `unsafe` block or an `unsafe` function body
- **THEN** compilation fails

#### Scenario: Exemption attribute fails the build

- **WHEN** a crate adds an attribute that would permit `unsafe` code locally
- **THEN** compilation fails rather than silently allowing the block

### Requirement: Non-test code does not panic

Non-test code SHALL NOT panic on any input, including malformed files, hostile formulas and
values at the grid bounds. Fallible operations SHALL return an error that the caller can report
instead of aborting. Lints that detect panicking constructs SHALL be denied rather than
suppressed.

#### Scenario: Lint is silenced instead of fixed

- **WHEN** a change adds an attribute or lint-configuration edit that silences a panic-related
  lint rather than changing the code it reports
- **THEN** the repository check fails and names the suppression

#### Scenario: Hostile input reaches a parser

- **WHEN** a parser or importer is given truncated, deeply nested or otherwise malformed input
- **THEN** it returns an error describing what it rejected, and does not panic

### Requirement: Recorded provenance for assets and dependencies

Every asset, fixture, font and third-party dependency in the repository SHALL have its origin
and licence recorded in an attribution file in the same change that introduces it. A dependency
whose licence is not on the project's permitted list SHALL NOT be added.

#### Scenario: Asset added without attribution

- **WHEN** a change adds an asset or fixture file and does not record its provenance in the
  attribution file
- **THEN** the provenance check fails and names the unrecorded file

#### Scenario: Dependency carries a licence that is not permitted

- **WHEN** a change adds a dependency whose licence is absent from the permitted list
- **THEN** the provenance check fails and names the dependency and its licence

### Requirement: Clean-room boundary for behavioural targets

Requirements describing the behaviour of another product SHALL be derived only from that
product's public documentation, published interchange specifications, and observation of the
product as a user. VietCell SHALL NOT contain code, assets or interface wording copied from
another product, and SHALL NOT name its own features with another company's trademarked
product or feature names.

#### Scenario: Specification cites a permitted source

- **WHEN** a requirement states behaviour matching another product
- **THEN** the change records which public document or observation it came from

#### Scenario: Feature is named after another company's product

- **WHEN** a user-visible feature name reuses another company's trademarked product or feature
  name
- **THEN** the change is rejected and the feature is renamed in VietCell's own words

### Requirement: Checks run on every change

The repository SHALL expose one command that runs the layering, provenance, lint and test
checks, and that command SHALL run in continuous integration for every change. A check that did
not run SHALL NOT be reported as passing.

#### Scenario: Developer runs the full check locally

- **WHEN** a contributor runs the single repository check command
- **THEN** the layering, provenance, lint and test checks all run and the command fails if any
  of them fails

#### Scenario: Check is skipped in a run

- **WHEN** a check is skipped because its inputs are unavailable
- **THEN** the run reports that check as skipped, distinctly from passed
