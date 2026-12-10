# ui/browser-build Specification

## Purpose

Runs the same VietCell in a browser through WebAssembly, so a user can open a workbook without
installing anything — and says plainly which few things the browser cannot do.

## Requirements

### Requirement: The browser build runs the same engine and interface code

The browser build SHALL be compiled from the same engine, model, calculation and interface crates
as the desktop build, with no behavioural fork. A difference in behaviour SHALL exist only where
this specification states one.

#### Scenario: One codebase, two targets

- **WHEN** the browser and desktop builds are compared
- **THEN** they share the engine, model, calculation and interface crates, with platform
  differences confined to the application crates

#### Scenario: A result computed in both agrees

- **WHEN** the same workbook is opened and recalculated in both builds
- **THEN** every value is identical

#### Scenario: A behavioural fork fails a check

- **WHEN** a conditional compilation branch changes engine behaviour by target
- **THEN** a check fails naming it, since platform differences belong in the application crates

### Requirement: Files are opened and saved through the browser's own mechanisms

The browser build SHALL open a workbook from bytes the user provides by choosing a file or
dropping one, and SHALL save by handing bytes back for download or writing through a
browser-provided file handle where available. No filesystem path SHALL be assumed.

#### Scenario: Opening a dropped file

- **WHEN** a user drops a workbook onto the page
- **THEN** it opens with the same warnings the desktop build would report

#### Scenario: Saving hands back bytes

- **WHEN** a user saves in the browser build
- **THEN** the bytes are produced by the same writer and delivered through the browser

#### Scenario: Vietnamese filenames are handled

- **WHEN** a file whose name contains Vietnamese diacritics is opened and saved
- **THEN** the name round-trips correctly through the browser mechanism

### Requirement: Fonts needed for Vietnamese text are available in the browser

The browser build SHALL ensure the fonts required to render Vietnamese text with its diacritics
are available, loading them as part of the application rather than relying on the user's system,
and SHALL report a font that fails to load.

#### Scenario: Vietnamese renders on a bare browser

- **WHEN** the browser build is opened on a system with no Vietnamese-capable font installed
- **THEN** Vietnamese text renders correctly with every mark in place

#### Scenario: Font load failure is reported

- **WHEN** a required font fails to load
- **THEN** the application reports it rather than rendering missing-glyph boxes silently

### Requirement: Unsupported platform capabilities are reported, not hidden

Where the browser cannot provide a capability the desktop build has — printing to a specific
printer, a native menu bar, opening a file by path, or a platform integration — the affected
commands SHALL report an unsupported outcome naming the limitation, and SHALL NOT be presented as
though they will work.

#### Scenario: An unavailable command says why

- **WHEN** a command depending on an unavailable platform capability is invoked in the browser
  build
- **THEN** it returns an unsupported outcome naming the limitation, in the interface language

#### Scenario: Controls reflect availability

- **WHEN** the ribbon is shown in the browser build
- **THEN** controls for unavailable commands are disabled with the reason exposed, rather than
  failing on activation

#### Scenario: The limitations are documented

- **WHEN** the browser-build documentation is compared against the commands reporting
  unsupported outcomes there
- **THEN** a test asserts the lists match

### Requirement: Printing and PDF export work through the browser

The browser build SHALL produce PDF output with the same writer and the same pagination as the
desktop build, and SHALL offer the browser's own printing path for printing, stating that page
setup is VietCell's while the printer choice is the browser's.

#### Scenario: PDF export matches the desktop

- **WHEN** the same workbook is exported to PDF in both builds with the same settings
- **THEN** the outputs are byte-identical

#### Scenario: Printing path is explained

- **WHEN** the user prints from the browser build
- **THEN** the interface states that VietCell's page setup is applied and the printer is chosen by
  the browser

### Requirement: Work in progress is not lost to a closed tab without warning

The browser build SHALL warn before the page is unloaded with unsaved changes, and SHALL record
unsaved work in browser-local storage at the documented interval so it can be offered on return,
with the storage's limits documented.

#### Scenario: Closing with unsaved changes warns

- **WHEN** the user attempts to close or reload the page with unsaved changes
- **THEN** the browser's confirmation is triggered

#### Scenario: Recovery is offered on return

- **WHEN** the page is reopened after an unexpected close
- **THEN** recoverable work is listed with its last-record time and offered for restoration

#### Scenario: Storage limits are stated

- **WHEN** a workbook is too large for browser-local recovery storage
- **THEN** the user is told recovery is unavailable for it rather than silently not being recorded

### Requirement: The browser build's performance expectations are measured and stated

The project SHALL measure and document the browser build's performance for a documented workbook
— load time, recalculation and frame time — and SHALL state where it differs from the desktop
build, rather than implying parity.

#### Scenario: Benchmarks cover both builds

- **WHEN** the performance benchmarks run
- **THEN** figures are recorded for the browser and the desktop builds on the documented workbook

#### Scenario: Differences are documented

- **WHEN** the documentation is read
- **THEN** it states the measured differences rather than claiming identical performance

#### Scenario: A regression is visible

- **WHEN** a change makes the browser build exceed its documented budget
- **THEN** the benchmark fails naming the figure

### Requirement: Accessibility obligations apply equally in the browser build

Every keyboard, role, name, state, announcement and contrast requirement SHALL hold in the
browser build, and the accessibility checks SHALL run against it. Any gap caused by the platform
SHALL be documented and reported as a limitation.

#### Scenario: Checks run against the browser build

- **WHEN** the accessibility checks run
- **THEN** they are executed against the browser build as well, and reported as passed, failed or
  skipped

#### Scenario: A platform gap is documented

- **WHEN** the browser prevents exposing something the desktop build exposes
- **THEN** the gap is listed in the accessibility documentation with the platform it affects
