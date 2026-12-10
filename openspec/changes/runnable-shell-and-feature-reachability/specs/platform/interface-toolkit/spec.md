# Spec Delta

## Purpose

States what the interface toolkit must deliver and what it may not reach, so the interface can be
built and verified without the toolkit becoming load-bearing anywhere below the interface layer,
and so the text a Vietnamese user reads renders completely rather than nearly.

## ADDED Requirements

### Requirement: The interface toolkit is declared once, pinned, and confined

The workspace SHALL declare the interface toolkit and its companion crates in one place, with
each version pinned rather than floating. Those crates SHALL be reachable only from the
interface layer and above; no crate below it may reach them, directly or transitively. A
contributor SHALL be able to read the declared layer graph and see which crates are permitted a
toolkit dependency without reading any manifest.

#### Scenario: A lower layer reaching the toolkit fails the build

- **WHEN** a crate below the interface layer gains a dependency on the toolkit, directly or
  through another crate
- **THEN** the layer check fails and reports the dependency path from that crate to the toolkit
  crate

#### Scenario: One declaration, one version

- **WHEN** two crates in the workspace use the toolkit
- **THEN** both resolve the same version from the single declaration, and a test reports one
  version of that crate in the resolved graph

#### Scenario: Replacing the toolkit does not reach the engine

- **WHEN** the interface crate is removed from the workspace and the engine and everything below
  it are built alone
- **THEN** the build succeeds and the resolved graph contains no toolkit, windowing or
  graphics-surface crate

### Requirement: Interface behaviour is verifiable without a display

Every interface behaviour VietCell specifies SHALL be verifiable by an automated test that runs
with no display, no window manager and no human present, so interface claims are checked in
continuous integration rather than demonstrated by hand. A test SHALL be able to drive the
interface with keyboard and pointer input, read what was drawn, and compare it against a recorded
expectation.

#### Scenario: An interface test runs with no display available

- **WHEN** the interface test suite runs in an environment with no display
- **THEN** the tests run and report pass or fail, rather than being skipped

#### Scenario: A drawn change is caught by comparison

- **WHEN** a change alters what the interface draws for a recorded case
- **THEN** the comparison fails, names the case, and makes both the recorded and the produced
  result available for inspection

#### Scenario: An interface behaviour with no automated test is reported

- **WHEN** an interface behaviour can be verified only by a person operating the application
- **THEN** that is recorded as such rather than counted as verified, and the record names what a
  person must check

### Requirement: The interface exposes its accessibility tree to automated checks

The interface SHALL expose, through a programmatic interface a test can read, each control's
role, its name, its state and whether it is editable. A test SHALL be able to assert those
without a screen reader attached. Names exposed to assistive technology SHALL come from the
translation system, so a Vietnamese user's screen reader announces Vietnamese.

#### Scenario: A control's role and name are readable by a test

- **WHEN** a test reads the accessibility tree for a control
- **THEN** it finds that control's role, its name and its state

#### Scenario: Announced names are translated

- **WHEN** the interface language is Vietnamese and the accessibility tree is read
- **THEN** each control's announced name is the Vietnamese translation, while its role and state
  are reported in the interface's own stable terms

#### Scenario: A control with no accessible name fails the check

- **WHEN** a control is added with no name exposed to assistive technology
- **THEN** the accessibility check fails and names the control

### Requirement: Shipped fonts render Vietnamese completely

VietCell SHALL ship or require fonts that cover Vietnamese text, including vowels carrying both a
diacritic and a tone mark. No character of Vietnamese SHALL render as a missing-glyph box in the
interface or in any output VietCell produces. Each font VietCell ships SHALL have its licence on
the project's permitted list and its provenance recorded, and where a font licence imposes
conditions on naming or redistribution, VietCell SHALL meet them.

#### Scenario: Stacked diacritics and tone marks render

- **WHEN** text containing vowels that carry both a diacritic and a tone mark is drawn in the
  interface
- **THEN** every character renders as its glyph, and an automated check reports no missing-glyph
  box

#### Scenario: A font whose licence is not permitted is refused

- **WHEN** a font arrives in the dependency graph under a licence absent from the permitted list
- **THEN** the provenance check fails, names the font and its licence, and the build does not
  proceed

#### Scenario: A font's conditions are recorded with it

- **WHEN** a shipped font's licence requires attribution or restricts the names a derivative may
  use
- **THEN** the attribution file records the font, its licence and those conditions

### Requirement: A development build of the interface is usable

A build made for development SHALL run the interface fast enough to operate: scrolling, typing
and selecting respond without a wait a person would notice. Compilation settings needed to
achieve that SHALL be recorded in the workspace rather than left to each contributor to
discover.

#### Scenario: The development build responds to input

- **WHEN** the application is built for development and a person scrolls the grid
- **THEN** the interface keeps up with the input rather than falling behind it

#### Scenario: The settings are in the repository

- **WHEN** a contributor clones the repository and builds for development
- **THEN** the settings that make the interface usable are already in effect, with a comment
  saying why

### Requirement: Another organisation's internal libraries are not reused

VietCell SHALL depend only on published crates. Shared internal libraries belonging to another
organisation SHALL NOT be used, whether or not their licence would permit it, because they carry
that organisation's conventions and release cadence rather than VietCell's. Where a reference
project was read to learn which published crates solve a problem, the change that adds them
SHALL record that it was read and what was taken.

#### Scenario: An internal shared library is refused

- **WHEN** a dependency on another organisation's internal shared library is proposed
- **THEN** it is refused, and the published crate that serves the same purpose is used instead

#### Scenario: Learning from a reference project is recorded

- **WHEN** a dependency choice was informed by reading a permitted reference project
- **THEN** the change records which project was read, that only its dependency choices were
  taken, and that no code, asset or interface wording was copied
