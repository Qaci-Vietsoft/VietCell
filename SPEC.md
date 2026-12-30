# VietCell Specification

Every capability VietCell specifies, in one file: **52 capabilities, 409 requirements, 1145 scenarios** across 11 domains.

> **Generated file — do not edit.** Built from `openspec/specs/` by
> `python tools/build-spec-book.py`. Edit the capability spec at
> `openspec/specs/<capability>/spec.md`, or the delta under `openspec/changes/`,
> then regenerate. `ROADMAP.md` records the ten changes and their order.

Requirements use SHALL / MUST / SHOULD / MAY as in RFC 2119 and RFC 8174. Each
requirement states one behaviour; each scenario under it is a testable case with a
trigger and an outcome.

## Index

**`platform/`** — Build and workspace constraints, layering, provenance

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`platform/layering-and-build-constraints`](#platformlayering-and-build-constraints) | 7 | 15 | `foundation-core-and-command-model` |

**`core/`** — Addresses, values, errors, date serials

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`core/cell-addressing`](#corecell-addressing) | 7 | 17 | `foundation-core-and-command-model` |
| [`core/value-model`](#corevalue-model) | 11 | 27 | `foundation-core-and-command-model` |

**`localization/`** — Translation system, locale data, number formats, collation

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`localization/locale-data`](#localizationlocale-data) | 6 | 15 | `locale-and-number-formats` |
| [`localization/number-format-codes`](#localizationnumber-format-codes) | 11 | 29 | `fix-time-only-value-display` |
| [`localization/text-services`](#localizationtext-services) | 6 | 15 | `add-spelling-and-accessibility-checks` |
| [`localization/translation-system`](#localizationtranslation-system) | 7 | 16 | `foundation-core-and-command-model` |

**`engine/`** — Session, documents, command registry, history, clipboard

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`engine/command-registry`](#enginecommand-registry) | 8 | 18 | `foundation-core-and-command-model` |
| [`engine/editing-operations`](#engineediting-operations) | 10 | 30 | `add-go-to-special` |
| [`engine/session-and-history`](#enginesession-and-history) | 8 | 19 | `foundation-core-and-command-model` |

**`model/`** — Workbook, sheets, cell storage, styles, tables, visual-object data

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`model/annotations`](#modelannotations) | 6 | 15 | `add-threaded-comments-and-sheet-protection` |
| [`model/cell-storage`](#modelcell-storage) | 7 | 17 | `workbook-model-and-editing` |
| [`model/chart-definition`](#modelchart-definition) | 9 | 29 | `add-charts-and-sparklines` |
| [`model/conditional-formatting-and-validation`](#modelconditional-formatting-and-validation) | 8 | 21 | `add-checkbox-and-dropdown` |
| [`model/defined-names-and-tables`](#modeldefined-names-and-tables) | 7 | 19 | `add-grid-header-selection-shortcuts-and-filter-arrow` |
| [`model/styles-and-formatting`](#modelstyles-and-formatting) | 7 | 17 | `add-conditional-formatting-and-styles` |
| [`model/visual-objects`](#modelvisual-objects) | 9 | 25 | `add-pictures-shapes-and-textboxes` |
| [`model/workbook-structure`](#modelworkbook-structure) | 7 | 21 | `add-auto-filter-and-outline` |

**`calc/`** — Tokenizing, parsing, evaluation, dependency graph, the function library

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`calc/dependency-recalculation`](#calcdependency-recalculation) | 9 | 25 | `add-formula-auditing-tools` |
| [`calc/dynamic-arrays`](#calcdynamic-arrays) | 8 | 23 | `formula-engine` |
| [`calc/evaluation`](#calcevaluation) | 8 | 25 | `fix-local-time-now-today` |
| [`calc/formula-printing`](#calcformula-printing) | 6 | 14 | `fix-array-constant-display-separators` |
| [`calc/formula-syntax`](#calcformula-syntax) | 8 | 28 | `fix-array-constant-display-separators` |
| [`calc/function-coverage`](#calcfunction-coverage) | 8 | 19 | `function-library` |
| [`calc/function-help-and-discovery`](#calcfunction-help-and-discovery) | 6 | 15 | `function-library` |
| [`calc/function-registry`](#calcfunction-registry) | 9 | 29 | `fix-vietnamese-function-names` |
| [`calc/reference-adjustment`](#calcreference-adjustment) | 9 | 26 | `fix-defined-names-on-row-column-edit` |

**`render/`** — Toolkit-free drawing: chart layout, sparklines, rasterization

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`render/chart-layout`](#renderchart-layout) | 8 | 21 | `charts-and-visual-objects` |
| [`render/drawing-primitives`](#renderdrawing-primitives) | 7 | 18 | `charts-and-visual-objects` |
| [`render/sparklines`](#rendersparklines) | 8 | 22 | `add-charts-and-sparklines` |

**`io/`** — File formats, import and export, print layout, PDF

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`io/delimited-text`](#iodelimited-text) | 7 | 23 | `file-formats-print-and-export` |
| [`io/file-detection-and-recovery`](#iofile-detection-and-recovery) | 7 | 21 | `file-formats-print-and-export` |
| [`io/foreign-format-import`](#ioforeign-format-import) | 7 | 16 | `file-formats-print-and-export` |
| [`io/pdf-export`](#iopdf-export) | 6 | 17 | `file-formats-print-and-export` |
| [`io/print-layout`](#ioprint-layout) | 8 | 24 | `close-feature-matrix-quick-wins-2` |
| [`io/spreadsheet-package`](#iospreadsheet-package) | 8 | 24 | `close-feature-matrix-quick-wins` |

**`analysis/`** — PivotTables, what-if, solver, data tools

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`analysis/data-tools`](#analysisdata-tools) | 7 | 26 | `add-auto-filter-and-outline` |
| [`analysis/pivot-filter-surfaces`](#analysispivot-filter-surfaces) | 7 | 22 | `pivot-tables-and-analysis` |
| [`analysis/pivot-tables`](#analysispivot-tables) | 12 | 40 | `add-pivot-tables` |
| [`analysis/what-if`](#analysiswhat-if) | 8 | 27 | `add-forecast-seasonality` |

**`ui/`** — Application shell, ribbon, grid, dialogs, accessibility

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`ui/accessibility`](#uiaccessibility) | 9 | 27 | `add-spelling-and-accessibility-checks` |
| [`ui/application-shell`](#uiapplication-shell) | 9 | 27 | `add-grid-header-selection-shortcuts-and-filter-arrow` |
| [`ui/browser-build`](#uibrowser-build) | 8 | 21 | `ui-shell-and-accessibility` |
| [`ui/dialogs-and-panes`](#uidialogs-and-panes) | 7 | 22 | `add-flash-fill-and-text-to-columns` |
| [`ui/formula-entry`](#uiformula-entry) | 8 | 25 | `ui-shell-and-accessibility` |
| [`ui/grid-view`](#uigrid-view) | 9 | 25 | `add-auto-filter-and-outline` |
| [`ui/theming`](#uitheming) | 7 | 19 | `ui-shell-and-accessibility` |

**`automation/`** — CLI, the agent interface, control channel, filesystem sandbox

| Capability | Req | Scen | Introduced by |
|---|---|---|---|
| [`automation/agent-interface`](#automationagent-interface) | 9 | 26 | `automation-cli-mcp-and-sandbox` |
| [`automation/command-line`](#automationcommand-line) | 8 | 22 | `automation-cli-mcp-and-sandbox` |
| [`automation/control-channel`](#automationcontrol-channel) | 8 | 19 | `automation-cli-mcp-and-sandbox` |
| [`automation/filesystem-sandbox`](#automationfilesystem-sandbox) | 7 | 20 | `automation-cli-mcp-and-sandbox` |
| [`automation/scripts-and-recording`](#automationscripts-and-recording) | 8 | 22 | `automation-cli-mcp-and-sandbox` |

---

# Domain: `platform/`

Build and workspace constraints, layering, provenance. 1 capabilities, 7 requirements.

## `platform/layering-and-build-constraints`

*7 requirements · 15 scenarios · introduced by `foundation-core-and-command-model`*

> Keeps VietCell's engine independent of any GUI toolkit and its sources free of unvetted code,
> so the user interface stays replaceable, the engine stays usable headless, and every asset and
> dependency in the product has recorded, permitted provenance.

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

---

# Domain: `core/`

Addresses, values, errors, date serials. 2 capabilities, 18 requirements.

## `core/cell-addressing`

*7 requirements · 17 scenarios · introduced by `foundation-core-and-command-model`*

> Defines how VietCell names a cell, a range and a sheet in text, so formulas, saved files, the
> command interface and the agent interface all agree on what `B7`, `$A$1:$C$9` and
> `'Báo cáo'!A1` refer to.

### Requirement: Grid bounds

A worksheet SHALL have 1,048,576 rows and 16,384 columns, numbered from 1 and lettered from `A`
to `XFD`. These bounds are an interchange contract with the file formats VietCell reads and
writes, so they SHALL NOT differ between the desktop, web and headless builds.

#### Scenario: Address at the last cell is accepted

- **WHEN** the address `XFD1048576` is parsed
- **THEN** it resolves to row 1,048,576 and column 16,384

#### Scenario: Address past the last column is rejected

- **WHEN** the address `XFE1` is parsed
- **THEN** parsing fails with an out-of-bounds error naming the column

#### Scenario: Row zero is rejected

- **WHEN** the address `A0` is parsed
- **THEN** parsing fails with an out-of-bounds error naming the row

### Requirement: A1 notation round-trips

A cell address SHALL parse from A1 notation and format back to the identical text, with column
letters uppercase. Lowercase column letters SHALL be accepted on input and normalized to
uppercase on output.

#### Scenario: Lowercase input is normalized

- **WHEN** the text `bc12` is parsed and formatted again
- **THEN** the result is `BC12`

#### Scenario: Multi-letter columns round-trip

- **WHEN** each of `A1`, `Z1`, `AA1`, `AZ1`, `BA1` and `XFD1` is parsed and formatted again
- **THEN** each result equals its input

### Requirement: Absolute and relative components

Each of a cell address's row and column SHALL independently carry an absolute or relative
marker, written as a `$` before the absolute component. All four combinations SHALL parse,
format and compare as distinct addresses pointing at the same cell.

#### Scenario: Mixed anchoring round-trips

- **WHEN** each of `A1`, `$A1`, `A$1` and `$A$1` is parsed and formatted again
- **THEN** each result equals its input and all four resolve to row 1, column 1

#### Scenario: Anchoring is part of identity

- **WHEN** `A1` and `$A$1` are compared as addresses
- **THEN** they are not equal, although they designate the same cell

### Requirement: R1C1 notation

A cell address SHALL also parse from and format to R1C1 notation, where absolute components are
written as numbers and relative components as offsets in brackets relative to a stated base
cell. Converting an address between A1 and R1C1 SHALL preserve which components are absolute.

#### Scenario: Relative R1C1 resolves against a base

- **WHEN** `R[-1]C[2]` is resolved with base cell `C3`
- **THEN** it refers to the cell at row 2, column 5, with both components relative

#### Scenario: Absolute R1C1 ignores the base

- **WHEN** `R2C5` is resolved with base cell `C3`
- **THEN** it refers to row 2, column 5, with both components absolute

#### Scenario: Relative offset leaving the grid is rejected

- **WHEN** `R[-5]C1` is resolved with base cell `A2`
- **THEN** resolution fails with an out-of-bounds error

### Requirement: Range addresses normalize their corners

A range address SHALL be written as two cell addresses separated by `:` and SHALL normalize so
its first corner is the top-left and its second the bottom-right, while keeping each corner's
absolute and relative markers. A single cell SHALL be a valid range of one cell.

#### Scenario: Reversed corners normalize

- **WHEN** the range `C9:A1` is parsed
- **THEN** it is equal to the range `A1:C9`

#### Scenario: Whole columns and whole rows are ranges

- **WHEN** `B:D` and `3:7` are parsed
- **THEN** `B:D` covers columns 2 to 4 over every row, and `3:7` covers rows 3 to 7 over every
  column

### Requirement: Sheet-qualified references

A reference MAY name the sheet it belongs to, separated from the address by `!`. A sheet name
that contains a space, an apostrophe or a character that would be ambiguous SHALL be quoted with
apostrophes on output, and an embedded apostrophe SHALL be doubled. A reference MAY span a range
of sheets written as two sheet names separated by `:`.

#### Scenario: Vietnamese sheet name round-trips

- **WHEN** the reference `'Báo cáo tháng 1'!A1` is parsed and formatted again
- **THEN** the result equals the input, with the diacritics unchanged

#### Scenario: Embedded apostrophe is doubled

- **WHEN** a sheet named `Q1'24` is formatted in a reference
- **THEN** the output is `'Q1''24'!A1` for cell `A1`

#### Scenario: Unqualified reference belongs to the active sheet

- **WHEN** the reference `A1` is resolved with no sheet named
- **THEN** it resolves on the sheet the resolution context names as active

### Requirement: Address notation is locale-independent

Address and reference notation SHALL be identical in every locale, including vi-VN: column
letters, `$`, `!`, `:` and the R1C1 letters SHALL NOT be translated. Only text VietCell presents
around an address, such as a dialog label or an error message, is translated.

#### Scenario: Vietnamese interface keeps A1 notation

- **WHEN** the interface language is Vietnamese and a reference is displayed
- **THEN** the reference reads `A1`, not a translated form, so the same text is valid in a file
  opened in any locale

#### Scenario: Out-of-bounds message is translated

- **WHEN** an address fails to parse because it is out of bounds and the interface language is
  Vietnamese
- **THEN** the message shown to the user is in Vietnamese while the address it quotes is
  unchanged

## `core/value-model`

*11 requirements · 27 scenarios · introduced by `foundation-core-and-command-model`*

> Defines what a cell can hold, how the kinds convert into one another, how errors travel through
> a calculation, and how dates and times are stored as numbers, so every formula, file format and
> automation call agrees on the meaning of a value.

### Requirement: Cell value kinds

A cell value SHALL be exactly one of: blank, number, text, logical, or error. There SHALL be no
separate date kind: a date or time is a number carrying a date number format, so arithmetic on
dates needs no special case.

#### Scenario: Blank is distinct from empty text

- **WHEN** one cell is empty and another holds the empty string
- **THEN** the first is blank and the second is text, and a test for blankness distinguishes them

#### Scenario: A date is a number

- **WHEN** a cell holds a date
- **THEN** its value is a number and its displayed form comes from its number format

### Requirement: Numbers are IEEE-754 doubles with a stated precision limit

Numbers SHALL be stored as 64-bit binary floating point. VietCell SHALL document that this
limits significant decimal digits, and SHALL round displayed results rather than claim exact
decimal arithmetic.

#### Scenario: Precision beyond the limit is not invented

- **WHEN** a number with more significant decimal digits than a double can hold is entered
- **THEN** the stored value is the nearest representable double, and the user is not shown digits
  the stored value does not carry

#### Scenario: Division producing a non-terminating decimal

- **WHEN** the formula for one divided by three is evaluated
- **THEN** the result is the nearest double to one third and displays rounded to the cell format

### Requirement: Error value set

The error kind SHALL have exactly these members: division by zero, wrong value type, broken
reference, unknown name, invalid number, value not available, empty intersection, blocked
spill, uncomputable formula, and data still loading. Each SHALL have one stable textual form,
used identically in formulas, in files and in automation results.

#### Scenario: Error text round-trips

- **WHEN** an error value is written to a file and read back
- **THEN** it is the same error, identified by the same text

#### Scenario: Unknown error text is rejected on import

- **WHEN** a file declares a cell error whose text is not in the set
- **THEN** the import reports a warning naming the cell and stores the wrong-value-type error
  rather than inventing a new error kind

### Requirement: Error names are not translated

Error values SHALL display with their documented interchange text in every locale, including
vi-VN, because that text is part of the file and formula interchange contract. An explanation of
the error MAY be translated; the value text itself SHALL NOT be.

#### Scenario: Vietnamese interface shows the untranslated error

- **WHEN** the interface language is Vietnamese and a cell divides by zero
- **THEN** the cell displays the interchange text for division by zero, untranslated

#### Scenario: Explanation is translated

- **WHEN** the user asks why that cell shows an error and the interface language is Vietnamese
- **THEN** the explanation is in Vietnamese while the quoted error text is unchanged

### Requirement: Errors propagate through calculation

An error SHALL propagate through any operation that reads it, unless the operation is documented
to inspect errors. When several arguments are errors, the result SHALL be the error of the first
such argument in evaluation order, so results are deterministic.

#### Scenario: Arithmetic on an error yields that error

- **WHEN** a cell holding a broken-reference error is added to the number 1
- **THEN** the result is the broken-reference error

#### Scenario: First error wins

- **WHEN** an operation receives a wrong-value-type error in its first argument and a
  division-by-zero error in its second
- **THEN** the result is the wrong-value-type error

#### Scenario: An error-inspecting operation does not propagate

- **WHEN** an operation documented to test for errors receives an error argument
- **THEN** it returns its own result rather than propagating the error

### Requirement: Coercion to number

When an operation requires a number, a logical SHALL coerce with true as 1 and false as 0; text
that parses as a number in the active locale SHALL coerce to that number; blank SHALL coerce to
0; and text that does not parse SHALL yield the wrong-value-type error.

#### Scenario: Vietnamese decimal text coerces

- **WHEN** the active locale is vi-VN and text written with a dot thousands separator and a comma
  decimal separator is used where a number is required
- **THEN** it coerces to the number that Vietnamese convention writes that way

#### Scenario: Non-numeric text fails

- **WHEN** the Vietnamese text for a greeting is used where a number is required
- **THEN** the result is the wrong-value-type error

#### Scenario: Blank counts as zero in arithmetic

- **WHEN** a blank cell is added to the number 5
- **THEN** the result is 5

### Requirement: Coercion to text

When an operation requires text, a number SHALL coerce using its general numeric form rather
than its displayed number format, a logical SHALL coerce to its interchange literal, and blank
SHALL coerce to the empty string. The logical literals SHALL NOT be translated when used as
text, so a formula result does not change meaning with the interface language.

#### Scenario: Number coerces without its cell format

- **WHEN** a cell displaying an amount under a Vietnamese currency format is joined to text
- **THEN** the joined text contains the number general form, without the currency symbol or
  grouping the cell displays

#### Scenario: Logical coerces to an untranslated literal

- **WHEN** a logical true is used where text is required and the interface language is Vietnamese
- **THEN** the text is the untranslated interchange literal for true

### Requirement: Comparison and ordering across kinds

Comparing values of different kinds SHALL order them blank-equivalent, then numbers, then text,
then logicals, so sorting and lookup are total and deterministic. Text comparison SHALL be
case-insensitive for equality and SHALL use the active locale collation for ordering.

#### Scenario: Number sorts before text

- **WHEN** the number 10 and the text for the digit 2 are compared
- **THEN** the number sorts before the text

#### Scenario: Case-insensitive equality

- **WHEN** a Vietnamese place name is compared for equality with the same name in lower case
- **THEN** they are equal

#### Scenario: Vietnamese ordering uses locale collation

- **WHEN** the place names Da Nang, Can Tho and Dak Lak, written with their Vietnamese
  diacritics, are ordered under vi-VN collation
- **THEN** Can Tho comes first and the two names beginning with the Vietnamese letter D-with-stroke
  follow it, that letter ordering after plain D as Vietnamese alphabetical order requires

### Requirement: Date and time serials under two epochs

A workbook SHALL record which date system it uses: the 1900 system, where serial 1 is
1900-01-01, or the 1904 system, where serial 0 is 1904-01-01. A time SHALL be the fractional
part of the serial. Conversion both ways SHALL use calendar arithmetic from a date library, not
hand-rolled month or leap-year tables.

#### Scenario: Known serial converts under the 1900 system

- **WHEN** serial 45,000 is converted to a date in a workbook using the 1900 system
- **THEN** the result is 2023-03-15

#### Scenario: The same serial differs under the 1904 system

- **WHEN** serial 45,000 is converted in a workbook using the 1904 system
- **THEN** the result is a date four years and one day later than under the 1900 system

#### Scenario: Fractional part is the time of day

- **WHEN** a serial whose fractional part is one half is converted
- **THEN** the time is noon

### Requirement: The 1900 leap-year discrepancy is reproduced deliberately

For interchange, the 1900 date system SHALL treat serial 60 as the date 1900-02-29, which did
not exist, because the published file formats require it. VietCell SHALL document this as an
interchange compatibility rule rather than a calendar fact, and SHALL NOT let it affect the 1904
system.

#### Scenario: Serial 60 is accepted for interchange

- **WHEN** a file written by another application stores serial 60 and it is read in the 1900
  system
- **THEN** the value round-trips unchanged rather than being rejected or shifted

#### Scenario: Dates after the discrepancy align

- **WHEN** serial 61 is converted in the 1900 system
- **THEN** the result is 1900-03-01

### Requirement: Typed entry resolves what the user meant

When a user types into a cell, VietCell SHALL decide the resulting value kind from the text
using the active locale: a leading equals sign starts a formula, text matching a locale date or
time pattern becomes a serial with a matching number format, text matching a locale number
becomes a number, the logical literals become logicals, and anything else stays text.

#### Scenario: Vietnamese date order is recognized

- **WHEN** the active locale is vi-VN and the user types the last day of 2026 in day-month-year
  order with slashes
- **THEN** the cell holds the matching serial with a day-month-year number format

#### Scenario: Ambiguous date is read in locale order

- **WHEN** the active locale is vi-VN and the user types a date whose first two components are
  both valid as a day and as a month
- **THEN** the first component is read as the day, following Vietnamese convention

#### Scenario: Leading apostrophe forces text

- **WHEN** the user types an apostrophe followed by a Vietnamese phone number with a leading zero
- **THEN** the cell holds that number as text with its leading zero intact, and the apostrophe is
  not part of the value

---

# Domain: `localization/`

Translation system, locale data, number formats, collation. 4 capabilities, 30 requirements.

## `localization/locale-data`

*6 requirements · 15 scenarios · introduced by `locale-and-number-formats`*

> Holds the conventions that decide how a locale writes a number, a currency amount and a date, so
> entry and display agree with what a user in that country expects, with Vietnamese supplied as a
> first-class locale.

### Requirement: A locale defines a documented set of conventions

A locale SHALL supply the decimal separator, the grouping separator, the grouping pattern, the
list separator, the currency symbol with its position and spacing, short and long date patterns,
time patterns, month and day names in long and short form, the meridiem indicators, and the
first day of the week. Every one SHALL be data, not code.

#### Scenario: A locale is complete or rejected

- **WHEN** a locale definition omits one of the required conventions
- **THEN** loading it fails naming the missing convention, rather than falling back silently

#### Scenario: Conventions are reported to callers

- **WHEN** the display or entry path asks the active locale for its decimal separator
- **THEN** it receives the locale's value with no hard-coded default involved

### Requirement: Vietnamese locale values are specified

The vi-VN locale SHALL use a comma as the decimal separator, a dot as the grouping separator,
groups of three digits, a semicolon as the list separator, the đồng symbol placed after the
amount with a non-breaking space, day-month-year date order, 24-hour time, Vietnamese month and
day names, and Monday as the first day of the week.

#### Scenario: A Vietnamese amount displays conventionally

- **WHEN** one and a half million đồng is displayed under vi-VN currency conventions
- **THEN** the integer part is dot-grouped, the decimal separator is a comma, and the đồng symbol
  follows the amount

#### Scenario: Week starts on Monday

- **WHEN** a weekday calculation or a calendar surface uses the first day of the week under vi-VN
- **THEN** Monday is treated as the first day

#### Scenario: Vietnamese day names are used

- **WHEN** a long date is displayed under vi-VN
- **THEN** the weekday and month names are the Vietnamese ones

### Requirement: The list separator is the function argument separator

The locale's list separator SHALL also separate function arguments when a user types or reads a
formula, so a locale that uses a comma as the decimal separator does not make formulas
ambiguous. The separator stored in a file SHALL remain the interchange comma.

#### Scenario: A Vietnamese user types a semicolon

- **WHEN** the data locale is vi-VN and a user types a two-argument function separating the
  arguments with a semicolon
- **THEN** the formula parses, and the arguments are the two the user intended

#### Scenario: Stored formula keeps the interchange separator

- **WHEN** that formula is saved and the file is inspected
- **THEN** its arguments are separated by a comma, so another application reads it correctly

#### Scenario: The wrong separator is reported, not guessed

- **WHEN** the data locale is vi-VN and a user separates arguments with a comma that is also the
  decimal separator, making the formula ambiguous
- **THEN** entry fails with a message naming the expected separator, in the interface language

### Requirement: A workbook records the locale its content was authored in

A workbook SHALL store the data locale it was authored under. Opening it SHALL keep stored values
and format codes unchanged and display them under the reader's active data locale, and SHALL
report in the file's open result which locale the content was authored in.

#### Scenario: Opening a foreign-locale workbook

- **WHEN** a workbook authored under a comma-grouping locale is opened by a vi-VN user
- **THEN** the numbers are unchanged and display with dot grouping, and the open result names the
  authoring locale

#### Scenario: Authoring locale is preserved on save

- **WHEN** a vi-VN user edits and saves a workbook authored elsewhere
- **THEN** the stored authoring locale is updated to vi-VN and no stored value is rewritten

### Requirement: The data locale is selectable and independent of the interface language

The data locale SHALL be settable by the user, SHALL default to the operating system's regional
setting, and SHALL be changeable without restarting. Changing it SHALL NOT change the interface
language, and SHALL NOT rewrite stored values or format codes.

#### Scenario: Locale change redisplays without rewriting

- **WHEN** the user switches the data locale while a workbook is open
- **THEN** displayed numbers and dates follow the new locale immediately and no cell value changes

#### Scenario: Interface language is unaffected

- **WHEN** the data locale changes to vi-VN with the interface language set to English
- **THEN** the interface stays English

#### Scenario: Locale change is undoable only if it changed content

- **WHEN** the data locale changes and no content changed
- **THEN** no undo step is added, as the session-state requirement in
  `engine/session-and-history` requires

### Requirement: An unsupported locale degrades visibly

When the operating system reports a locale VietCell has no definition for, VietCell SHALL fall
back to a documented default, and SHALL tell the user which locale was requested and which was
used, rather than appearing to support it.

#### Scenario: Unknown system locale is reported

- **WHEN** VietCell starts on a system whose locale has no definition
- **THEN** the documented default locale is active and a notice names the requested locale and
  the substitute

#### Scenario: Fallback is not silent in automation

- **WHEN** an automation client reads the active locale after such a fallback
- **THEN** the result reports the substitution, not merely the substitute

## `localization/number-format-codes`

*11 requirements · 29 scenarios · introduced by `fix-time-only-value-display`*

> Turns a stored value and a format code into the text a user reads, so a number can show as a
> Vietnamese đồng amount, a day-month-year date, a percentage or an elapsed duration without
> changing the value underneath.

### Requirement: A format code has up to four sections

A format code SHALL be divided by semicolons into at most four sections, applied in order to
positive numbers, negative numbers, zero, and text. A code with fewer sections SHALL apply the
documented fallbacks: one section applies to all numbers, two apply to non-negative and
negative, three leave text unformatted.

#### Scenario: Two sections split by sign

- **WHEN** a code has two sections and the value is negative
- **THEN** the second section formats it, and the sign is produced by that section rather than
  prepended automatically

#### Scenario: Text section only applies to text

- **WHEN** a four-section code formats a text value
- **THEN** the fourth section is used and the numeric sections are not consulted

#### Scenario: A fifth section is rejected

- **WHEN** a code contains five sections
- **THEN** parsing fails with an error naming the section count, and the cell keeps its previous
  format

### Requirement: Digit placeholders control rounding and padding

The code SHALL support a placeholder that shows a digit or zero, one that shows a digit or
nothing, and one that shows a digit or an aligning space. The integer part SHALL never be
truncated; the fractional part SHALL be rounded half away from zero to the number of fractional
placeholders.

#### Scenario: Fraction is rounded, not truncated

- **WHEN** a value with three decimal places is formatted with two fractional placeholders and
  its third decimal is 5
- **THEN** the second decimal is rounded up

#### Scenario: Integer part is never cut

- **WHEN** a four-digit value is formatted with a code having two integer placeholders
- **THEN** all four digits are shown

#### Scenario: Optional placeholder omits a zero

- **WHEN** a whole number is formatted with an optional fractional placeholder
- **THEN** no decimal separator and no trailing zero are shown

### Requirement: Grouping and scaling come from the code and the locale

A grouping separator inside the digit placeholders SHALL enable locale grouping. The same
separator placed after the last digit placeholder SHALL instead scale the value down by a
thousand per occurrence. A percent sign SHALL scale the value up by a hundred and show the sign.

#### Scenario: Vietnamese grouping uses the locale separator

- **WHEN** a value in the millions is formatted with grouping under vi-VN
- **THEN** the groups are separated by a dot and the decimal separator is a comma

#### Scenario: Trailing separator scales to thousands

- **WHEN** a value of 1,500,000 is formatted with a code ending in one grouping separator after
  the digits
- **THEN** the displayed number is 1,500 scaled to thousands, and the stored value is unchanged

#### Scenario: Percent scales and marks

- **WHEN** the stored value 0.075 is formatted as a percentage with one decimal
- **THEN** the display reads 7.5 followed by the percent sign, with the locale's decimal
  separator

### Requirement: Date and time patterns format a serial

The code SHALL support year, month, day, hour, minute, second and fractional-second patterns,
twelve-hour time with a meridiem indicator, and the locale's month and day names in long and
short form. Minute and month SHALL be disambiguated by position relative to a time pattern.

#### Scenario: Vietnamese month name is used

- **WHEN** a serial is formatted with a long month-name pattern under vi-VN
- **THEN** the Vietnamese month name is shown

#### Scenario: Minute versus month is resolved by context

- **WHEN** the same letter pattern appears after an hour pattern and elsewhere after a day
  pattern
- **THEN** the first is formatted as minutes and the second as a month

#### Scenario: A non-serial value with a date code

- **WHEN** a text value carries a date format code
- **THEN** the text section applies if present, and otherwise the text is shown unformatted
  rather than converted

### Requirement: Elapsed time exceeds the clock

A pattern enclosed in square brackets SHALL show elapsed hours, minutes or seconds accumulated
rather than wrapped, so a total of 30 hours shows as 30 and not as 6.

#### Scenario: Hours accumulate past 24

- **WHEN** a serial representing 30 hours is formatted with an elapsed-hours pattern
- **THEN** the display reads 30 hours

#### Scenario: Wrapped pattern still wraps

- **WHEN** the same serial is formatted with an ordinary hours pattern
- **THEN** the display reads 6 hours

### Requirement: Fractions and scientific notation

The code SHALL support a fraction form with a fixed or digit-limited denominator, and a
scientific form with an exponent whose sign and digit count the code controls.

#### Scenario: Fraction with a limited denominator

- **WHEN** a value is formatted as a fraction with a two-digit denominator limit
- **THEN** the nearest fraction with a denominator under 100 is shown

#### Scenario: Scientific exponent shows its sign

- **WHEN** a small value is formatted with a scientific code requiring an exponent sign
- **THEN** the exponent is shown with a minus sign and the required number of digits

### Requirement: Literals, repeat-and-fill and padding

A code SHALL include literal characters directly, escaped, or in quotes, and SHALL support a
repeat-and-fill marker that fills the remaining column width with the following character and a
width-padding marker that reserves the width of the following character.

#### Scenario: Repeat fills the column

- **WHEN** a code uses the repeat marker followed by a dash and the cell is widened
- **THEN** the dashes fill the new width and the value stays aligned

#### Scenario: Padding reserves width without printing

- **WHEN** a code uses the padding marker followed by a closing parenthesis
- **THEN** a space the width of that parenthesis is reserved and no parenthesis is drawn

### Requirement: Colours and comparison conditions select a section

A section MAY name a colour, applied to the displayed text. A section MAY carry a comparison
condition, and the first section whose condition matches SHALL be used. A conditional code
SHALL fall back to the last unconditional section when no condition matches.

#### Scenario: Negative values are coloured

- **WHEN** a code colours its negative section red and the value is negative
- **THEN** the displayed text is red, and the cell's own font colour is unchanged

#### Scenario: Condition selects a section

- **WHEN** a code's first section applies to values above a threshold and the value is below it
- **THEN** a later section formats the value

#### Scenario: Colour must be from the documented set

- **WHEN** a code names a colour outside the documented set
- **THEN** parsing fails naming the colour, and the cell keeps its previous format

### Requirement: The General format adapts to the value and the width

When no format is set, a value SHALL be displayed under the General format: a number shows as
many significant digits as fit the column, switching to scientific notation when the magnitude
makes the fixed form unreadable; text shows unchanged; and a value too wide for its column after
adaptation SHALL be shown as a width-overflow marker rather than silently truncated.

#### Scenario: Narrow column switches to scientific

- **WHEN** a very large number is displayed under General in a narrow column
- **THEN** it is shown in scientific notation rather than cut off

#### Scenario: Overflow is visible

- **WHEN** a date-formatted value cannot fit its column at all
- **THEN** the cell shows the overflow marker, and widening the column restores the value

#### Scenario: General uses locale separators

- **WHEN** a fractional number is displayed under General with the data locale set to vi-VN
- **THEN** its decimal separator is a comma

### Requirement: Format codes are stored unlocalized

A format code SHALL be stored in its interchange form, with the pattern letters and the
separator placeholders independent of locale, and SHALL be presented to the user in the locale's
conventions. A workbook SHALL therefore display correctly for a user in another locale.

#### Scenario: A code written under vi-VN opens elsewhere

- **WHEN** a workbook whose cells use grouped currency codes is opened with a different data
  locale
- **THEN** the numbers group and separate using that locale's conventions from the same stored
  code

#### Scenario: The format dialog shows locale conventions

- **WHEN** a user in vi-VN inspects a cell's custom format
- **THEN** the sample preview uses Vietnamese separators while the stored code is unchanged

### Requirement: Built-in formats include Vietnamese conventions

VietCell SHALL ship a catalogue of built-in formats, and that catalogue SHALL include a
Vietnamese đồng currency format and an accounting form of it, day-month-year short and long
date formats, and a 24-hour time format, available whenever the data locale is vi-VN.

#### Scenario: Đồng currency is one click away

- **WHEN** a vi-VN user applies the currency format from the catalogue
- **THEN** the cell shows the đồng symbol in the position Vietnamese convention uses, with dot
  grouping and no decimals by default

#### Scenario: Short date is day-month-year

- **WHEN** a vi-VN user applies the short date format
- **THEN** the date displays day first, then month, then year

#### Scenario: Catalogue names are translated

- **WHEN** the catalogue is listed with the interface language set to Vietnamese
- **THEN** each format's name is Vietnamese while its stored code is unchanged

## `localization/text-services`

*6 requirements · 15 scenarios · introduced by `add-spelling-and-accessibility-checks`*

> Makes text behave correctly for Vietnamese: the same word compares equal however its tone marks
> were typed, sorts in Vietnamese alphabetical order, and can be found with or without diacritics
> when the user asks for that.

### Requirement: Text is normalized on entry

Text entering a workbook — typed, pasted, or imported — SHALL be normalized to one documented
Unicode normal form before it is stored, so a word typed with a precomposed character and the
same word typed with a combining mark are stored identically and compare equal.

#### Scenario: Two encodings of the same word unify

- **WHEN** a Vietnamese word is typed once with precomposed vowel-plus-tone characters and once
  with a base vowel followed by a combining tone mark
- **THEN** both cells hold identical stored text and compare equal

#### Scenario: Normalization does not alter other scripts

- **WHEN** text in a script unaffected by the chosen normal form is entered
- **THEN** its bytes are unchanged

#### Scenario: Length reflects the stored form

- **WHEN** a character-count function is applied to a normalized Vietnamese word
- **THEN** the count is of the stored form's characters, and the same word typed either way gives
  the same count

### Requirement: Case folding covers Vietnamese letters

Case conversion and case-insensitive comparison SHALL handle every Vietnamese letter, including
the vowels carrying diacritics and the letter D with stroke, and SHALL NOT alter a tone mark when
changing case.

#### Scenario: Uppercasing keeps tone marks

- **WHEN** a Vietnamese word with tone marks is converted to upper case
- **THEN** each letter is uppercased and every tone mark is preserved in place

#### Scenario: D with stroke folds to its own pair

- **WHEN** the letter D with stroke is compared case-insensitively with its upper-case form
- **THEN** they are equal, and neither is equal to plain D

### Requirement: Collation orders the Vietnamese alphabet

Ordering text under vi-VN SHALL follow Vietnamese alphabetical order: the letters with
diacritics sort after their base letter rather than being treated as the base letter, D with
stroke sorts after D, and tone marks order within a letter in the conventional Vietnamese
sequence.

#### Scenario: Diacritic letters follow their base

- **WHEN** words beginning with A, A-with-breve and A-with-circumflex are sorted under vi-VN
- **THEN** they order with plain A first, then A-with-breve, then A-with-circumflex

#### Scenario: D with stroke follows D

- **WHEN** words beginning with D and with D-with-stroke are sorted under vi-VN
- **THEN** every D word precedes every D-with-stroke word

#### Scenario: Tone marks order within a letter

- **WHEN** words differing only by the tone mark on the same vowel are sorted under vi-VN
- **THEN** they order in the conventional Vietnamese tone sequence, deterministically

### Requirement: Collation follows the active locale and is reported

Sorting and ordered comparison SHALL use the active data locale's collation, and a sort result
SHALL record which locale's collation produced it. Sorting the same data under a different
locale MAY give a different order, and this SHALL be documented rather than treated as a defect.

#### Scenario: Sort records its collation

- **WHEN** a range is sorted
- **THEN** the result reports the locale whose collation was used

#### Scenario: Same data, different locale, different order

- **WHEN** a column of Vietnamese names is sorted under vi-VN and then under a locale with no
  Vietnamese rules
- **THEN** the two orders may differ, and each is stable and reproducible under its own locale

### Requirement: Diacritic-insensitive matching is opt-in

Text matching SHALL be diacritic-sensitive by default, so two distinct Vietnamese words are not
treated as the same. A search or lookup MAY be asked to ignore diacritics, and that choice SHALL
be explicit at the call site and visible in the interface.

#### Scenario: Default matching distinguishes words

- **WHEN** a search for a Vietnamese word without diacritics runs with the default setting
- **THEN** cells holding the diacritic-bearing word do not match

#### Scenario: Opt-in matching finds both

- **WHEN** the user enables ignore-diacritics in the find interface and searches the same term
- **THEN** cells holding the word with and without diacritics both match, and the interface shows
  that the option is on

#### Scenario: Formula lookups are unaffected by the interface option

- **WHEN** the find interface has ignore-diacritics enabled and a lookup function is evaluated
- **THEN** the lookup is diacritic-sensitive, because the option is a property of the search
  call, not a global mode

### Requirement: Text services never panic on hostile input

The normalization, folding, collation and matching paths SHALL return a result or an error for
any byte sequence or string, including unpaired surrogates in imported data, very long strings,
and dense combining-mark sequences.

#### Scenario: Dense combining marks are handled

- **WHEN** a cell holds a base character followed by thousands of combining marks and is sorted
  and searched
- **THEN** the operations complete or return an error, and none panics

#### Scenario: Invalid imported bytes are rejected at the boundary

- **WHEN** imported data contains bytes that are not valid text in its declared encoding
- **THEN** the import reports a warning naming the location and substitutes a replacement
  character rather than storing invalid text

## `localization/translation-system`

*7 requirements · 16 scenarios · introduced by `foundation-core-and-command-model`*

> Makes every piece of text VietCell shows a person translatable through one mechanism, with
> Vietnamese shipping as a first-class language from the first release, so no feature has to be
> retrofitted for language later.

### Requirement: All user-facing text goes through the translation system

Every string VietCell presents to a person — labels, menus, dialogs, status text, warnings and
error explanations — SHALL be looked up through the translation system. Strings that are part of
an interchange contract, such as function names, error value text and address notation, SHALL
NOT be translated.

#### Scenario: A new label is translatable

- **WHEN** a change adds a user-facing label
- **THEN** that label is declared through the translation system and appears in the catalogue of
  translatable strings

#### Scenario: A hard-coded label is caught

- **WHEN** a change presents a literal string to the user without going through the translation
  system
- **THEN** the repository check for untranslated strings fails and names the string and its
  location

#### Scenario: Interchange text is excluded

- **WHEN** a function name or an error value text is displayed
- **THEN** it is not looked up for translation and reads identically in every language

### Requirement: English strings are the translation keys

The source text SHALL be English, and that English text SHALL be the key under which
translations are stored. A change SHALL add English text only; translated catalogues are
supplied separately so that translation work never blocks a feature.

#### Scenario: Feature change adds English only

- **WHEN** a feature change adds three new user-facing strings
- **THEN** the change contains their English text and no translated catalogue edits

#### Scenario: Renaming English text is a key change

- **WHEN** the English text of an existing string is changed
- **THEN** the change reports that its translations are now missing, so they can be re-supplied

### Requirement: Vietnamese is a shipping locale

Vietnamese (vi-VN) SHALL be a supported interface language in every release, selectable by the
user and detected from the operating system when it is the system language. Vietnamese text
SHALL render with its full diacritics in every interface surface, including cells, the formula
bar, dialogs and the window title.

#### Scenario: Vietnamese is selectable

- **WHEN** the user opens the language setting
- **THEN** Vietnamese is listed and selecting it switches the interface without a restart

#### Scenario: Vietnamese is detected from the system

- **WHEN** VietCell starts on a system whose language is Vietnamese and the user has not chosen a
  language
- **THEN** the interface starts in Vietnamese

#### Scenario: Diacritics render correctly

- **WHEN** Vietnamese text using stacked tone marks is shown in a cell, in the formula bar and in
  a dialog
- **THEN** each mark renders in place with no clipping and no substituted glyph

### Requirement: A missing translation falls back to English

When a string has no translation in the active language, VietCell SHALL display the English
source text. A missing translation SHALL NOT produce an empty label, a key, a placeholder or a
failure, and SHALL NOT block a release.

#### Scenario: Untranslated string shows English

- **WHEN** the active language is Vietnamese and a string has no Vietnamese translation
- **THEN** the English text is shown in its place

#### Scenario: Coverage is reportable

- **WHEN** a maintainer asks for translation coverage
- **THEN** a report lists, per language, how many strings are translated and which are missing

### Requirement: Placeholders are ordered by the translation

A translatable string with substituted values SHALL identify each value by name, so a
translation can place them in a different order than English without changing code. A
translation that omits or misnames a placeholder SHALL be reported rather than shown broken.

#### Scenario: Vietnamese reorders the values

- **WHEN** an English message names a count and then a sheet, and the Vietnamese translation
  needs the sheet first
- **THEN** the Vietnamese message places them in its own order using the same named values

#### Scenario: Bad placeholder is reported

- **WHEN** a translation references a placeholder the source string does not define
- **THEN** the translation check fails naming the string and the placeholder, and the interface
  falls back to English for it

### Requirement: Layout survives longer translations

Interface layout SHALL accommodate translated text that is longer than the English source,
wrapping or eliding rather than overlapping or truncating silently. Vietnamese labels are often
longer than English ones, so this SHALL be verified for Vietnamese, not only for English.

#### Scenario: Longer Vietnamese label fits

- **WHEN** a Vietnamese label is substantially longer than its English source
- **THEN** its control grows, wraps or elides with its full text available to the user, and does
  not overlap a neighbouring control

#### Scenario: Elided text stays reachable

- **WHEN** a label is elided for width
- **THEN** its full text is available through a tooltip and to assistive technology

### Requirement: Language choice is separate from data locale

The interface language and the data locale SHALL be settable independently. Changing the
interface language SHALL NOT change how numbers, dates or currency are parsed or displayed, and
changing the data locale SHALL NOT change the interface language.

#### Scenario: Vietnamese interface with another data locale

- **WHEN** the user sets the interface to Vietnamese and keeps a non-Vietnamese data locale
- **THEN** menus are Vietnamese while number and date entry follow the chosen data locale

#### Scenario: Data locale change leaves the interface alone

- **WHEN** the user switches the data locale to vi-VN
- **THEN** the interface language is unchanged

---

# Domain: `engine/`

Session, documents, command registry, history, clipboard. 3 capabilities, 26 requirements.

## `engine/command-registry`

*8 requirements · 18 scenarios · introduced by `foundation-core-and-command-model`*

> Makes every user-visible action in VietCell one named, parameterized, discoverable command, so
> the interface, the command line and the agent interface all reach the same behaviour and no
> feature exists that only a mouse can trigger.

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

## `engine/editing-operations`

*10 requirements · 30 scenarios · introduced by `add-go-to-special`*

> The operations a user spends the day in — copy and paste, filling a series, inserting and
> deleting rows, sorting, filtering, finding and replacing — specified once, as commands, so they
> behave identically in the interface, the command line and the agent interface.

### Requirement: Copy and cut capture a complete picture of a range

Copying a range SHALL capture its values, formulas, formats, number formats, validation,
conditional rules, annotations, and row and column sizes. Cutting SHALL capture the same and mark
the source for removal on paste, leaving the source intact until the paste happens.

#### Scenario: Cut source survives until paste

- **WHEN** a range is cut and the user presses escape instead of pasting
- **THEN** the source range is unchanged

#### Scenario: Cut moves references rather than adjusting them

- **WHEN** a range referenced by a formula elsewhere is cut and pasted to a new location
- **THEN** the referring formula points at the new location

#### Scenario: Copy preserves annotations

- **WHEN** a range containing a comment thread is copied and pasted
- **THEN** the pasted range carries the thread

### Requirement: Paste adjusts relative references

Pasting a copied formula SHALL adjust its relative references by the offset between source and
destination, and SHALL leave absolute components fixed. A reference that would move outside the
grid SHALL become a reference error in the pasted formula rather than wrapping.

#### Scenario: Relative reference shifts by the offset

- **WHEN** a formula referring one cell to its left is copied one column right
- **THEN** the pasted formula still refers one cell to its left

#### Scenario: Absolute reference does not move

- **WHEN** a formula with a fully absolute reference is copied anywhere
- **THEN** the pasted formula's reference is unchanged

#### Scenario: Off-grid reference becomes an error

- **WHEN** a formula referring to the cell above is copied to the first row
- **THEN** the pasted formula holds a reference error, and the paste result warns about it

### Requirement: Paste special selects what is pasted

Paste SHALL offer documented variants — values only, formulas only, formats only, number formats
only, validation only, column widths only, everything except borders, and link-to-source — plus
transpose and the arithmetic operations add, subtract, multiply and divide applied against the
destination. Skip-blanks SHALL be available for every variant.

#### Scenario: Values only drops formulas

- **WHEN** a range of formulas is pasted as values only
- **THEN** the destination holds the computed values and no formulas

#### Scenario: Transpose turns rows into columns

- **WHEN** a single-row range is pasted transposed
- **THEN** the destination holds the same values down a single column

#### Scenario: Arithmetic paste combines with the destination

- **WHEN** a range of numbers is pasted with the add operation onto non-empty cells
- **THEN** each destination cell holds its previous value plus the pasted one

#### Scenario: Skip-blanks leaves destinations alone

- **WHEN** a range containing blanks is pasted with skip-blanks enabled
- **THEN** the destination cells under those blanks are unchanged

### Requirement: Paste reports what it could not do

A paste that cannot complete fully — a destination shape that does not match, a protected cell,
a validation failure, a reference error — SHALL report exactly what was affected and SHALL NOT
report plain success.

#### Scenario: Mismatched shape is refused

- **WHEN** a multi-cell range is pasted onto a destination whose shape is not a multiple of the
  source
- **THEN** the command fails explaining the shape mismatch and nothing is written

#### Scenario: Partial paste over protected cells

- **WHEN** a paste covers both editable and locked cells on a protected sheet
- **THEN** the result is a partial outcome naming the cells that were not written

### Requirement: Fill extends values, formulas, formats and series

Filling a range from a seed SHALL copy values, adjust formulas like a paste, extend a detected
numeric or date series, and extend a custom list. Fill SHALL work in all four directions and
SHALL offer a fill-without-formatting choice.

#### Scenario: Numeric series is detected from two seeds

- **WHEN** two cells holding 2 and 4 are selected and filled down
- **THEN** the filled cells continue 6, 8, 10

#### Scenario: Date series steps by the detected unit

- **WHEN** two cells holding the first days of consecutive months are filled down
- **THEN** the filled cells continue by month under the active locale's calendar arithmetic

#### Scenario: Vietnamese custom list extends

- **WHEN** a custom list of Vietnamese weekday names is configured and its first entry is filled
- **THEN** the fill continues through that list in order and wraps at its end

#### Scenario: Fill without formatting keeps the destination's look

- **WHEN** a fill is performed with the without-formatting choice
- **THEN** values and formulas are filled and the destination's existing formats are kept

### Requirement: Structural insert and delete shift and adjust

Inserting or deleting cells, rows or columns SHALL shift the affected content in the stated
direction, adjust every formula reference in the workbook accordingly, and move annotations,
conditional ranges, validation ranges, tables and defined-name definitions with it.

#### Scenario: Deleting a referenced row breaks only that reference

- **WHEN** a row containing a cell referenced by a formula is deleted
- **THEN** that formula reports a reference error and formulas referring to other rows are
  adjusted and still correct

#### Scenario: Insert shifts conditional ranges

- **WHEN** a row is inserted inside a range carrying a conditional rule
- **THEN** the rule's range grows to include the new row

#### Scenario: Insert is one undo step

- **WHEN** a column insert that adjusts hundreds of formulas is undone
- **THEN** every formula and range returns to its previous state in one step

### Requirement: Sort orders rows by one or more keys

Sort SHALL accept several keys with per-key direction, per-key sort-by (values, cell colour, font
colour, icon) and a custom-list order, SHALL use the active locale's collation for text, and
SHALL optionally treat the first row as headers. Sort SHALL move whole rows of the sorted range
so rows stay intact.

#### Scenario: Multi-key sort applies keys in order

- **WHEN** a range is sorted by one column ascending then another descending
- **THEN** rows are ordered by the first key, and ties are broken by the second

#### Scenario: Vietnamese text sorts by locale collation

- **WHEN** a column of Vietnamese names is sorted ascending under vi-VN
- **THEN** the order follows Vietnamese alphabetical order, and the result reports the collation
  locale used

#### Scenario: Rows stay intact

- **WHEN** only one column of a wider data block is selected and a sort is requested
- **THEN** the user is asked whether to expand the selection, and sorting without expanding is
  reported as affecting only that column

### Requirement: Filtering hides rows without changing data

An autofilter SHALL be applicable to a range or a table, with per-column criteria by value
selection, text, number, date, colour, and top-and-bottom rank. Filtering SHALL hide
non-matching rows and SHALL NOT alter any cell. The active criteria SHALL be reportable.

#### Scenario: Filter hides rather than deletes

- **WHEN** a filter is applied and then cleared
- **THEN** every row is visible again with its data unchanged

#### Scenario: Value list offers distinct values

- **WHEN** a column's filter list is opened over Vietnamese labels
- **THEN** the distinct values are listed in locale collation order

#### Scenario: Criteria are reportable headless

- **WHEN** an automation client asks for the active filter criteria
- **THEN** each column's criteria are reported, along with the count of hidden rows

### Requirement: Find and replace span a defined scope

Find SHALL search a selection, a sheet or the whole workbook, in values or in formulas, with
options for case sensitivity, whole-cell matching and diacritic insensitivity. Replace SHALL
report how many replacements it made, and replace-all SHALL be one undo step.

#### Scenario: Diacritic-insensitive find is opt-in

- **WHEN** the user searches for a bare-spelling Vietnamese term with the ignore-diacritics
  option enabled
- **THEN** cells holding the diacritic-bearing spelling match, and with the option off they do not

#### Scenario: Replace all is one undo step

- **WHEN** replace-all changes two hundred cells and the user undoes once
- **THEN** all two hundred revert

#### Scenario: Searching formulas finds the text in the formula

- **WHEN** the search looks in formulas for a function name
- **THEN** cells whose formula contains it are found, including those whose displayed value does
  not

### Requirement: Every editing operation is a command available headless

Each operation in this capability SHALL be a registered command, reachable from the command line
and the agent interface with parameters, and SHALL report its outcome identically on every path.

#### Scenario: Paste special from automation

- **WHEN** an automation client pastes values-only with transpose into a named range
- **THEN** the operation completes and reports the same outcome it would in the interface

#### Scenario: Clipboard is addressable headless

- **WHEN** an automation client copies a range and pastes it in a later call
- **THEN** the clipboard content persists between the calls within the session

## `engine/session-and-history`

*8 requirements · 19 scenarios · introduced by `foundation-core-and-command-model`*

> Holds the open documents, the selection and the edit history for a VietCell session, so a user
> can undo any change, a script can make many changes that undo as one, and a defect in one
> command cannot leave a document in a half-edited state.

### Requirement: A session holds several independent documents

A session SHALL hold zero or more open documents, each with its own content, selection and
history, and SHALL identify one as active. Executing a command SHALL affect only the document it
names, defaulting to the active one.

#### Scenario: Undo is per document

- **WHEN** a change is made in one document and the user switches to another and undoes
- **THEN** nothing in the second document changes, and the first document keeps its change

#### Scenario: Closing a document releases its history

- **WHEN** a document is closed
- **THEN** its history is released and the remaining documents keep theirs

### Requirement: Selection is session state, not document content

The session SHALL record, per document, the active sheet, the active cell and the selected
ranges, including a multi-area selection. Changing the selection SHALL NOT mark the document
modified and SHALL NOT add an undo step.

#### Scenario: Selecting does not dirty the document

- **WHEN** the user selects a different range in a saved document
- **THEN** the document is still reported as saved

#### Scenario: Multiple areas are selectable

- **WHEN** the user selects two non-adjacent ranges
- **THEN** the selection reports both areas, and a command applied to the selection applies to
  both

### Requirement: Undo and redo restore the previous state

A command that changes a document SHALL add exactly one undo step. Undo SHALL restore the
document and the selection as they were immediately before that command, and redo SHALL reapply
it. Making a new change after an undo SHALL discard the redo stack.

#### Scenario: Undo restores content and selection

- **WHEN** a command changes a range and the user undoes it
- **THEN** the range holds its prior values and the selection is what it was before the command

#### Scenario: New change clears redo

- **WHEN** the user undoes a change and then makes a different change
- **THEN** redo is unavailable

#### Scenario: Undo at the start of history

- **WHEN** the user undoes with no steps in history
- **THEN** nothing changes and the undo control is disabled rather than failing

### Requirement: Grouped commands undo as one step

The engine SHALL let a caller run several commands as one undo step, both within a single call
and across calls through an explicitly opened and closed group. While a group is open on a
document, its commands SHALL add no undo steps of their own and undo and redo SHALL be
unavailable on that document.

#### Scenario: A script is one undo step

- **WHEN** a script makes twenty edits inside one group and the user undoes once
- **THEN** all twenty edits are reverted together

#### Scenario: Undo is unavailable while a group is open

- **WHEN** a group is open on a document
- **THEN** undo and redo on that document are disabled, and the interface says why

### Requirement: A failed group rolls back completely

If a grouped operation fails or is rolled back, every change it made SHALL be reverted and no
undo step SHALL remain for it, so a partial result is never left behind.

#### Scenario: Failure mid-group reverts everything

- **WHEN** the tenth of twenty grouped edits fails
- **THEN** the document is as it was before the first edit, and the result reports the failure

#### Scenario: Abandoned group is recoverable

- **WHEN** a caller opens a group and stops without closing it, and the user then asks to stop
  the running action
- **THEN** the open group is rolled back, undo works on that document again, and the user is told
  in the interface language

### Requirement: History is bounded by steps and by retained memory

History SHALL retain at most a documented number of steps, and SHALL also trim older steps when
its estimated retained content exceeds a documented memory budget. The newest step SHALL remain
undoable even if that step alone exceeds the budget. The budget is a retention policy, not a
measure or a cap of process memory, and SHALL be documented as such.

#### Scenario: Oldest steps are trimmed at the step limit

- **WHEN** the number of steps would exceed the limit
- **THEN** the oldest step is discarded and the newest is retained

#### Scenario: A single huge step stays undoable

- **WHEN** one command changes more content than the whole memory budget
- **THEN** that step is still undoable, and older steps are trimmed to make room

### Requirement: A panicking command cannot corrupt a document

Command execution SHALL catch escaped panics and report a translated failure naming the
command, including under vi-VN. Outside a group, recovery SHALL restore pre-command content,
selection and history. Inside a group, it SHALL roll back and close the outermost group,
preserve prior history and create no group undo step. The session SHALL remain usable.

#### Scenario: Panic leaves no trace in the document

- **WHEN** a command panics part-way through editing outside an undo group
- **THEN** the document, selection and history are as they were before it ran, and the result is
  a failure naming the command

#### Scenario: Session survives the panic

- **WHEN** the user runs another command after a panicking one
- **THEN** it executes normally

#### Scenario: A group open before the panic still undoes correctly

- **WHEN** a command panics while a group opened before it was still open
- **THEN** the entire outermost group is rolled back and closed, the document and selection
  equal their pre-group state, no step remains for the group, and prior undo and redo remain usable

### Requirement: Modified state and save are explicit

The session SHALL report, per document, whether it has unsaved changes, and SHALL mark a
document unmodified when it is saved. Closing a document with unsaved changes SHALL require an
explicit decision rather than discarding them silently.

#### Scenario: Saving clears the modified flag

- **WHEN** a modified document is saved successfully
- **THEN** it reports no unsaved changes

#### Scenario: Closing with unsaved changes asks first

- **WHEN** a close is requested for a document with unsaved changes
- **THEN** the result asks for a decision, in the interface language, and nothing is discarded
  until the user chooses

#### Scenario: Automation close requires an explicit choice

- **WHEN** an automation client requests a close on a modified document without stating whether
  to discard
- **THEN** the command fails saying the choice is required, rather than discarding the changes

---

# Domain: `model/`

Workbook, sheets, cell storage, styles, tables, visual-object data. 8 capabilities, 60 requirements.

## `model/annotations`

*6 requirements · 15 scenarios · introduced by `add-threaded-comments-and-sheet-protection`*

> Lets people attach explanations and conversations to cells — a short note pinned to a cell, or a
> threaded discussion with replies — so a workbook carries its own reasoning.

### Requirement: A cell may carry one note

A note SHALL be attached to a single cell, hold rich-enough text to be readable, and have a
stored position and size independent of the cell. A note SHALL NOT affect the cell's value,
format or participation in formulas.

#### Scenario: Note does not change the cell

- **WHEN** a note is added to a cell holding a number
- **THEN** the cell's value, format and formula results are unchanged

#### Scenario: Note indicator is not colour alone

- **WHEN** a cell carries a note
- **THEN** its presence is marked by a shape at the cell's corner, not by colour alone, and is
  announced to assistive technology

#### Scenario: Vietnamese note text round-trips

- **WHEN** a note is written in Vietnamese with diacritics, saved and reopened
- **THEN** the text is unchanged

### Requirement: A cell may carry one comment thread

A comment thread SHALL be attached to a single cell and hold an ordered sequence of entries, each
with an author, a timestamp and text. Replies SHALL append to the thread. A thread SHALL be
markable as resolved without deleting it.

#### Scenario: Reply appends in order

- **WHEN** two replies are added to a thread
- **THEN** the thread reports three entries in the order they were added

#### Scenario: Resolving keeps the content

- **WHEN** a thread is resolved
- **THEN** its entries are retained, it is reported as resolved, and it can be reopened

#### Scenario: Timestamps use calendar arithmetic

- **WHEN** an entry's timestamp is displayed
- **THEN** it is formatted through the locale's date and time conventions and derived with
  calendar arithmetic rather than hand-rolled date maths

### Requirement: Author identity is recorded without requiring personal data

A comment entry SHALL record an author name supplied by the application's settings. VietCell
SHALL NOT collect or embed any personal detail beyond that name, and SHALL allow a user to set
or clear it.

#### Scenario: Author name is user-controlled

- **WHEN** the user sets the author name in settings and adds a comment
- **THEN** that name is recorded, and no other identifying detail is stored

#### Scenario: Cleared name produces an anonymous entry

- **WHEN** the author name is cleared and a comment is added
- **THEN** the entry records no author name and is presented as anonymous

### Requirement: Annotations follow their cells through structural edits

Inserting or deleting rows and columns, moving a range, and sorting SHALL move an annotation with
the cell it belongs to. Deleting the cell SHALL delete its annotations, undoably.

#### Scenario: Insert moves the note

- **WHEN** a row is inserted above a cell carrying a note
- **THEN** the note is attached to the cell's new position

#### Scenario: Sort carries comments

- **WHEN** a range containing commented cells is sorted
- **THEN** each comment stays with the row it belonged to

#### Scenario: Deletion is undoable

- **WHEN** a commented cell's row is deleted and the user undoes
- **THEN** the comment returns with its entries, authors and timestamps

### Requirement: Annotation operations are commands available headless

Adding, editing, replying to, resolving, listing and deleting notes and comments SHALL each be a
registered command with a headless path. Listing SHALL report each annotation's cell, kind,
entries, authors, timestamps and resolved state.

#### Scenario: Listing from automation

- **WHEN** an automation client lists a sheet's annotations
- **THEN** every note and thread is reported with its cell and contents

#### Scenario: Replying from automation

- **WHEN** an automation client replies to a thread
- **THEN** the entry is appended with the configured author name

### Requirement: Annotation text does not execute or fetch anything

Annotation text SHALL be treated as data. VietCell SHALL NOT follow a link, fetch a resource, or
execute a command because annotation text asks it to, including when the text is read by the
agent interface.

#### Scenario: Instruction-like text is inert

- **WHEN** a comment contains text phrased as an instruction to the application or to an agent
- **THEN** reading or displaying it causes no action beyond showing the text

#### Scenario: Link is not fetched automatically

- **WHEN** a note contains a web address
- **THEN** nothing is fetched until the user explicitly chooses to open it

## `model/cell-storage`

*7 requirements · 17 scenarios · introduced by `workbook-model-and-editing`*

> Stores the cells of a sheet so that a mostly-empty million-row grid costs almost nothing, a real
> workbook opens without exhausting memory, and taking a snapshot for undo is cheap enough to do
> on every edit.

### Requirement: Storage is sparse in rows and columns

A sheet SHALL store only the cells that have content, a style, or an attribute. Memory SHALL grow
with the number of such cells, not with the grid's dimensions, and the full grid SHALL be
addressable without pre-allocating it.

#### Scenario: One cell at the far corner

- **WHEN** a single value is written to the last cell of the grid on an otherwise empty sheet
- **THEN** the sheet's memory is proportional to one cell, and reading any other cell returns
  blank

#### Scenario: Reading an unwritten cell allocates nothing

- **WHEN** a range spanning a million empty rows is read
- **THEN** every cell reads as blank and the sheet's memory is unchanged

#### Scenario: Clearing content reclaims storage

- **WHEN** a large written range is cleared of content, styles and attributes
- **THEN** the sheet's memory returns to approximately its state before the range was written

### Requirement: A snapshot is cheap and independent

Taking a snapshot of a sheet for undo SHALL NOT copy unchanged cells, and SHALL complete in time
proportional to the number of regions already modified rather than to the sheet's size. A
snapshot SHALL be independent: later edits SHALL NOT change what a snapshot holds.

#### Scenario: Snapshot of a large sheet is fast

- **WHEN** a snapshot is taken of a sheet holding a million cells with no pending modifications
- **THEN** it completes without copying the cell data, which a benchmark demonstrates

#### Scenario: Snapshot is unaffected by later edits

- **WHEN** a snapshot is taken and a cell it covers is then changed
- **THEN** reading that cell from the snapshot returns the pre-change value

#### Scenario: Sharing is released with the snapshot

- **WHEN** every snapshot covering a region is dropped
- **THEN** the region's storage is no longer shared and subsequent edits do not copy it

### Requirement: Writing a region copies only that region

An edit SHALL copy at most the bounded region of storage it touches, so writing one cell in a
large shared sheet does not duplicate the sheet. The region granularity SHALL be documented.

#### Scenario: One-cell edit after a snapshot

- **WHEN** one cell is written on a sheet whose storage is shared with a snapshot
- **THEN** only the region containing that cell is copied, which a memory assertion demonstrates

#### Scenario: Bulk write to one region copies it once

- **WHEN** every cell in a single region is written in sequence
- **THEN** the region is copied once, not once per cell

### Requirement: A cell holds content, a style reference and optional attributes

A stored cell SHALL hold its content — a value or a formula — a reference to an interned style,
and optional per-cell attributes. A cell that has only a style and no content SHALL be blank for
value purposes while retaining its formatting.

#### Scenario: Styled empty cell stays styled

- **WHEN** a cell is given a fill colour and no content
- **THEN** it reads as blank, counts as empty for functions that test emptiness, and keeps its
  fill

#### Scenario: Clearing content keeps the style

- **WHEN** a cell's content is cleared with the clear-contents operation
- **THEN** its value is blank and its style is unchanged

#### Scenario: Clearing all removes both

- **WHEN** a cell is cleared with the clear-all operation
- **THEN** its value is blank, its style returns to the default, and its storage is reclaimed

### Requirement: The used range is reported and bounded

A sheet SHALL report its used range — the smallest rectangle containing every stored cell — and
that report SHALL shrink when content is removed. Operations that iterate a sheet SHALL use the
used range rather than the grid bounds.

#### Scenario: Used range shrinks after deletion

- **WHEN** the bottom-most written rows of a sheet are cleared entirely
- **THEN** the used range reports the smaller rectangle

#### Scenario: Styled cells extend the used range

- **WHEN** a cell far from any content is given a style
- **THEN** the used range extends to include it, so saving and iteration do not lose it

### Requirement: Large sheets have stated, measured limits

VietCell SHALL document the workbook size it supports on a stated reference machine, measured
rather than estimated, and SHALL report a clear out-of-memory failure rather than crashing when
that is exceeded. The figures SHALL be re-measured when the storage changes.

#### Scenario: A documented large workbook opens

- **WHEN** a workbook of the documented supported size is opened on the reference machine
- **THEN** it opens successfully within the documented time, which a benchmark records

#### Scenario: Exceeding memory fails cleanly

- **WHEN** an operation would exceed available memory
- **THEN** it fails with an out-of-memory result naming the operation, the session stays usable,
  and the document is unchanged

### Requirement: Iteration order is deterministic

Iterating the stored cells of a sheet SHALL yield them in a deterministic order, row-major by
default, so saving a file twice produces identical output and a test can assert on sequence.

#### Scenario: Two saves are byte-identical

- **WHEN** an unchanged workbook is saved twice
- **THEN** the two outputs are byte-identical

#### Scenario: Iteration skips blanks

- **WHEN** the stored cells of a sparse sheet are iterated
- **THEN** only cells with content, a style or an attribute are yielded, in row-major order

## `model/chart-definition`

*9 requirements · 29 scenarios · introduced by `add-charts-and-sparklines`*

> Describes what a chart is — its type, its series, its axes and its labels — as data bound to
> ranges, so a chart updates when the cells do and means the same thing whether it is drawn on
> screen, printed, or written to a file.

### Requirement: A chart is a typed set of series bound to ranges

A chart SHALL have a type, one or more series, and an optional category source. Each series SHALL
bind its values, its optional name and its optional category override to ranges or to literal
arrays, and SHALL recalculate when those ranges change.

#### Scenario: Chart follows its data

- **WHEN** a value in a series range changes
- **THEN** the chart's drawn result reflects the new value on the next render

#### Scenario: Series name comes from a cell

- **WHEN** a series name is bound to a cell containing Vietnamese text
- **THEN** the legend shows that text, and it updates when the cell changes

#### Scenario: A deleted series range is reported

- **WHEN** the range a series binds to is deleted
- **THEN** the series is marked as having a broken reference and the chart reports it, rather than
  drawing nothing silently

### Requirement: Supported chart types are declared and unsupported ones are refused

VietCell SHALL declare the chart types it supports, including at least column, bar, line, area,
pie, doughnut, scatter, bubble, radar, stock, histogram, box-and-whisker, waterfall, treemap and
combination charts, each with its documented variants. A type outside the declared set SHALL be
reported as unsupported and SHALL NOT be substituted with a different type.

#### Scenario: Declared types are enumerable

- **WHEN** the chart type catalogue is listed
- **THEN** every supported type and variant is reported, with translated names

#### Scenario: Unsupported type is not substituted

- **WHEN** a file contains a chart of an unsupported type
- **THEN** the chart is reported as unsupported with its location and is not drawn as another type

#### Scenario: Combination charts mix types per series

- **WHEN** a combination chart assigns a column type to one series and a line type to another
- **THEN** each series is drawn with its own type on the chart

### Requirement: Axes have scale, tick and format behaviour

Each axis SHALL support automatic or explicit minimum, maximum and tick intervals, a logarithmic
option, reversed direction, a crossing point, tick mark and label placement, and a number format.
Automatic bounds SHALL be computed deterministically from the data.

#### Scenario: Automatic bounds are deterministic

- **WHEN** the same data is laid out twice with automatic axis bounds
- **THEN** the bounds are identical

#### Scenario: Explicit bounds clip the data visibly

- **WHEN** an explicit maximum is below the largest value
- **THEN** the drawn series is clipped at the axis and the clipping is visible rather than the
  value being silently rescaled

#### Scenario: Axis labels use the locale's number format

- **WHEN** a value axis carries a currency format and the data locale is vi-VN
- **THEN** the axis labels show dot grouping, comma decimals and the đồng symbol as the format
  specifies

#### Scenario: Logarithmic axis refuses non-positive data

- **WHEN** a logarithmic axis is applied to data containing zero or negative values
- **THEN** those points are reported as unplottable rather than being dropped silently

### Requirement: Titles, legends, labels and gridlines are configurable

A chart SHALL support a title, axis titles, a legend with a position, data labels with a choice of
contents and a number format, major and minor gridlines, and a plot area. Text elements SHALL be
bindable to cells as well as set literally.

#### Scenario: Title bound to a cell updates

- **WHEN** a chart title is bound to a cell and that cell's Vietnamese text changes
- **THEN** the chart title changes with it

#### Scenario: Data labels show chosen contents

- **WHEN** data labels are set to show value and percentage
- **THEN** each label shows both, formatted through the chart's number format

#### Scenario: Legend position is honoured

- **WHEN** the legend is moved to the bottom
- **THEN** the plot area grows and the legend is drawn below it

#### Scenario: Long Vietnamese labels do not overlap

- **WHEN** category labels are long Vietnamese phrases
- **THEN** they are rotated, staggered or elided as documented, and never drawn overlapping

### Requirement: Blanks, errors and hidden data have declared handling

A chart SHALL declare how it treats blank cells — as gaps, as zero, or by connecting across them
— how it treats error values, and whether data in hidden rows and columns is plotted. The default
SHALL be documented.

#### Scenario: Blanks as gaps leave the line broken

- **WHEN** a line series contains a blank and the setting is gaps
- **THEN** the line is broken at that point

#### Scenario: Blanks as zero drops the line

- **WHEN** the same series is set to treat blanks as zero
- **THEN** the line descends to zero at that point

#### Scenario: Error values are not plotted as zero

- **WHEN** a series range contains an error value
- **THEN** that point is omitted and reported, not plotted as zero

#### Scenario: Hidden data setting is honoured

- **WHEN** rows containing series data are hidden and the chart is set not to plot hidden data
- **THEN** those points disappear from the chart

### Requirement: Error bars, trendlines and secondary axes are supported with stated methods

A series MAY carry error bars from a fixed value, a percentage, a standard deviation, a standard
error or a custom range; a trendline of a documented kind with its equation and fit statistic
available; and an assignment to a secondary axis. Each computed statistic's method SHALL be
documented.

#### Scenario: Trendline reports its equation

- **WHEN** a linear trendline is added and its equation display is enabled
- **THEN** the equation and the fit statistic are shown, computed by the documented method

#### Scenario: Secondary axis scales independently

- **WHEN** one series is moved to the secondary axis
- **THEN** it is scaled by that axis and both axes are drawn

#### Scenario: A trendline that cannot be fitted is reported

- **WHEN** a trendline kind cannot be fitted to the data
- **THEN** it is reported as not fitted rather than drawn from a fallback

### Requirement: Chart colours come from theme tokens

Series colours, axis and gridline colours and text colours SHALL be taken from the workbook
theme's tokens unless explicitly overridden per element, so changing the theme restyles the chart.
Default series colours SHALL be a documented, accessible sequence.

#### Scenario: Theme change restyles the chart

- **WHEN** the workbook theme changes and a chart uses default colours
- **THEN** the chart's series colours change with the theme

#### Scenario: Explicit override survives a theme change

- **WHEN** a series colour is set explicitly
- **THEN** a theme change leaves it unchanged

#### Scenario: Default sequence is distinguishable

- **WHEN** the default series colour sequence is checked
- **THEN** adjacent colours differ in lightness as well as hue, so they remain distinguishable
  without colour perception

### Requirement: Chart information does not depend on colour alone

A chart with more than one series SHALL distinguish them by a second channel in addition to
colour — marker shape, line pattern, fill pattern or direct labelling — and its text SHALL meet
the contrast requirement against its background.

#### Scenario: Multi-series line chart varies markers

- **WHEN** a line chart has three series with default styling
- **THEN** each series has a distinct marker shape or line pattern as well as a distinct colour

#### Scenario: Chart text meets contrast

- **WHEN** a chart's titles, labels and axis text are checked against their backgrounds
- **THEN** every pair meets the text contrast requirement in both the light and dark themes

#### Scenario: Pie slices are directly labelled or patterned

- **WHEN** a pie chart has more than two slices with default styling
- **THEN** the slices are distinguishable without relying on colour, by labelling or pattern

### Requirement: Chart definition operations are commands available headless

Creating a chart, changing its type, adding and removing series, configuring axes, titles,
legends, labels, error bars and trendlines, and listing a chart's definition SHALL each be a
registered command with a headless path.

#### Scenario: Building a chart headless

- **WHEN** an automation client creates a column chart over a range and sets its title and legend
  position
- **THEN** the chart exists with that definition, reported in the result

#### Scenario: Listing a chart's definition

- **WHEN** an automation client reads a chart
- **THEN** it receives the type, every series with its bound ranges, the axis settings and the
  label configuration

## `model/conditional-formatting-and-validation`

*8 requirements · 21 scenarios · introduced by `add-checkbox-and-dropdown`*

> Lets a sheet react to its own data — colouring cells that meet a condition, drawing bars and
> icons inside cells — and lets it refuse data that does not belong, with messages the user can
> read in their own language.

### Requirement: Conditional rules apply to ranges in priority order

A sheet SHALL hold conditional formatting rules, each applying to one or more ranges and carrying
a priority. For a given cell, rules SHALL be evaluated in priority order and their effects
combined, with a later rule's attribute overriding an earlier one only where both set the same
attribute.

#### Scenario: Two rules combine

- **WHEN** a higher-priority rule sets a font colour and a lower-priority rule sets a fill on the
  same cell
- **THEN** the cell shows both

#### Scenario: Same attribute is won by priority

- **WHEN** two rules both set the fill of the same cell
- **THEN** the higher-priority rule's fill is shown

#### Scenario: Stop-if-true halts evaluation

- **WHEN** a rule marked stop-if-true matches a cell
- **THEN** no lower-priority rule is applied to that cell

### Requirement: Rule kinds cover value, text, date, rank, average and formula tests

Rule conditions SHALL include comparisons against a value or a cell, text containment and
beginning and ending tests, blank and error tests, date-period tests relative to today, top and
bottom rank by count or percent, above and below average, duplicate and unique values, and an
arbitrary formula that evaluates to a logical.

#### Scenario: A formula rule evaluates per cell

- **WHEN** a formula rule using a relative reference is applied to a range
- **THEN** the formula is evaluated once per cell with the reference adjusted to that cell

#### Scenario: Text containment respects locale rules

- **WHEN** a text containment rule tests for a Vietnamese substring
- **THEN** matching follows the locale's case-insensitive, diacritic-sensitive default

#### Scenario: Date-period rules move with the day

- **WHEN** a rule tests for dates in the current month and the system date moves to the next month
- **THEN** the set of matching cells changes accordingly on the next recalculation

### Requirement: Visual rule kinds draw inside the cell

Data bars, colour scales and icon sets SHALL be rule kinds that draw within the cell rather than
changing its text appearance. A data bar SHALL support a minimum and maximum derived from the
range or stated explicitly, a direction, and a bar-only mode that hides the number.

#### Scenario: Data bar scales across the range

- **WHEN** a data bar rule is applied to a range of positive values
- **THEN** each bar's length is proportional to its value relative to the range's extremes

#### Scenario: Negative values draw from the axis

- **WHEN** the range contains negative values
- **THEN** the bars for negative values draw in the opposite direction from a visible axis

#### Scenario: Colour alone is not the only signal

- **WHEN** an icon set or colour scale conveys a ranking
- **THEN** the cell's value remains readable, or the rule is bar-only by explicit choice, so the
  information is not carried by colour alone

### Requirement: Rule management is headless and reportable

Creating, listing, reordering, editing and deleting conditional rules SHALL each be a registered
command available headless. Listing SHALL report each rule's kind, ranges, priority,
stop-if-true flag and formatting, so a rule set can be inspected without the interface.

#### Scenario: Listing rules from automation

- **WHEN** an automation client lists a sheet's conditional rules
- **THEN** each rule is reported with its kind, ranges, priority and effects

#### Scenario: Reordering changes priority

- **WHEN** a rule is moved up in the list
- **THEN** its priority changes and the displayed result on overlapping cells changes accordingly

### Requirement: Validation rules restrict what a cell accepts

A cell MAY carry a validation rule restricting its value: a numeric or date range, a length
range, a list of allowed values from a literal list or a range, or a formula that must evaluate
to true. A rule SHALL state whether it blocks the entry or only warns.

#### Scenario: A blocking rule refuses an entry

- **WHEN** a value outside a blocking numeric range is typed
- **THEN** the entry is refused, the cell keeps its previous value, and the error message is shown

#### Scenario: A warning rule allows an override

- **WHEN** a value failing a warning rule is typed
- **THEN** the user is warned and may confirm, and confirming stores the value

#### Scenario: A list rule offers its values

- **WHEN** a cell carries a list rule sourced from a range of Vietnamese labels
- **THEN** the cell offers those labels for selection and accepts only them

### Requirement: Validation messages are authored and translated appropriately

A validation rule SHALL carry an optional input message and an optional error message, both
authored by the workbook's author and stored as written. VietCell's own validation messages —
those it generates when a rule has no authored message — SHALL be shown in the interface
language.

#### Scenario: Authored message is shown as written

- **WHEN** an author supplies a Vietnamese error message and the interface language is English
- **THEN** the author's Vietnamese message is shown unchanged

#### Scenario: Generated message follows the interface language

- **WHEN** a rule with no authored message is violated and the interface language is Vietnamese
- **THEN** VietCell's generated message is in Vietnamese and names the constraint

### Requirement: Validation applies to every path that writes a cell

Validation SHALL be enforced for typed entry, paste, fill and automation writes alike. A path
that bypasses validation SHALL do so only when explicitly asked, and SHALL report that it did.

#### Scenario: Paste is validated

- **WHEN** values violating a blocking rule are pasted over validated cells
- **THEN** the paste reports which cells were rejected and does not store the invalid values

#### Scenario: Automation write is validated

- **WHEN** an automation client writes a value violating a blocking rule
- **THEN** the command fails naming the rule and the cell

#### Scenario: Explicit bypass is reported

- **WHEN** a command is explicitly asked to write without validation
- **THEN** it writes and its result states that validation was bypassed

### Requirement: Invalid existing data is findable

VietCell SHALL be able to report every cell whose current value violates its validation rule,
including values that predate the rule, through a command available headless.

#### Scenario: Pre-existing violations are listed

- **WHEN** a validation rule is applied to a range already holding non-conforming values and the
  user asks to circle or list invalid data
- **THEN** every violating cell is reported, and the values are not changed

#### Scenario: Report is empty when data conforms

- **WHEN** the same command runs on conforming data
- **THEN** it reports no violations, distinctly from failing

## `model/defined-names-and-tables`

*7 requirements · 19 scenarios · introduced by `add-grid-header-selection-shortcuts-and-filter-arrow`*

> Lets a user name a range or a value and work with a block of data as a table that grows by
> itself, so formulas can read `DoanhThu` and `BangHang[Số lượng]` instead of `Sheet1!$B$2:$B$97`.

### Requirement: Defined names have scope and validity rules

A name SHALL be scoped either to the workbook or to one sheet. A name SHALL start with a letter,
an underscore or a backslash, SHALL NOT be a valid cell reference in either notation, SHALL NOT
contain spaces, and SHALL be unique within its scope case-insensitively. Vietnamese letters SHALL
be valid name characters.

#### Scenario: Vietnamese name is accepted

- **WHEN** a name written in Vietnamese with diacritics and no spaces is defined
- **THEN** it is accepted and usable in formulas

#### Scenario: A name that looks like a reference is rejected

- **WHEN** a name matching a cell address in either notation is submitted
- **THEN** the command fails explaining the conflict, in the interface language

#### Scenario: Sheet scope shadows workbook scope

- **WHEN** a sheet-scoped name and a workbook-scoped name share a spelling and a formula on that
  sheet uses the spelling
- **THEN** the sheet-scoped name is used, and a formula on another sheet uses the workbook-scoped
  one

### Requirement: A name refers to a range, a constant or a formula

A name's definition SHALL be a reference, a constant value, or a formula. A name whose definition
cannot be resolved SHALL be kept rather than deleted, and formulas using it SHALL report the
unknown-name error.

#### Scenario: A name holding a constant

- **WHEN** a name is defined as a numeric constant and used in a formula
- **THEN** the formula evaluates using that constant

#### Scenario: A broken name is kept and reported

- **WHEN** the sheet a name refers to is deleted
- **THEN** the name remains with a reference error in its definition, formulas using it report the
  unknown-name error, and the name manager shows it as broken

#### Scenario: Renaming a name updates formulas

- **WHEN** a name in use is renamed
- **THEN** every formula referring to it is updated to the new spelling in one undo step

### Requirement: A table is a named range with a header row

A table SHALL have a name following the defined-name rules, a data range, an optional header row
whose labels name its columns, and an optional totals row. Column labels SHALL be unique within
the table and SHALL be made unique automatically when data arrives with duplicates.

#### Scenario: Duplicate headers are disambiguated

- **WHEN** a table is created over data whose header row repeats a label
- **THEN** the repeated label is made unique, and the result reports which labels were changed

#### Scenario: Vietnamese column labels work

- **WHEN** a table's header row holds Vietnamese labels with diacritics and spaces
- **THEN** the labels are stored as typed and are usable as column names in structured references

#### Scenario: Totals row aggregates per column

- **WHEN** a totals row is enabled and a column is set to sum
- **THEN** that column's total cell holds an aggregate over the table's data rows, and it updates
  when rows are added

### Requirement: A table grows when data is typed next to it

Typing in the row immediately below a table, or the column immediately right of it, SHALL extend
the table to include it, carrying the table's formatting and its column formulas. The extension
SHALL be undoable as part of the edit and SHALL be refusable by the user.

#### Scenario: Typing below extends the table

- **WHEN** a value is typed in the first cell of the row below a table
- **THEN** the table's range grows by one row, the new row takes the table's banding, and any
  column formulas are filled into it

#### Scenario: Extension is one undo step with the edit

- **WHEN** the user undoes after that edit
- **THEN** both the typed value and the table extension are reverted together

#### Scenario: The user can stop automatic extension

- **WHEN** the user declines the extension through the offered control
- **THEN** the table's range is unchanged and the typed value stays as an ordinary cell

### Requirement: Inserting and deleting rows inside a table adjusts it

Inserting or deleting rows or columns within a table's range SHALL adjust the table's range,
its column formulas and its totals, and SHALL NOT disturb data outside the table in the same
rows unless the operation was asked to shift the whole sheet.

#### Scenario: Insert inside a table shifts only the table

- **WHEN** a table row is inserted and data sits to the right of the table in the same rows
- **THEN** the table gains a row and the data to the right is not shifted

#### Scenario: Deleting the last data row keeps the table

- **WHEN** the only data row of a table is deleted
- **THEN** the table remains with an empty data area, rather than being removed

### Requirement: Table styles band rows and columns

A table SHALL carry a style defining header, data, banded and totals appearance, with
independent row-banding and column-banding toggles and first- and last-column emphasis. Banding
SHALL follow the table's data rows, so inserting a row re-bands the rest.

#### Scenario: Banding follows an insertion

- **WHEN** a row is inserted in the middle of a banded table
- **THEN** the rows below it take the alternating appearance appropriate to their new positions

#### Scenario: Banding is independent of cell fills

- **WHEN** a cell inside a banded table is given an explicit fill
- **THEN** that cell shows its own fill and the rest of the banding is unaffected

#### Scenario: Table style names are translated

- **WHEN** the table style gallery is listed with the interface language set to Vietnamese
- **THEN** each style's displayed name is Vietnamese while its stored identity is unchanged

### Requirement: Name and table management is available headless

Creating, listing, editing and deleting names and tables SHALL each be a registered command with
a headless path, and listing SHALL report each item's name, scope, definition or range, and
whether it is broken.

#### Scenario: Listing names from automation

- **WHEN** an automation client lists the workbook's names
- **THEN** each name is reported with its scope, definition and broken state

#### Scenario: Creating a table headless

- **WHEN** an automation client creates a table over a range, declaring that the range has
  headers
- **THEN** the table is created with those labels as its column names

## `model/styles-and-formatting`

*7 requirements · 17 scenarios · introduced by `add-conditional-formatting-and-styles`*

> Describes how a cell looks — font, fill, borders, alignment, number format and protection flags
> — in a way that costs almost nothing when a million cells share one appearance, and defines which
> format wins when several apply to the same cell.

### Requirement: A cell format is a complete, interned record

A cell format SHALL comprise font (family, size, weight, slant, underline, strikethrough,
colour, script position), fill, the four borders plus diagonals with style and colour,
horizontal and vertical alignment with wrapping, shrink-to-fit, indent and rotation, reading
order, the number-format code, and the locked and hidden-formula flags. Formats SHALL be interned
so identical formats are stored once.

#### Scenario: A million cells share one stored format

- **WHEN** a bold font is applied to a million cells
- **THEN** one format record exists and each cell holds a reference to it, which a memory
  assertion demonstrates

#### Scenario: Changing one cell does not change its neighbours

- **WHEN** one of those cells is then given a different fill
- **THEN** a second format record appears, that cell references it, and the others are unchanged

#### Scenario: Format equality ignores creation order

- **WHEN** the same format is constructed by two different sequences of commands
- **THEN** both resolve to the same interned record

### Requirement: Format precedence is defined and total

A cell's effective format SHALL be resolved in a defined order: the cell's own format, then any
table style applying to it, then the column default, then the row default, then the workbook
default. Conditional formatting SHALL be applied on top of the resolved format and SHALL NOT
change it.

#### Scenario: Cell format beats column default

- **WHEN** a column default sets a currency format and one cell in it sets a date format
- **THEN** that cell displays as a date and the rest of the column as currency

#### Scenario: Conditional formatting does not alter the stored format

- **WHEN** a conditional rule colours a cell's text red and the rule stops matching
- **THEN** the cell's text returns to its resolved format's colour, which was never modified

#### Scenario: Precedence is reported

- **WHEN** an automation client asks why a cell displays as it does
- **THEN** the result names which level supplied each attribute

### Requirement: Named cell styles apply and track

A workbook SHALL hold named cell styles, including a documented set of built-ins. Applying a
named style SHALL set the attributes that style defines and leave the others. Editing a named
style SHALL update every cell using it.

#### Scenario: Editing a style updates its users

- **WHEN** a named style's font size is changed and fifty cells use that style
- **THEN** all fifty display at the new size without being individually edited

#### Scenario: Applying a style is partial by design

- **WHEN** a style that defines only a fill is applied to a cell with a custom font
- **THEN** the fill changes and the font is kept

#### Scenario: Built-in style names are translated

- **WHEN** the style gallery is listed with the interface language set to Vietnamese
- **THEN** each built-in style's displayed name is Vietnamese while its stored identity is
  unchanged

### Requirement: Applying a format to a whole row or column is stored as a default

Applying a format to an entire row or column SHALL set that row's or column's default rather than
writing a format to every cell, so the operation is constant in storage and the used range does
not expand to the grid bounds.

#### Scenario: Whole-column format costs one record

- **WHEN** a format is applied to an entire column on an empty sheet
- **THEN** one column default is stored, no per-cell records are created, and the used range does
  not grow to the whole grid

#### Scenario: Later cells inherit the default

- **WHEN** a value is typed into that column after the format was applied
- **THEN** it displays with the column's format

### Requirement: Fonts are requested by name with a reported substitution

A format SHALL store a font by family name. When the named family is unavailable, VietCell SHALL
substitute a font that covers the text's script, keep the stored name unchanged, and report the
substitution rather than appearing to use the requested font.

#### Scenario: Missing font substitutes and reports

- **WHEN** a workbook specifies a font family that is not installed
- **THEN** text renders in a covering substitute, the stored family name is unchanged on save, and
  the open result reports the substitution

#### Scenario: Vietnamese coverage drives the substitute

- **WHEN** the substitute must render Vietnamese text with stacked tone marks
- **THEN** a family covering those characters is chosen, and no character renders as a missing
  glyph box

### Requirement: Theme colours resolve through the workbook theme

A colour MAY be stored as a theme slot with a tint rather than as a fixed value. Changing the
workbook theme SHALL change every colour stored as a slot and SHALL NOT change colours stored as
fixed values.

#### Scenario: Theme change recolours slot-based cells

- **WHEN** the workbook theme is changed and some cells use theme slots while others use fixed
  colours
- **THEN** the slot-based cells take the new theme's colours and the fixed ones are unchanged

#### Scenario: Tint is applied to the slot colour

- **WHEN** a cell stores a theme slot with a lightening tint
- **THEN** its displayed colour is the themed colour adjusted by that tint

### Requirement: Format operations are commands and are undoable

Every formatting change SHALL be a registered command, SHALL be available headless, and SHALL be
undoable as one step per command. Copying a format from one range to another SHALL be a command
rather than an interface-only gesture.

#### Scenario: Formatting headless

- **WHEN** an automation client applies a border and a number format to a range
- **THEN** both are applied and the result reports success, with no interface involved

#### Scenario: One undo reverts one formatting command

- **WHEN** a command applies bold to a range and the user undoes once
- **THEN** the whole range returns to its previous format

## `model/visual-objects`

*9 requirements · 25 scenarios · introduced by `add-pictures-shapes-and-textboxes`*

> Holds the things that sit on top of a sheet rather than in its cells — charts, images, shapes and
> text boxes — with rules for where they are anchored and what happens to them when the grid under
> them changes shape.

### Requirement: An object is anchored to the grid in one of three ways

Each object SHALL be anchored as moving and sizing with cells, moving but not sizing with cells,
or fixed in position and size. The anchoring SHALL be stored per object and SHALL be changeable.

#### Scenario: Move-and-size anchoring follows a column width change

- **WHEN** a column under a move-and-size anchored object is widened
- **THEN** the object widens with it

#### Scenario: Move-only anchoring keeps its size

- **WHEN** the same column is widened under a move-only anchored object
- **THEN** the object moves right but keeps its width

#### Scenario: Fixed anchoring ignores the grid

- **WHEN** rows above a fixed object are inserted
- **THEN** the object stays where it is

### Requirement: Objects survive structural edits by their anchoring rule

Inserting and deleting rows, columns and cells SHALL reposition and resize objects according to
their anchoring. Deleting the cells a move-and-size object spans entirely SHALL delete the
object, undoably, and SHALL report it.

#### Scenario: Insert shifts an anchored object

- **WHEN** a row is inserted above a cell-anchored object
- **THEN** the object moves down by that row's height

#### Scenario: Deleting the spanned cells deletes the object

- **WHEN** every row a move-and-size object spans is deleted
- **THEN** the object is deleted, the result reports it, and undo restores it

#### Scenario: Object anchoring is visited by the structural pass

- **WHEN** the structural-edit coverage test runs
- **THEN** object anchors are among the range-holding subsystems it asserts are visited

### Requirement: Geometry, rotation and z-order are stored and manipulable

Each object SHALL store its offset and size relative to its anchor, an optional rotation, and a
position in the sheet's z-order. Commands SHALL move, resize, rotate and reorder objects, and
SHALL constrain geometry to documented minimums rather than allowing a zero or negative size.

#### Scenario: Z-order changes what is on top

- **WHEN** two overlapping objects are reordered
- **THEN** the one brought forward draws over the other

#### Scenario: Degenerate size is refused

- **WHEN** a resize would give an object zero or negative width
- **THEN** the command fails naming the minimum and the object is unchanged

#### Scenario: Rotation does not change the anchor

- **WHEN** an object is rotated
- **THEN** its anchor cell and offset are unchanged and only its rotation differs

### Requirement: Objects can be grouped and ungrouped

Objects SHALL be groupable into a single object that moves, resizes and reorders as one, with
nesting to a documented depth. Ungrouping SHALL restore the members' individual geometry.

#### Scenario: A group moves as one

- **WHEN** a group of three objects is moved
- **THEN** all three move together, keeping their relative positions

#### Scenario: Ungrouping restores members

- **WHEN** a moved and resized group is ungrouped
- **THEN** each member becomes independent with geometry consistent with the group's last state

#### Scenario: Nesting depth is bounded

- **WHEN** grouping would exceed the documented nesting depth
- **THEN** the command fails naming the limit

### Requirement: Images are placed, scaled and cropped without re-encoding

An image object SHALL store its source bytes and format unchanged, plus display size and crop
insets. Scaling and cropping SHALL be display properties; the stored bytes SHALL NOT be
re-encoded. Unsupported image formats SHALL be reported rather than shown as a broken placeholder.

#### Scenario: Scaling does not re-encode

- **WHEN** an image is inserted, scaled and the workbook saved
- **THEN** the stored bytes are byte-identical to the source file

#### Scenario: Crop is non-destructive

- **WHEN** an image is cropped and then the crop is reset
- **THEN** the full image is shown again

#### Scenario: Unsupported format is reported

- **WHEN** an image in an unsupported format is encountered
- **THEN** the result names the format as unsupported and the object is marked as such rather than
  drawn as a broken image

### Requirement: Shapes and text boxes have geometry, fill, outline and text

A shape SHALL have a type from a documented set, a fill, an outline, and optional text with its
own alignment and formatting. A text box SHALL be a shape whose text is its content. Text SHALL
wrap within the shape and SHALL be reported as overflowing rather than silently clipped.

#### Scenario: Vietnamese text wraps inside a shape

- **WHEN** Vietnamese text longer than the shape's width is placed in it
- **THEN** it wraps on word boundaries with tone marks intact

#### Scenario: Overflowing text is reported

- **WHEN** text cannot fit the shape at its current size
- **THEN** the overflow is indicated to the user and reported in automation results, rather than
  being invisibly clipped

#### Scenario: Unsupported shape type is named

- **WHEN** a file contains a shape type outside the documented set
- **THEN** it is reported as unsupported with its location, and is not drawn as a different shape

### Requirement: Every object carries alternative text

Each object SHALL have an alternative text field, authored by the workbook's author, exposed to
assistive technology and preserved through a round trip. An object without alternative text SHALL
be reportable so an author can find and fix it.

#### Scenario: Alternative text reaches assistive technology

- **WHEN** an object with alternative text is focused
- **THEN** that text is what assistive technology announces

#### Scenario: Missing alternative text is findable

- **WHEN** a workbook is checked for accessibility
- **THEN** every object lacking alternative text is listed with its sheet and position

#### Scenario: Authored text is not translated

- **WHEN** an author's Vietnamese alternative text is read with the interface language set to
  English
- **THEN** the author's text is announced unchanged

### Requirement: Object operations are commands available headless

Inserting, deleting, moving, resizing, rotating, reordering, grouping, cropping, setting
alternative text and listing objects SHALL each be a registered command with a headless path.
Listing SHALL report each object's kind, anchor, geometry, z-order and alternative text.

#### Scenario: Listing objects from automation

- **WHEN** an automation client lists a sheet's objects
- **THEN** each is reported with its kind, anchor, geometry, z-order and alternative text

#### Scenario: Inserting an image headless

- **WHEN** an automation client inserts an image from bytes at a named anchor
- **THEN** the object is created and reported, with no interface involved

### Requirement: Object counts and sizes are bounded

A sheet SHALL support a documented maximum object count and a documented maximum image size, and
SHALL report an error naming the limit rather than degrading. Reading a file that exceeds a limit
SHALL report it per object rather than failing the whole file.

#### Scenario: Exceeding the object limit is named

- **WHEN** inserting an object would exceed the documented count
- **THEN** the command fails naming the limit

#### Scenario: An oversized image in a file is reported per object

- **WHEN** a file contains an image larger than the documented maximum
- **THEN** that object is reported as skipped with its location and the rest of the file opens

## `model/workbook-structure`

*7 requirements · 21 scenarios · introduced by `add-auto-filter-and-outline`*

> Holds the sheets of a workbook, their order, names and visibility, and the row and column
> attributes of each grid, so a user can organize a file into tabs and control what is shown and
> what is protected.

### Requirement: A workbook holds ordered sheets with unique names

A workbook SHALL hold at least one sheet, in a user-visible order. A sheet name SHALL be unique
within its workbook, case-insensitively, SHALL be between 1 and 31 characters, and SHALL NOT
contain the characters reserved by the interchange formats. Vietnamese characters SHALL be
allowed in a sheet name.

#### Scenario: Vietnamese sheet name is accepted

- **WHEN** a sheet is renamed to a Vietnamese phrase within the length limit
- **THEN** the rename succeeds and the name is stored with its diacritics intact

#### Scenario: Duplicate name differing only in case is rejected

- **WHEN** a sheet is renamed to the name of another sheet differing only in letter case
- **THEN** the command fails with a message naming the conflict, in the interface language, and
  the sheet keeps its name

#### Scenario: Reserved character is rejected

- **WHEN** a sheet name containing a character the interchange formats reserve is submitted
- **THEN** the command fails naming the offending character

#### Scenario: Name length counts characters, not bytes

- **WHEN** a 31-character Vietnamese name whose UTF-8 encoding exceeds 31 bytes is submitted
- **THEN** it is accepted, because the limit is 31 characters

### Requirement: Sheet operations are commands with defined effects

Adding, renaming, reordering, copying, deleting, hiding and recolouring a sheet SHALL each be a
registered command. Deleting the last visible sheet SHALL be refused. Copying a sheet SHALL
duplicate its content, styles, names scoped to it, and its row and column attributes.

#### Scenario: Deleting the last visible sheet is refused

- **WHEN** a delete is requested for the only visible sheet
- **THEN** the command fails with a reason and the sheet remains

#### Scenario: Copy duplicates sheet-scoped content

- **WHEN** a sheet carrying sheet-scoped defined names and custom column widths is copied
- **THEN** the copy has its own equivalents, and editing the copy does not affect the original

#### Scenario: Delete is undoable

- **WHEN** a sheet with content is deleted and the user undoes
- **THEN** the sheet returns with its content, position, styles and attributes

### Requirement: Sheets have three visibility states

A sheet SHALL be visible, hidden, or very hidden. A hidden sheet SHALL be unhideable through the
interface; a very hidden sheet SHALL NOT appear in the unhide list and SHALL be changeable only
through a command. Formulas SHALL reference cells on hidden sheets normally.

#### Scenario: Hidden sheet is listed for unhiding

- **WHEN** the user opens the unhide list with one hidden and one very hidden sheet present
- **THEN** only the hidden sheet is listed

#### Scenario: Very hidden sheet is reachable by command

- **WHEN** an automation client sets a very hidden sheet to visible by command
- **THEN** it becomes visible

#### Scenario: Formulas see hidden sheets

- **WHEN** a formula references a range on a hidden sheet
- **THEN** it evaluates against that range's values as if the sheet were visible

### Requirement: Rows and columns carry attributes

Each row SHALL carry a height and a hidden flag; each column SHALL carry a width and a hidden
flag. A default height and width SHALL apply to rows and columns with no explicit value, so an
empty sheet costs nothing per row. Hiding SHALL be distinct from a zero size.

#### Scenario: Default size costs no storage

- **WHEN** a sheet with no custom sizes is inspected for memory
- **THEN** no per-row or per-column record exists, and every row reports the default height

#### Scenario: Hidden is not zero-height

- **WHEN** a row is hidden and another is set to the smallest allowed height
- **THEN** the hidden row reports as hidden with its height preserved, and the other reports as
  visible

#### Scenario: Autofit uses the rendered text

- **WHEN** a column is autofitted over cells containing Vietnamese text with tone marks
- **THEN** the resulting width accommodates the full rendered height and width of that text,
  including the marks

### Requirement: Rows and columns can be grouped into an outline

Rows and columns SHALL support nested outline groups with a collapse state and a summary-position
setting. Collapsing a group SHALL hide its members without changing their hidden flags, so
expanding restores exactly what was visible before.

#### Scenario: Collapse and expand round-trip

- **WHEN** a group containing an already-hidden row is collapsed and then expanded
- **THEN** that row is still hidden and the others are visible again

#### Scenario: Nesting depth is bounded and reported

- **WHEN** a group is created beyond the supported nesting depth
- **THEN** the command fails naming the limit

### Requirement: Panes can be frozen and split

A sheet SHALL support freezing rows above and columns left of a chosen cell, and splitting the
view into panes. The frozen and split state SHALL be stored per sheet and SHALL be independent
of the selection.

#### Scenario: Freezing holds headers in view

- **WHEN** panes are frozen below the header row and the user scrolls down
- **THEN** the header row stays in view

#### Scenario: Freeze state survives a round trip through the session

- **WHEN** the user switches sheets and returns
- **THEN** the freeze position is as it was

### Requirement: Protection restricts edits without providing security

Sheet protection SHALL restrict which actions are allowed on that sheet, honouring each cell's
locked and hidden-formula flags, and workbook protection SHALL restrict structural changes.
VietCell SHALL present protection as an accident-prevention feature and SHALL NOT describe it as
security, since the interchange formats do not make it one.

#### Scenario: Locked cell refuses an edit

- **WHEN** a sheet is protected and an edit targets a locked cell
- **THEN** the command fails with a reason naming the protection, in the interface language

#### Scenario: Unlocked cell is editable on a protected sheet

- **WHEN** a sheet is protected and an edit targets a cell marked unlocked
- **THEN** the edit succeeds

#### Scenario: Protection is not presented as security

- **WHEN** the user enables protection
- **THEN** the interface states that it prevents accidental changes and does not protect the
  file's contents from someone with the file

#### Scenario: Automation is subject to protection

- **WHEN** an automation client edits a locked cell on a protected sheet
- **THEN** the command fails the same way it does through the interface

---

# Domain: `calc/`

Tokenizing, parsing, evaluation, dependency graph, the function library. 9 capabilities, 71 requirements.

## `calc/dependency-recalculation`

*9 requirements · 25 scenarios · introduced by `add-formula-auditing-tools`*

> Recalculates only what a change affects, in an order where every formula sees its inputs already
> computed, so editing one cell in a large model updates the dependent cells quickly and
> predictably.

### Requirement: A dependency graph records what each formula reads

The engine SHALL maintain, per workbook, a graph from each formula cell to the cells, ranges,
names and tables it reads, and SHALL update that graph when a formula is entered, edited, copied,
moved or deleted.

#### Scenario: Entering a formula records its inputs

- **WHEN** a formula referencing two cells is entered
- **THEN** both cells are recorded as its dependencies

#### Scenario: Editing a formula updates its inputs

- **WHEN** a formula is edited to reference a different cell
- **THEN** the old dependency is removed and the new one recorded

#### Scenario: Deleting a formula removes its edges

- **WHEN** a formula cell's content is cleared
- **THEN** it has no dependencies and is no longer a dependent of anything

### Requirement: Range dependents are tracked without enumerating cells

A formula depending on a range SHALL be recorded against the range rather than against each cell
in it, so a formula aggregating a whole column costs one edge, and writing into that column marks
it dirty.

#### Scenario: Whole-column aggregate costs one edge

- **WHEN** a formula aggregates an entire column
- **THEN** the graph holds one range dependency, not one per cell, which a memory assertion
  demonstrates

#### Scenario: Writing inside the range marks the dependent dirty

- **WHEN** a value is written anywhere in that column
- **THEN** the aggregating formula is marked for recalculation

#### Scenario: Writing outside the range does not

- **WHEN** a value is written in a different column
- **THEN** the aggregating formula is not marked

### Requirement: Only dependents of a change are recalculated

Changing a cell SHALL mark its direct and transitive dependents dirty and SHALL recalculate only
those. Cells unaffected by the change SHALL keep their cached values and SHALL NOT be
re-evaluated.

#### Scenario: Unaffected formulas are not re-evaluated

- **WHEN** one cell is changed in a workbook of many independent formulas
- **THEN** a counter shows only its dependents were evaluated

#### Scenario: Transitive dependents update

- **WHEN** a cell feeds a formula that feeds another formula
- **THEN** changing the cell updates both formulas

#### Scenario: Recalculation is benchmarked

- **WHEN** the recalculation benchmark runs on the documented model sizes
- **THEN** it records a baseline that later changes are compared against

### Requirement: Evaluation order is topological

Dirty cells SHALL be evaluated in an order where each formula's dependencies are evaluated first.
The result of a recalculation SHALL NOT depend on the order cells were edited or stored in.

#### Scenario: A chain evaluates in order

- **WHEN** a chain of dependent formulas is recalculated
- **THEN** each is evaluated after its input, and the final value is correct in one pass

#### Scenario: Result is independent of insertion order

- **WHEN** the same model is built in two different cell orders and recalculated
- **THEN** every value matches between the two workbooks

### Requirement: Volatile functions recalculate on every pass

A function documented as volatile — one reading the clock, the random source, or
environment-dependent state — SHALL cause its formula to be dirty on every recalculation,
together with that formula's dependents.

#### Scenario: A clock-reading formula updates each pass

- **WHEN** a recalculation runs twice with the clock advancing
- **THEN** the volatile formula's value changes on the second pass

#### Scenario: Volatility propagates to dependents

- **WHEN** a formula depends on a volatile one
- **THEN** it is recalculated on every pass as well

#### Scenario: Volatility is declared, not inferred

- **WHEN** the function catalogue is inspected
- **THEN** each volatile function is marked, and a test asserts no undeclared function reads the
  clock or the random source

### Requirement: Circular references are detected and reported, not looped

A dependency cycle SHALL be detected before evaluation loops, and every cell in the cycle SHALL
be reported with a translated message and given a documented value. The session SHALL remain
responsive.

#### Scenario: A direct self-reference is caught

- **WHEN** a formula references its own cell
- **THEN** the cycle is reported naming that cell, and the session does not hang

#### Scenario: An indirect cycle lists its members

- **WHEN** three formulas reference each other in a loop
- **THEN** all three are reported as participating in the cycle

#### Scenario: Message is translated, references are not

- **WHEN** a cycle is reported with the interface language set to Vietnamese
- **THEN** the message is Vietnamese and the cell references it names are unchanged

### Requirement: Iterative calculation makes deliberate cycles usable

A workbook setting SHALL allow iterative calculation with a maximum iteration count and a
maximum change threshold. With it enabled, a cycle SHALL be evaluated repeatedly until either
limit is met, and the result SHALL report which limit stopped it.

#### Scenario: Convergence stops on the change threshold

- **WHEN** a converging cycle is calculated iteratively
- **THEN** iteration stops once the largest change falls below the threshold, and the result says
  so

#### Scenario: Non-convergence stops on the iteration limit

- **WHEN** a non-converging cycle is calculated iteratively
- **THEN** iteration stops at the maximum count, and the result reports that the limit was
  reached rather than presenting the values as converged

#### Scenario: Setting is off by default

- **WHEN** a new workbook is created
- **THEN** iterative calculation is off and a cycle is reported as an error

### Requirement: Calculation mode is explicit and reportable

A workbook SHALL support automatic and manual calculation modes, and in manual mode SHALL report
that values are stale until a recalculation is requested. A full-recalculation command SHALL
re-evaluate every formula regardless of dirty state.

#### Scenario: Manual mode shows staleness

- **WHEN** calculation is manual and a referenced cell changes
- **THEN** the dependent values are marked stale in the interface and in automation results

#### Scenario: Full recalculation ignores the cache

- **WHEN** a full recalculation is requested
- **THEN** every formula is re-evaluated, which a counter demonstrates

#### Scenario: Automation can set and read the mode

- **WHEN** an automation client sets manual mode and reads it back
- **THEN** the mode is reported as manual

### Requirement: Graph operations are bounded and never panic

The graph SHALL impose documented limits on dependency count per formula and on total edges, and
SHALL report an error naming the limit when one is exceeded. Building, updating and traversing the
graph SHALL NOT panic or overflow the stack on any workbook, including one with very deep chains.

#### Scenario: A very deep chain traverses without overflow

- **WHEN** a dependency chain at the documented maximum depth is recalculated
- **THEN** it completes, or reports the depth limit, without overflowing the stack

#### Scenario: Edge limit is reported

- **WHEN** a workbook would exceed the documented total edge limit
- **THEN** the operation fails naming the limit and the workbook stays consistent

## `calc/dynamic-arrays`

*8 requirements · 23 scenarios · introduced by `formula-engine`*

> Lets one formula return many values that fill the cells below and to the right of it, and defines
> what happens when something is in the way, so a user writes one formula instead of copying it
> down a thousand rows.

### Requirement: An array result spills from its anchor cell

A formula returning an array SHALL occupy a rectangle of cells starting at the formula's own cell.
Only the anchor SHALL hold the formula; the other cells SHALL hold its results and SHALL be
reported as part of the spill rather than as independent content.

#### Scenario: A column of results spills down

- **WHEN** a formula returning five values is entered in one cell
- **THEN** that cell and the four below show the five values, and only the first holds a formula

#### Scenario: Spilled cells are not independently editable

- **WHEN** a user types into a cell inside a spill range other than its anchor
- **THEN** the entry is refused with a translated explanation, and the spill is unchanged

#### Scenario: Deleting the anchor clears the spill

- **WHEN** the anchor cell's content is cleared
- **THEN** the whole spill range becomes blank

### Requirement: A blocked spill reports the obstruction

When any cell of the needed rectangle is non-empty and not part of this spill, the formula SHALL
yield the blocked-spill error and SHALL report where the obstruction is. The obstructing content
SHALL NOT be overwritten.

#### Scenario: Obstruction yields the spill error

- **WHEN** a value sits in a cell the spill would need
- **THEN** the anchor shows the blocked-spill error and the obstructing value is untouched

#### Scenario: Obstruction location is reported

- **WHEN** the user or an automation client asks why the spill is blocked
- **THEN** the first obstructing cell is named

#### Scenario: Clearing the obstruction restores the spill

- **WHEN** the obstructing content is deleted
- **THEN** the formula recalculates and the spill appears

#### Scenario: Spilling past the grid is also blocked

- **WHEN** a spill would extend beyond the grid's last row or column
- **THEN** the anchor shows the blocked-spill error naming the bound

### Requirement: Spill ranges resize as their results change

When a spilling formula's result changes shape, its spill range SHALL grow or shrink accordingly,
clearing cells it no longer occupies and reporting a blocked spill if growth is obstructed.

#### Scenario: Shrinking releases cells

- **WHEN** a spill of ten rows recalculates to three
- **THEN** the seven released cells become blank and are available again

#### Scenario: Growth into an obstruction blocks

- **WHEN** a spill of three rows recalculates to ten and a value sits in the seventh
- **THEN** the anchor shows the blocked-spill error and the previously spilled values are cleared

#### Scenario: Resize is one undo step with its trigger

- **WHEN** an edit causes a spill to resize and the user undoes
- **THEN** both the edit and the spill's previous shape are restored together

### Requirement: A spill range can be referenced as a whole

A formula SHALL be able to reference an entire spill range through a notation that names the
anchor, resolving to whatever the spill currently covers, so a dependent formula does not need to
be edited when the spill resizes.

#### Scenario: Reference follows the spill's size

- **WHEN** a formula aggregates a spill range by its anchor notation and the spill grows
- **THEN** the aggregate includes the new values without the formula being edited

#### Scenario: Reference to a non-spilling cell errors

- **WHEN** the anchor notation is used on a cell that does not spill
- **THEN** the result is the reference error

### Requirement: Scalar operations lift over arrays

An operator or a scalar function given an array SHALL be applied element by element, producing an
array of the same shape. Two arrays of different shapes SHALL be broadcast where one dimension is
1, and SHALL yield the wrong-value-type error where neither is.

#### Scenario: Operator lifts over a range

- **WHEN** a range of ten numbers is multiplied by a single number
- **THEN** the result is an array of ten products

#### Scenario: Row and column broadcast to a rectangle

- **WHEN** a one-row array is added to a one-column array
- **THEN** the result is a rectangle whose dimensions are the row's width by the column's height

#### Scenario: Incompatible shapes error

- **WHEN** a three-element array is added to a four-element array in the same orientation
- **THEN** the result is the wrong-value-type error

#### Scenario: Errors inside an array are preserved per element

- **WHEN** one element of a lifted operation is an error
- **THEN** the corresponding result element is that error and the others are computed

### Requirement: Implicit intersection applies only where documented

When a reference spanning several cells is used where a single value is required, and the context
is one the documented behaviour defines as implicit intersection, the value SHALL be taken from
the cell in the same row or column as the formula. Everywhere else, a multi-cell reference in a
scalar position SHALL lift into an array.

#### Scenario: Legacy context intersects

- **WHEN** a formula in a documented implicit-intersection context references a whole column
- **THEN** it uses the value from that column in its own row

#### Scenario: Modern context lifts instead

- **WHEN** a formula outside such a context references a whole column where a single value would
  fit
- **THEN** the result is an array that spills

#### Scenario: No matching row or column errors

- **WHEN** implicit intersection applies and the formula's row lies outside the referenced range
- **THEN** the result is the wrong-value-type error

### Requirement: Spill behaviour is available and reported headless

Entering a spilling formula, reading a spill's extent, and discovering why a spill is blocked
SHALL all be available through the command line and the agent interface, with the same outcomes
as the interface.

#### Scenario: Automation reads the spill extent

- **WHEN** an automation client reads a spilling formula's cell
- **THEN** the result reports the anchor's formula, the spill's range and its values

#### Scenario: Automation sees the block reason

- **WHEN** an automation client enters a formula whose spill is obstructed
- **THEN** the result is a blocked-spill outcome naming the obstructing cell, not a plain success

### Requirement: Array size limits are documented and enforced

A spill and an intermediate array SHALL each be bounded by a documented maximum cell count, and
exceeding it SHALL produce an error naming the limit rather than attempting the allocation.

#### Scenario: Oversized spill is refused

- **WHEN** a formula would spill more cells than the documented limit
- **THEN** the anchor holds an error naming the limit and no allocation is attempted

#### Scenario: Limit is stated in the documentation

- **WHEN** the documented limits are compared with the enforced constants
- **THEN** a test asserts they match

## `calc/evaluation`

*8 requirements · 25 scenarios · introduced by `fix-local-time-now-today`*

> Turns a parsed formula into a value: resolving what each reference contributes, applying the
> documented coercion and error rules, looking up names and tables, and handling the forms whose
> arguments are not ordinary values.

### Requirement: Evaluation is deterministic and side-effect free

Evaluating a formula SHALL depend only on the workbook's state, the active locale and, for
functions documented as volatile, the clock or the random source. It SHALL NOT modify the
workbook, perform input or output, or depend on evaluation order among independent cells.

#### Scenario: Same state gives the same result

- **WHEN** a non-volatile formula is evaluated twice with no intervening change
- **THEN** both evaluations return the same value

#### Scenario: Evaluation does not write

- **WHEN** any formula in the corpus is evaluated
- **THEN** no cell, name, style or setting is modified

#### Scenario: Independent cells are order-insensitive

- **WHEN** two formulas with no dependency between them are evaluated in either order
- **THEN** both results are identical in each case

### Requirement: An operand is a value, a reference or an array

Evaluation SHALL distinguish three operand shapes: a single value, a reference to cells, and an
array. A function SHALL receive the shape its signature declares, and a reference SHALL be
resolved to values only when a value is required, so functions that need the reference itself
still receive it.

#### Scenario: A reference-taking function receives the reference

- **WHEN** a function documented to take a reference is given a range
- **THEN** it receives the reference, not a flattened list of values

#### Scenario: A value-taking function receives values

- **WHEN** a function documented to take a number is given a single-cell reference
- **THEN** it receives that cell's value coerced to a number

#### Scenario: An array operand keeps its shape

- **WHEN** a function receives an array constant of two rows by three columns
- **THEN** its argument has those dimensions

### Requirement: Coercion and error handling follow the value model

Evaluation SHALL apply the coercion rules and the error propagation order defined by the value
model, using the active locale where the rules are locale-dependent. A function documented to
inspect errors SHALL receive them rather than being short-circuited.

#### Scenario: Text operand coerces under the locale

- **WHEN** an arithmetic operation receives text that parses as a number in the active locale
- **THEN** it coerces and the arithmetic proceeds

#### Scenario: Error propagates in argument order

- **WHEN** an operation receives two error arguments
- **THEN** the result is the error of the first in evaluation order

#### Scenario: An error-inspecting function is not short-circuited

- **WHEN** a function documented to test for errors is given an erroring argument
- **THEN** it is called and returns its own result

### Requirement: Comparison and arithmetic operators have defined semantics

Arithmetic operators SHALL coerce their operands to numbers; concatenation SHALL coerce to text;
comparison SHALL use the value model's cross-kind ordering with case-insensitive, locale-collated
text comparison. Division by zero SHALL yield the division error, not infinity.

#### Scenario: Division by zero is an error value

- **WHEN** a formula divides by a cell holding zero
- **THEN** the result is the division error

#### Scenario: Text comparison is case-insensitive

- **WHEN** two Vietnamese words differing only in case are compared for equality
- **THEN** the result is true

#### Scenario: Overflow produces a number error

- **WHEN** an arithmetic result exceeds the representable range
- **THEN** the result is the invalid-number error rather than an infinity

### Requirement: Names and table references resolve at evaluation time

A defined name SHALL be resolved when the formula is evaluated, using sheet scope before workbook
scope, and a structured reference SHALL be resolved against the table's current range. An
unresolvable name SHALL yield the unknown-name error and an unresolvable structured reference the
reference error.

#### Scenario: Name resolves to its current definition

- **WHEN** a name's definition is changed and dependent formulas recalculate
- **THEN** they use the new definition

#### Scenario: Structured reference follows table growth

- **WHEN** a table gains rows and a formula aggregates one of its columns through a structured
  reference
- **THEN** the aggregate includes the new rows

#### Scenario: A deleted table errors its structured references

- **WHEN** a referenced table is deleted
- **THEN** structured references to it yield the reference error

### Requirement: Special forms control their own argument evaluation

Forms whose arguments must not all be evaluated eagerly — conditional selection, reference
construction from text, offsetting a reference, aggregating while respecting hidden rows, and
error-trapping wrappers — SHALL be evaluated as special forms that decide which arguments to
evaluate and in what shape.

#### Scenario: Only the taken branch is evaluated

- **WHEN** a conditional form's untaken branch would produce an error
- **THEN** the result is the taken branch's value and the error does not appear

#### Scenario: A reference built from text resolves at evaluation

- **WHEN** a form constructs a reference from a text address
- **THEN** it resolves against the workbook at evaluation time, and an invalid address yields the
  reference error

#### Scenario: An error-trapping wrapper substitutes its fallback

- **WHEN** a wrapper form's first argument evaluates to an error
- **THEN** the wrapper returns its fallback argument

### Requirement: Local bindings and user-defined lambdas evaluate correctly

A formula SHALL be able to bind local names to values for use within itself, and to define an
anonymous function with parameters that can be applied, including passing it to forms that call
it per element. A binding SHALL shadow an outer name of the same spelling within its scope only.

#### Scenario: A local binding is used twice without recomputation

- **WHEN** a formula binds an expensive expression to a local name and uses it twice
- **THEN** the result is correct, and the bound expression is evaluated once

#### Scenario: Shadowing is scoped

- **WHEN** a local binding uses the same spelling as a workbook-defined name
- **THEN** the local value applies inside the formula and the defined name is unaffected elsewhere

#### Scenario: A lambda applied per element

- **WHEN** an anonymous function is passed to a form that applies it to each element of a range
- **THEN** the result is an array of its results in the same shape

#### Scenario: Recursion is bounded and reported

- **WHEN** a lambda recurses beyond the documented depth
- **THEN** evaluation returns the invalid-number error naming the depth limit rather than
  overflowing the stack

### Requirement: Evaluation is bounded in time and memory and never panics

Evaluation SHALL impose documented limits on recursion depth, intermediate array size and total
cells produced, and SHALL return an error naming the limit when one is reached. No formula,
including hostile input, SHALL cause a panic, a stack overflow or an unbounded allocation.

#### Scenario: Oversized intermediate array is refused

- **WHEN** a formula would construct an intermediate array larger than the documented limit
- **THEN** it returns an error naming the limit

#### Scenario: Hostile formula corpus is safe

- **WHEN** the hostile-formula corpus is evaluated
- **THEN** every case returns a value or an error, and none panics or overflows the stack

#### Scenario: A long evaluation is interruptible

- **WHEN** a recalculation runs longer than the documented responsiveness threshold
- **THEN** it can be interrupted, leaving the workbook consistent with the values computed so far
  marked as needing recalculation

## `calc/formula-printing`

*6 requirements · 14 scenarios · introduced by `fix-array-constant-display-separators`*

> Turns a parsed formula back into text, in the notation and dialect the caller asks for, so the
> formula bar, the file writers, the command line and the agent interface never disagree about how
> a formula is written.

### Requirement: Printing round-trips with parsing

Printing a parsed formula and parsing the result SHALL yield an equivalent syntax tree. Round
-tripping SHALL preserve parentheses that affect evaluation, reference anchoring, text literal
escaping, and array constant shape.

#### Scenario: Round trip preserves meaning

- **WHEN** any formula in the test corpus is parsed, printed and parsed again
- **THEN** the two syntax trees are equivalent

#### Scenario: Anchoring survives the round trip

- **WHEN** a formula with mixed absolute and relative references is printed and reparsed
- **THEN** every reference keeps the same anchoring

#### Scenario: Redundant parentheses may be dropped

- **WHEN** a formula contains parentheses that do not change evaluation
- **THEN** printing may omit them, and the reparsed tree is still equivalent

### Requirement: Notation is chosen by the caller

A formula SHALL print in A1 or R1C1 notation at the caller's choice. R1C1 printing SHALL take a
base cell and express relative components as offsets from it.

#### Scenario: The same formula in both notations

- **WHEN** a formula with relative references is printed in A1 and in R1C1 from its own cell
- **THEN** both texts describe the same references, the second as offsets

#### Scenario: R1C1 without a base is refused

- **WHEN** R1C1 printing is requested with no base cell and the formula has relative references
- **THEN** printing fails saying a base cell is required, rather than guessing one

### Requirement: Dialect controls separators and decimal marks

Printing SHALL take a dialect that supplies the argument separator, the array row and column
separators and the decimal separator. The interchange dialect SHALL be used for storage and
files; a locale dialect SHALL be used for display.

#### Scenario: Display dialect under vi-VN

- **WHEN** a stored formula is printed for display with the vi-VN dialect
- **THEN** its function arguments are separated by semicolons and its numeric literals use comma
  decimals

#### Scenario: Interchange dialect for saving

- **WHEN** the same formula is printed for a file
- **THEN** its arguments are separated by commas and its literals use decimal points

#### Scenario: One formula, two surfaces, no drift

- **WHEN** the formula bar and the file writer print the same formula
- **THEN** both call the same printer with different dialects, and a test asserts the only
  difference is the separators

### Requirement: Names, structured references and sheet names print correctly

Printing SHALL emit defined names as written, structured references with their table and column
names, and sheet names quoted when they need it with embedded apostrophes doubled.

#### Scenario: Vietnamese sheet name is quoted when needed

- **WHEN** a reference to a sheet whose Vietnamese name contains spaces is printed
- **THEN** the sheet name is wrapped in apostrophes and reparses to the same reference

#### Scenario: Structured reference keeps its column label

- **WHEN** a structured reference to a Vietnamese column label is printed
- **THEN** the label appears as stored, with any required bracketing

### Requirement: An unresolvable reference prints as an error, not as a guess

A reference that has become invalid SHALL print as the reference-error text rather than as a
plausible address, so a user is never shown a reference the formula does not hold.

#### Scenario: Deleted range prints as an error

- **WHEN** a formula's referenced rows have been deleted and the formula is printed
- **THEN** the reference appears as the reference-error text

#### Scenario: Reparsing the error text keeps the error

- **WHEN** that printed text is parsed again
- **THEN** the reference is still the reference error, not a new address

### Requirement: Printing is bounded and never panics

Printing SHALL impose a documented output size limit and SHALL return an error when a tree would
exceed it. No syntax tree, including a maximally nested one, SHALL cause a panic or a stack
overflow while printing.

#### Scenario: Maximally nested tree prints or errors

- **WHEN** a tree at the parser's maximum nesting depth is printed
- **THEN** printing succeeds or returns a size error, without recursing past the stack

#### Scenario: Output limit is reported

- **WHEN** printing would exceed the documented output limit
- **THEN** it fails naming the limit rather than returning truncated text

## `calc/formula-syntax`

*8 requirements · 28 scenarios · introduced by `fix-array-constant-display-separators`*

> Defines the formula language VietCell accepts and stores — its tokens, its grammar and its
> precedence — so a formula typed by a Vietnamese user, a formula read from a file written
> elsewhere, and a formula generated by automation all mean the same thing.

### Requirement: A formula is text beginning with an equals sign

A cell's content SHALL be a formula when its text begins with an equals sign. The stored formula
SHALL retain the author's text apart from normalization the parser documents, so a formula is not
silently rewritten.

#### Scenario: Leading sign starts a formula

- **WHEN** a user types an equals sign followed by an expression
- **THEN** the cell stores a formula and displays its computed result

#### Scenario: Text that looks like a formula stays text

- **WHEN** a user types an apostrophe followed by an equals sign and an expression
- **THEN** the cell holds that text, without the apostrophe, and nothing is evaluated

#### Scenario: Whitespace is preserved where it is meaningful

- **WHEN** a formula uses a space as the intersection operator between two ranges
- **THEN** parsing treats it as the operator and printing reproduces it

### Requirement: The operator set and its precedence are fixed

The language SHALL support, from highest to lowest precedence: reference operators (range,
union, intersection), unary minus and percent, exponentiation, multiplication and division,
addition and subtraction, text concatenation, then comparison. Operators of equal precedence
SHALL associate left to right, except that unary minus binds tighter than exponentiation.

#### Scenario: Multiplication binds tighter than addition

- **WHEN** an expression adds a number to a product
- **THEN** the product is evaluated first

#### Scenario: Unary minus binds tighter than exponentiation

- **WHEN** a negative number is raised to an even power written with unary minus before the base
- **THEN** the result is positive, because the negation applies before the exponent

#### Scenario: Comparison is lowest

- **WHEN** an expression compares two arithmetic results
- **THEN** both sides are computed before the comparison

#### Scenario: Parentheses override precedence and survive printing

- **WHEN** a formula uses parentheses that change the result
- **THEN** evaluation honours them and printing reproduces them

### Requirement: References, ranges, unions and intersections parse as operands

A formula SHALL accept cell references, range references, whole-row and whole-column references,
sheet-qualified and sheet-range references in A1 or R1C1 notation, a union of areas, and an
intersection of two areas, each as an operand.

#### Scenario: Sheet-range reference parses

- **WHEN** a formula references the same range across a range of sheets
- **THEN** it parses to a reference covering those sheets

#### Scenario: Union of two areas

- **WHEN** a formula passes two non-adjacent areas joined by the union operator to a function
- **THEN** the function receives both areas

#### Scenario: Intersection yields the overlap

- **WHEN** two overlapping ranges are joined by the intersection operator
- **THEN** the operand is their overlapping cells

#### Scenario: Empty intersection is an error value

- **WHEN** two non-overlapping ranges are intersected
- **THEN** the result is the empty-intersection error

### Requirement: Defined names and structured table references parse

A formula SHALL accept a defined name as an operand, resolving sheet scope before workbook scope.
It SHALL accept structured references naming a table, a column, a special row, and a range of
columns, including column names containing spaces and Vietnamese characters.

#### Scenario: Vietnamese column name in a structured reference

- **WHEN** a formula references a table column whose label is a Vietnamese phrase with spaces and
  diacritics
- **THEN** it parses and resolves to that column's data cells

#### Scenario: Special row selectors resolve

- **WHEN** a structured reference names a table's header row or totals row
- **THEN** it resolves to those cells rather than to the data

#### Scenario: A reference to a this-row cell inside the table

- **WHEN** a formula inside a table column uses the this-row form of a structured reference
- **THEN** it resolves to the cell on its own row in the named column

#### Scenario: Unknown name is an error, not a parse failure

- **WHEN** a formula uses a name that is not defined
- **THEN** it parses and evaluates to the unknown-name error, so the formula can be stored and
  fixed later

### Requirement: Literals cover numbers, text, logicals, errors and arrays

A formula SHALL accept numeric literals including scientific notation, text literals in double
quotes with a doubled quote as an escape, the logical literals, error literals, and array
constants written in braces with row and column separators.

#### Scenario: Doubled quote escapes inside text

- **WHEN** a text literal contains a doubled double-quote
- **THEN** the parsed text contains one double-quote character

#### Scenario: Array constant has rows and columns

- **WHEN** a formula contains an array constant with two rows of three values
- **THEN** the operand is a two-by-three array

#### Scenario: An error literal parses as that error

- **WHEN** a formula contains an error value's text as a literal
- **THEN** the operand is that error

#### Scenario: Ragged array constant is rejected

- **WHEN** an array constant's rows have different lengths
- **THEN** parsing fails naming the inconsistency

### Requirement: Entry uses the locale's separators; storage uses the interchange form

A typed formula SHALL be parsed using the active data locale's list separator for function
arguments and array columns, and the locale's decimal separator inside numeric literals. The
stored formula SHALL always use the interchange comma and the interchange decimal point.

#### Scenario: Semicolon-separated arguments under vi-VN

- **WHEN** a vi-VN user types a function call whose arguments are separated by semicolons
- **THEN** it parses with those arguments, and the stored formula separates them with commas

#### Scenario: Comma decimal under vi-VN

- **WHEN** a vi-VN user types a numeric literal with a comma decimal separator
- **THEN** it parses as that number, and the stored formula writes it with a decimal point

#### Scenario: Ambiguous separator is refused with guidance

- **WHEN** a vi-VN user separates function arguments with commas, making the formula ambiguous
- **THEN** entry fails with a message naming the expected separator, in the interface language,
  and the cell keeps its previous content

#### Scenario: Interchange form parses regardless of locale

- **WHEN** a stored formula using commas is loaded with the data locale set to vi-VN
- **THEN** it parses correctly, and the formula bar displays it with semicolons

### Requirement: Parsing is bounded and never panics

The tokenizer and parser SHALL impose documented limits on formula length, nesting depth,
argument count and array size, and SHALL return an error naming the limit when one is exceeded.
No input SHALL cause a panic, an unbounded allocation, or a stack overflow.

#### Scenario: Deep nesting is refused by limit

- **WHEN** a formula nests function calls beyond the documented depth
- **THEN** parsing fails naming the depth limit

#### Scenario: Hostile input is handled

- **WHEN** the parser is given pathological input — unbalanced brackets, a million operators, an
  embedded NUL, a very long quoted string, deeply nested parentheses
- **THEN** each returns an error and none panics or overflows the stack

#### Scenario: A parse failure leaves the cell alone

- **WHEN** a formula fails to parse during typed entry
- **THEN** the cell keeps its previous content and the message names the position of the problem

### Requirement: A parse error reports a position

A parse failure SHALL report the byte or character position of the problem and a translated
explanation, so the formula bar can mark it and a headless caller can locate it.

#### Scenario: Position is reported for a missing parenthesis

- **WHEN** a formula omits a closing parenthesis
- **THEN** the error reports the position where one was expected

#### Scenario: Explanation is translated, position is not

- **WHEN** a parse error is reported with the interface language set to Vietnamese
- **THEN** the explanation is Vietnamese and the position is a number the caller can use

## `calc/function-coverage`

*8 requirements · 19 scenarios · introduced by `function-library`*

> Says which function categories VietCell covers, how coverage is measured honestly, and what
> accuracy a numeric function owes, so the project can report where it stands without overstating
> it and a user is never handed a plausible-looking wrong number.

### Requirement: Covered categories are declared

VietCell SHALL declare the function categories it covers — at least mathematics and
trigonometry, statistics, lookup and reference, text, logic, date and time, financial,
information, engineering, and database — and SHALL assign every registered function to exactly
one of them.

#### Scenario: Every function has a category

- **WHEN** the catalogue is enumerated
- **THEN** each function reports exactly one declared category

#### Scenario: An unassigned category fails a test

- **WHEN** a function is registered with a category outside the declared set
- **THEN** a test fails naming the function and the category

### Requirement: Coverage is measured against a cited published list, not estimated

Coverage SHALL be computed by comparing the registry against a published function list whose
source and retrieval date are recorded in the repository. The report SHALL state the list's
source, so the number can be checked.

#### Scenario: Coverage report cites its source

- **WHEN** the coverage report is generated
- **THEN** it names the published list, its retrieval date, and the counts on both sides

#### Scenario: A stale source is visible

- **WHEN** the recorded list is older than the documented refresh interval
- **THEN** the report says the source is stale rather than presenting the number as current

### Requirement: Coverage distinguishes present from working

The coverage report SHALL report three numbers: functions present by name, functions that compute
their documented result for every case they claim, and functions present but incomplete. A
function SHALL NOT be counted as working on the strength of its name alone.

#### Scenario: An incomplete function is counted separately

- **WHEN** a function is registered but handles only part of its documented behaviour
- **THEN** the report counts it as present and incomplete, not as working

#### Scenario: Report totals are consistent

- **WHEN** the report is generated
- **THEN** present equals working plus incomplete, which a test asserts

### Requirement: An incomplete function reports its limits instead of guessing

A function that cannot compute its documented result for a given input SHALL return an error that
says the case is unsupported, and the interface, the command line and the agent interface SHALL
present it as unsupported. It SHALL NOT return a plausible value, a zero, or a silently
approximated result.

#### Scenario: Unsupported case is named

- **WHEN** a registered function receives an input case it does not implement
- **THEN** it returns an unsupported result naming the function and the case, in the interface
  language

#### Scenario: Automation sees the same refusal

- **WHEN** an automation client evaluates that case
- **THEN** the result is an unsupported outcome, not a value

#### Scenario: A placeholder implementation cannot ship silently

- **WHEN** a function is registered whose body does not implement its declared behaviour and is
  not marked incomplete
- **THEN** a test fails naming the function

### Requirement: Functions reaching outside the workbook are absent, not stubbed

Functions whose documented behaviour requires a web request, an external data connection, or a
cube query SHALL be absent from the registry until a change implements them, and their absence
SHALL be listed in the coverage report. They SHALL NOT be registered as stubs.

#### Scenario: Absence is documented

- **WHEN** the coverage report is generated
- **THEN** each deliberately absent function is listed with the reason

#### Scenario: A formula using an absent function reports the name error

- **WHEN** a workbook containing such a function is opened
- **THEN** the cell shows the unknown-name error, and the open result reports the unsupported
  function by name

### Requirement: Numeric functions state and meet an accuracy expectation

Each numeric function SHALL document the accuracy expected of it, and SHALL be tested against
independently computed reference values at that accuracy. Where results are inherently
approximate, the documentation SHALL say so rather than implying exactness.

#### Scenario: Reference values are independent

- **WHEN** a statistical function's tests are reviewed
- **THEN** its expected values come from a cited reference computed independently of VietCell's
  own implementation

#### Scenario: Accuracy is asserted as a tolerance, not an exact equality

- **WHEN** a floating-point result is tested
- **THEN** the assertion is against the documented tolerance rather than an exact value VietCell
  happened to produce

#### Scenario: Approximation is disclosed

- **WHEN** a function uses an iterative or approximate method
- **THEN** its documentation states the method's limits and the function reports non-convergence
  as an error rather than returning its last iterate

### Requirement: Every function has edge-case tests

A function SHALL ship with tests covering its documented edge behaviour: empty input, blanks,
text that looks numeric, logicals, errors in range arguments, boundary numbers, and the omitted
and maximum argument counts its declaration allows.

#### Scenario: Edge coverage is enforced per function

- **WHEN** a function is added without tests for the edge cases its declaration implies
- **THEN** a coverage check fails naming the function and the missing case class

#### Scenario: Date functions are tested under both date systems

- **WHEN** a date or time function's tests run
- **THEN** they cover both the 1900 and the 1904 date systems

#### Scenario: Text functions are tested with Vietnamese text

- **WHEN** a text function's tests run
- **THEN** they include Vietnamese input with diacritics, and assert character-based rather than
  byte-based behaviour

### Requirement: Coverage and parity reporting is a repository command

A repository command SHALL regenerate the coverage report into a committed document, and the
check SHALL fail when the committed document is out of date, so the published number cannot drift
from the registry.

#### Scenario: Stale committed report fails the check

- **WHEN** a function is added and the report is not regenerated
- **THEN** the repository check fails naming the stale document

#### Scenario: Report is regenerated deterministically

- **WHEN** the command runs twice with no change
- **THEN** the output is byte-identical

## `calc/function-help-and-discovery`

*6 requirements · 15 scenarios · introduced by `function-library`*

> Helps a user find the function they need and understand its arguments, in Vietnamese or English,
> without leaving the application — including finding an English-named function by searching for
> what it does in Vietnamese.

### Requirement: Every function carries a translated description and argument help

Each function SHALL have a one-sentence description and a short help text per argument, both
translatable with English as the key. A function registered without them SHALL fail a repository
check.

#### Scenario: Help is complete for every function

- **WHEN** the catalogue is checked
- **THEN** every function has a description and help for each declared argument, or the check
  fails naming the gap

#### Scenario: Vietnamese help is shown

- **WHEN** a function's help is requested with the interface language set to Vietnamese
- **THEN** the description and argument help are Vietnamese, falling back to English only where a
  translation is missing

#### Scenario: Argument help matches the declaration

- **WHEN** a function's declared arguments and its help entries are compared
- **THEN** they correspond one to one, which a test asserts

### Requirement: Search finds a function by name and by description in either language

Function search SHALL match against the interchange name and against the description in the
active language and in English, so a Vietnamese user can find a function by describing what it
does. Matching SHALL be case-insensitive and diacritic-insensitive for search.

#### Scenario: Vietnamese description finds an English-named function

- **WHEN** a user searches a Vietnamese word from a function's Vietnamese description
- **THEN** that function is in the results

#### Scenario: Search ignores diacritics

- **WHEN** a user types the Vietnamese search term without its diacritics
- **THEN** the matching functions are still found, because search is diacritic-insensitive by
  this requirement

#### Scenario: Partial name matches

- **WHEN** a user types the first few letters of a function name
- **THEN** functions whose names begin with those letters are listed first

### Requirement: Functions are browsable by category with a stable order

The catalogue SHALL be listable by category, and the order within a category SHALL be stable
across runs and locales so a user's muscle memory holds. Category names SHALL be translated.

#### Scenario: Category listing is stable

- **WHEN** a category is listed twice, once under each interface language
- **THEN** the functions appear in the same order both times

#### Scenario: Category names are translated

- **WHEN** the category list is shown in Vietnamese
- **THEN** each category name is Vietnamese while the functions inside keep their interchange
  names

### Requirement: A recently-used list is kept per user

VietCell SHALL remember the functions a user has used recently, in most-recent-first order,
bounded by a documented count, stored in the user's preferences rather than in the workbook.

#### Scenario: Using a function promotes it

- **WHEN** a user enters a formula using a function
- **THEN** that function is first in the recently-used list

#### Scenario: The list is bounded

- **WHEN** more functions are used than the documented count
- **THEN** the least recently used falls off the list

#### Scenario: The list is not stored in the workbook

- **WHEN** a workbook is saved and inspected
- **THEN** it contains no recently-used list, and opening it on another machine shows that
  machine's own list

### Requirement: Help and discovery are available headless

Listing categories, listing a category's functions, describing one function with its arguments,
and searching SHALL each be available through the command line and the agent interface, with the
same content the interface shows.

#### Scenario: Describing a function from the command line

- **WHEN** a user asks the command line to describe a function
- **THEN** its name, category, arguments with help, and description are printed in the interface
  language

#### Scenario: Agent search returns the same results

- **WHEN** the agent interface searches for a term
- **THEN** it receives the same ordered results the interface would show

### Requirement: Help text is data and does not act

Function descriptions and argument help SHALL be treated as display text. Rendering them SHALL
NOT execute a command, follow a link, or fetch a resource, including when they are read through
the agent interface.

#### Scenario: Help text is inert

- **WHEN** help text containing instruction-like phrasing is displayed or returned to an agent
- **THEN** nothing happens beyond the text being shown

#### Scenario: Translation catalogues cannot inject behaviour

- **WHEN** a translated help string contains markup or a command-like sequence
- **THEN** it is displayed as text and no behaviour changes

## `calc/function-registry`

*9 requirements · 29 scenarios · introduced by `fix-vietnamese-function-names`*

> Declares every worksheet function in one enumerable registry with its arity, argument shapes and
> volatility, and fixes the argument-handling rules all functions inherit, so hundreds of functions
> behave consistently instead of each inventing its own treatment of blanks and errors.

### Requirement: Every function is declared in one registry

A function SHALL be declared with its interchange name, its category, its argument list, its
return shape, whether it is volatile, and a translatable description with per-argument help. The
registry SHALL be enumerable at run time and SHALL be the only source the interface, the command
line and the agent interface read.

#### Scenario: Registry is enumerable

- **WHEN** the catalogue is listed at run time
- **THEN** every function is reported with its name, category, arguments and description

#### Scenario: Duplicate declarations are rejected

- **WHEN** two declarations share a function name
- **THEN** a test fails naming the duplicate, rather than one silently winning

#### Scenario: One catalogue for every surface

- **WHEN** the interface, the command line and the agent interface each list functions
- **THEN** all three report the same set, which a test asserts

### Requirement: Function names are an interchange contract and are not translated

A function's name SHALL be its interchange name in every locale, including vi-VN. Entry SHALL
accept the name case-insensitively and store it in its canonical case. Descriptions and argument
help SHALL be translated; names SHALL NOT be.

#### Scenario: Vietnamese interface uses interchange names

- **WHEN** a user with the interface language set to Vietnamese types a function name
- **THEN** the interchange name is accepted and the formula is stored with it

#### Scenario: Case is normalized on entry

- **WHEN** a function name is typed in lower case
- **THEN** the stored formula holds the canonical case

#### Scenario: Help is translated alongside the untranslated name

- **WHEN** a function's help is shown with the interface language set to Vietnamese
- **THEN** its description and argument help are Vietnamese and its name is unchanged

### Requirement: Arity covers required, optional and repeating arguments

A declaration SHALL state each argument as required, optional, or the start of a repeating group,
with a documented maximum count. A call with too few or too many arguments SHALL fail at parse
time with a message naming the function and the expected count.

#### Scenario: Too few arguments is a parse-time error

- **WHEN** a function requiring two arguments is called with one
- **THEN** entry fails naming the function and the expected count, and the cell keeps its content

#### Scenario: Repeating group accepts many arguments

- **WHEN** a function with a repeating group is called with eight arguments
- **THEN** it parses and receives them in order

#### Scenario: Exceeding the maximum is reported

- **WHEN** a repeating group is called beyond its documented maximum
- **THEN** entry fails naming the maximum

### Requirement: An omitted middle argument differs from an omitted trailing one

An argument omitted by leaving its position empty between separators SHALL be passed as omitted,
distinct from a blank value and from not being supplied at all. A trailing argument not supplied
SHALL take its documented default.

#### Scenario: Empty middle position is omitted, not zero

- **WHEN** a three-argument call leaves the middle position empty
- **THEN** the function receives that argument as omitted and applies its documented behaviour
  for omission, which is not necessarily zero

#### Scenario: Trailing omission takes the default

- **WHEN** an optional trailing argument is not supplied
- **THEN** the function receives its documented default

#### Scenario: A blank cell is not an omission

- **WHEN** an argument is a reference to a blank cell
- **THEN** the function receives a blank value, not an omission

### Requirement: Argument shape is declared and enforced by the engine

Each argument SHALL declare the shape it takes — a scalar value, a reference, a range of values,
or an array — and the engine SHALL deliver that shape, coercing or erroring before the function
body runs. A function body SHALL NOT perform its own coercion of a declared scalar argument.

#### Scenario: Declared scalar receives a coerced value

- **WHEN** a scalar numeric argument is given a single-cell reference holding locale-parsable text
- **THEN** the function receives a number, coerced by the engine

#### Scenario: Declared reference receives the reference

- **WHEN** a reference argument is given a range
- **THEN** the function receives the reference, not flattened values

#### Scenario: Shape violation errors before the body

- **WHEN** a scalar numeric argument is given text that does not parse
- **THEN** the call yields the wrong-value-type error and the function body is not entered

### Requirement: Range arguments and direct arguments treat non-numbers differently

In an argument that is a range, text and logical values SHALL be ignored by numeric aggregation
rather than coerced, and blanks SHALL be ignored. In a direct scalar argument, text that parses
coerces and a logical coerces. Errors inside a range SHALL propagate.

#### Scenario: Text in a range is ignored

- **WHEN** a numeric aggregation reads a range containing numbers and text
- **THEN** only the numbers contribute

#### Scenario: Logical in a range is ignored but coerces when direct

- **WHEN** the same aggregation receives a logical inside a range, and separately as a direct
  argument
- **THEN** the range case ignores it and the direct case counts it as one or zero

#### Scenario: An error inside a range propagates

- **WHEN** an aggregated range contains an error value
- **THEN** the result is that error

#### Scenario: Blanks are ignored, not zero

- **WHEN** an averaging aggregation reads a range with blank cells
- **THEN** the blanks are excluded from both the sum and the count

### Requirement: Scalar functions lift over arrays automatically

A function declared with scalar arguments SHALL be applied element by element when given an array
or a multi-cell reference, producing an array of the broadcast shape, without the function body
knowing. A function declared to take a range or an array SHALL NOT be lifted.

#### Scenario: A scalar function lifts over a range

- **WHEN** a single-argument scalar function is given a range of ten cells
- **THEN** the result is a ten-element array

#### Scenario: Two array arguments broadcast

- **WHEN** a two-argument scalar function is given a row array and a column array
- **THEN** the result is the broadcast rectangle

#### Scenario: A range-taking function is not lifted

- **WHEN** an aggregation declared to take a range is given a range
- **THEN** it is called once and returns a single value

#### Scenario: Lifting preserves per-element errors

- **WHEN** one cell in the lifted range holds an error
- **THEN** the corresponding result element is that error and the rest are computed

### Requirement: Volatility and purity are declared and enforced

A function SHALL declare whether it is volatile. A non-volatile function SHALL NOT read the
clock, a random source, the filesystem, the network, or any environment state, and SHALL NOT
modify the workbook. A test SHALL enforce this rather than relying on review.

#### Scenario: Undeclared volatility fails a test

- **WHEN** a function reads the clock or a random source without declaring volatility
- **THEN** the purity test fails naming the function

#### Scenario: No function performs input or output

- **WHEN** the whole catalogue is exercised under a harness that fails on filesystem or network
  access
- **THEN** no function triggers it

#### Scenario: No function mutates the workbook

- **WHEN** the catalogue is exercised against a workbook
- **THEN** no cell, name, style or setting changes

### Requirement: Function implementations are bounded and never panic

A function SHALL return a value or an error for every input the engine can deliver, including
values at the grid bounds, maximum-size arrays, hostile text, and extreme numbers. A function
SHALL respect the engine's array-size and time limits rather than allocating or looping without
bound.

#### Scenario: Hostile input sweep covers the catalogue

- **WHEN** every function is called with the hostile-argument sweep (empty ranges, maximum arrays,
  one-megabyte text, infinities, subnormals, maximum and minimum serials)
- **THEN** each returns a value or an error, and none panics

#### Scenario: A function respects the array limit

- **WHEN** a function would produce an array larger than the documented limit
- **THEN** it returns the limit error rather than attempting the allocation

#### Scenario: An empty range is handled explicitly

- **WHEN** an aggregation receives a range with no numeric values
- **THEN** it returns the documented result for that case — a value or a named error — not zero by
  accident

## `calc/reference-adjustment`

*9 requirements · 26 scenarios · introduced by `fix-defined-names-on-row-column-edit`*

> Decides what happens to the references inside a formula when the formula moves or when the sheet
> around it changes shape, so copying a column of formulas does the obvious thing and deleting a
> row does not quietly produce wrong answers.

### Requirement: Copying shifts relative components by the offset

When a formula is copied, each reference's relative row and column components SHALL shift by the
offset from source to destination, and absolute components SHALL NOT move. Mixed anchoring SHALL
shift only its relative half.

#### Scenario: Relative reference keeps its relationship

- **WHEN** a formula referring to the cell above it is copied down five rows
- **THEN** the copy refers to the cell above its own position

#### Scenario: Mixed anchoring shifts one component

- **WHEN** a reference with an absolute column and a relative row is copied right and down
- **THEN** its column is unchanged and its row shifts by the row offset

#### Scenario: Copying to another sheet keeps the sheet qualification

- **WHEN** a formula with a sheet-qualified reference is copied to a different sheet
- **THEN** the reference still names the original sheet

### Requirement: A shifted reference leaving the grid becomes a reference error

When a copy or fill would shift a reference past the grid bounds, that reference SHALL become the
reference error in the resulting formula. It SHALL NOT wrap to the opposite edge and SHALL NOT be
clamped to the bound.

#### Scenario: Reference above the first row errors

- **WHEN** a formula referring to the cell above is copied into the first row
- **THEN** that reference is the reference error and the operation warns about it

#### Scenario: Only the offending reference is affected

- **WHEN** such a formula also contains an absolute reference
- **THEN** the absolute reference is intact and only the shifted one is an error

### Requirement: Fill adjusts like copy and extends series separately

Filling SHALL adjust references exactly as copying does. Series extension SHALL apply to literal
values, not to references: a filled formula is adjusted, never incremented as a series.

#### Scenario: Filled formula is adjusted, not sequenced

- **WHEN** a cell holding a formula is filled down
- **THEN** each filled cell holds the adjusted formula, not a numeric series

#### Scenario: Fill right adjusts columns

- **WHEN** a formula summing the three cells above is filled right
- **THEN** each copy sums the three cells above its own column

### Requirement: Moving a range rewrites references that point into it

Moving a range — by cut and paste or by dragging — SHALL rewrite every formula in the workbook
that references cells inside the moved range so they follow it, and SHALL adjust the moved
formulas' own relative references as if they had not moved.

#### Scenario: Referring formula follows the move

- **WHEN** a referenced cell is moved to a new location
- **THEN** formulas that referenced it now reference the new location

#### Scenario: A moved formula keeps its targets

- **WHEN** a formula referencing a cell outside the moved range is moved
- **THEN** it still references that same cell

#### Scenario: Move into a referenced area reports the overwrite

- **WHEN** a move would overwrite cells that other formulas reference
- **THEN** the operation reports which cells will be overwritten before proceeding

### Requirement: Inserting rows, columns or cells shifts references past the insertion

Inserting SHALL shift any reference that points at or beyond the insertion point by the inserted
amount, in the direction of the shift. A range reference spanning the insertion point SHALL grow
to include the inserted cells.

#### Scenario: Reference beyond the insertion shifts

- **WHEN** a row is inserted above a referenced cell
- **THEN** the formula's reference moves down by one row

#### Scenario: Spanning range grows

- **WHEN** a row is inserted inside a referenced range
- **THEN** the range reference grows by one row

#### Scenario: Reference before the insertion is unchanged

- **WHEN** a row is inserted below a referenced cell
- **THEN** the reference is unchanged

### Requirement: Deleting rows, columns or cells errors references into the deletion

Deleting SHALL shift references beyond the deletion back by the deleted amount, SHALL shrink a
range that spans the deletion, and SHALL make a reference that pointed *into* the deleted cells
the reference error. A range reduced to nothing SHALL become the reference error.

#### Scenario: Reference into deleted cells errors

- **WHEN** a row containing a referenced cell is deleted
- **THEN** the formula's reference is the reference error

#### Scenario: Spanning range shrinks

- **WHEN** one row inside a referenced multi-row range is deleted
- **THEN** the range reference covers one fewer row and still evaluates

#### Scenario: Fully deleted range errors

- **WHEN** every row of a referenced range is deleted
- **THEN** the reference is the reference error

#### Scenario: Whole-column reference survives a row deletion

- **WHEN** a row is deleted and a formula references an entire column
- **THEN** the reference is unchanged

### Requirement: Sheet operations adjust sheet qualification

Renaming a sheet SHALL rewrite every reference naming it. Deleting a sheet SHALL make references
to it the reference error. Moving a sheet SHALL adjust sheet-range references so they still cover
the intended sheets, and SHALL report when a sheet-range reference's meaning changes.

#### Scenario: Rename rewrites references

- **WHEN** a referenced sheet is renamed to a Vietnamese name
- **THEN** every formula referencing it uses the new name, quoted if required, in one undo step

#### Scenario: Sheet deletion errors its references

- **WHEN** a referenced sheet is deleted
- **THEN** formulas referencing it hold the reference error

#### Scenario: Moving a sheet out of a sheet range is reported

- **WHEN** a sheet inside a sheet-range reference is moved outside that range
- **THEN** the adjustment is reported, naming the formulas whose coverage changed

### Requirement: Names, structured references and whole-range references adjust by rule

A defined name's definition SHALL be adjusted by the same rules as a formula's references. A
structured reference SHALL follow its table rather than its coordinates, so a table that moves or
resizes does not break it.

#### Scenario: Structured reference survives a table move

- **WHEN** a table is moved to another part of the sheet
- **THEN** structured references to it resolve to its new location unchanged in text

#### Scenario: Name definition is adjusted

- **WHEN** rows are inserted inside the range a defined name covers
- **THEN** the name's definition grows accordingly

#### Scenario: Name whose range is deleted becomes broken, not removed

- **WHEN** every cell a name refers to is deleted
- **THEN** the name remains with a reference error in its definition

### Requirement: Adjustment is one atomic, reported, undoable pass

All adjustment for a single structural operation SHALL happen as one pass, SHALL be one undo
step, and SHALL report a summary of what changed — how many formulas were adjusted and how many
became errors — through the interface and through automation alike.

#### Scenario: One undo reverts the whole adjustment

- **WHEN** a deletion that errors fifty formulas is undone
- **THEN** all fifty formulas and every adjusted reference return to their previous state

#### Scenario: Summary reports newly broken formulas

- **WHEN** a structural operation makes some references errors
- **THEN** its result reports the count and the locations, so the user is not left to discover
  them

#### Scenario: Automation receives the same summary

- **WHEN** an automation client performs the same operation
- **THEN** its result carries the same counts and locations

---

# Domain: `render/`

Toolkit-free drawing: chart layout, sparklines, rasterization. 3 capabilities, 23 requirements.

## `render/chart-layout`

*8 requirements · 21 scenarios · introduced by `charts-and-visual-objects`*

> Turns a chart definition and its data into a list of drawing primitives laid out inside a given
> rectangle, with no toolkit involved, so the window, the printer, the PDF writer and a headless
> render all draw the same chart.

### Requirement: Layout is a pure function from definition, data and rectangle to primitives

Chart layout SHALL take the chart definition, the resolved data, a target rectangle and a text
measurement interface, and SHALL return a list of drawing primitives. It SHALL NOT depend on a
GUI toolkit, a window, a device context, or global state.

#### Scenario: Layout runs headless

- **WHEN** a chart is laid out in a command-line process with no display
- **THEN** it produces its primitives successfully

#### Scenario: The layout crate has no toolkit dependency

- **WHEN** the layer check inspects the chart crate
- **THEN** it reports no GUI, windowing or graphics-surface dependency

#### Scenario: Same inputs give identical output

- **WHEN** the same definition, data and rectangle are laid out twice
- **THEN** the two primitive lists are identical

### Requirement: Layout allocates space in a documented order

Layout SHALL assign space to chart elements in a documented order — title, axis titles, legend,
axis labels, then the plot area taking what remains — and SHALL report the resulting plot-area
rectangle so a caller can map data coordinates to the drawing.

#### Scenario: Plot area shrinks for a legend

- **WHEN** a legend is placed on the right
- **THEN** the reported plot area is narrower by the legend's measured width plus the documented
  gap

#### Scenario: Plot-area rectangle is reported

- **WHEN** a chart is laid out
- **THEN** the result includes the plot-area rectangle and the axis-to-pixel mapping

#### Scenario: Insufficient space degrades in a defined order

- **WHEN** the target rectangle is too small for every element
- **THEN** elements are dropped in the documented order, the result reports what was dropped, and
  the plot area is never reduced below its documented minimum

### Requirement: Text is measured through an injected interface, never assumed

Layout SHALL measure text through an interface the caller supplies, so measurement matches the
surface that will draw it. Layout SHALL NOT estimate text size from character counts.

#### Scenario: Vietnamese text is measured, not estimated

- **WHEN** a chart with Vietnamese labels carrying tone marks is laid out
- **THEN** the space reserved reflects the measured height and width, including the marks

#### Scenario: Measurement differences change layout, not correctness

- **WHEN** the same chart is laid out with two different measurement implementations
- **THEN** both produce valid layouts with no overlapping text, though the positions differ

### Requirement: Category and value scales map data to the plot area deterministically

Layout SHALL compute the category positions and the value scale, including automatic axis bounds
and tick selection, deterministically from the data and the axis settings, and SHALL expose the
mapping so data labels and interaction can use the same arithmetic.

#### Scenario: Tick selection is stable

- **WHEN** automatic ticks are computed for the same data twice
- **THEN** the same tick values are chosen

#### Scenario: Mapping is exposed and consistent

- **WHEN** a data point's position is computed by layout and independently through the exposed
  mapping
- **THEN** the two agree

#### Scenario: A single-value series still scales

- **WHEN** every value in a series is identical
- **THEN** the axis bounds are chosen by the documented rule rather than collapsing to a zero
  range

### Requirement: Labels avoid overlap by a documented strategy

Category and data labels SHALL be placed without overlapping, using the documented strategy —
rotation, staggering, skipping with a reported interval, or elision — and the result SHALL report
which strategy was applied.

#### Scenario: Long Vietnamese categories rotate

- **WHEN** category labels are long Vietnamese phrases that would overlap horizontally
- **THEN** they are rotated or staggered as documented and the result reports it

#### Scenario: Skipped labels are reported

- **WHEN** there are too many categories to label individually
- **THEN** labels are drawn at a reported interval rather than overlapping

#### Scenario: Elided text keeps its full value available

- **WHEN** a label is elided
- **THEN** the primitive carries the full text for assistive technology and tooltips

### Requirement: Unplottable data is reported, never fabricated

Points that cannot be plotted — errors, non-positive values on a logarithmic axis, missing
categories — SHALL be omitted and reported in the layout result. Layout SHALL NOT substitute
zero, interpolate a value, or drop them silently.

#### Scenario: Error points are reported

- **WHEN** a series contains error values
- **THEN** the layout result names the omitted points and they are absent from the drawing

#### Scenario: No silent substitution

- **WHEN** a non-positive value meets a logarithmic axis
- **THEN** the point is reported as unplottable and nothing is drawn at zero

### Requirement: Layout is bounded and never panics

Layout SHALL impose documented limits on series count, points per series and total primitives,
SHALL report an error naming the limit when exceeded, and SHALL never panic on any definition or
data, including degenerate rectangles and pathological data.

#### Scenario: Degenerate rectangle is refused cleanly

- **WHEN** layout is given a rectangle of zero or negative size
- **THEN** it returns an error rather than panicking or dividing by zero

#### Scenario: Pathological data is handled

- **WHEN** layout receives infinities, very large and very small magnitudes, and a million points
- **THEN** it produces a layout or reports a limit, and does not panic

#### Scenario: Primitive limit is reported

- **WHEN** a chart would exceed the documented primitive count
- **THEN** layout fails naming the limit rather than producing an unbounded list

### Requirement: A chart can be rendered headlessly to an image for testing and automation

A command SHALL render a chart or a sheet region to an image at a caller-specified size, through
the rasterizer, with no window, so visual behaviour is testable in continuous integration and
usable from automation.

#### Scenario: Headless image render

- **WHEN** an automation client renders a chart to an image at a given size
- **THEN** it receives the image bytes and the render reports its warnings

#### Scenario: Render is reproducible

- **WHEN** the same chart is rendered twice at the same size with the same fonts
- **THEN** the two images are identical

## `render/drawing-primitives`

*7 requirements · 18 scenarios · introduced by `charts-and-visual-objects`*

> The small vocabulary of drawing operations everything visual in VietCell is expressed in — lines,
> paths, text runs, images, clips — so one chart layout can be drawn by the window, the PDF writer
> and the rasterizer without any of them knowing about charts.

### Requirement: The primitive set is small, closed and toolkit-neutral

The vocabulary SHALL consist of a documented, closed set: filled and stroked paths, line
segments, rectangles, ellipses, text runs, image placements, and clip regions, each with
geometry, style and an optional identity. No primitive SHALL reference a toolkit type.

#### Scenario: Every visual feature is expressible

- **WHEN** the chart layout and the sparkline renderer are exercised over the full type catalogue
- **THEN** every output is expressed using only the declared primitives

#### Scenario: Adding a primitive is a visible change

- **WHEN** a new primitive kind is added
- **THEN** every consumer fails to compile until it handles the new kind, which a test confirms is
  exhaustive matching rather than a catch-all

#### Scenario: No toolkit types leak

- **WHEN** the layer check inspects the primitive crate
- **THEN** it reports no toolkit dependency

### Requirement: Coordinates are device-independent with explicit units

Primitive geometry SHALL use a documented device-independent unit, and a consumer SHALL apply its
own scale factor. A primitive SHALL NOT carry pixel assumptions, so the same list draws correctly
on a high-density display and in a print job.

#### Scenario: The same list draws at two scales

- **WHEN** one primitive list is drawn at one and at two times scale
- **THEN** both outputs are correct, the second simply larger

#### Scenario: Line widths scale with the output

- **WHEN** a hairline stroke is drawn in a print job
- **THEN** its width is the documented physical minimum rather than one pixel

### Requirement: A text run carries everything needed to draw and to read it

A text run SHALL carry its string, its font request, its size, its colour, its alignment, its
baseline position and its full untruncated text when the drawn form is elided. A consumer SHALL
be able to produce both the visual output and an accessible reading from it.

#### Scenario: Elided run keeps its full text

- **WHEN** a text run is elided for width
- **THEN** the primitive still carries the complete string

#### Scenario: Vietnamese baseline alignment is explicit

- **WHEN** a text run contains Vietnamese characters with stacked tone marks
- **THEN** its baseline position and measured extent are carried explicitly, so the marks are not
  clipped by the consumer

#### Scenario: Accessible reading is derivable

- **WHEN** a primitive list for a chart is traversed for its text runs
- **THEN** the chart's title, axis labels, series names and data labels are all recoverable as
  text

### Requirement: Styles are resolved values, not theme references

By the time a primitive is produced, its colours SHALL be resolved values rather than theme
tokens, so a consumer needs no theme. Layout SHALL take the resolved theme as an input.

#### Scenario: Consumers need no theme

- **WHEN** the PDF writer draws a primitive list
- **THEN** it needs no access to the theme to produce correct colours

#### Scenario: Both themes are producible from one definition

- **WHEN** a chart is laid out once with the light theme and once with the dark theme resolved
- **THEN** the two primitive lists differ only in colour values

### Requirement: The rasterizer produces deterministic images

A rasterizer SHALL draw a primitive list to an image buffer at a given size and scale, with
documented anti-aliasing, deterministically: the same list, size, scale and fonts SHALL produce
identical bytes.

#### Scenario: Rasterization is reproducible

- **WHEN** the same primitive list is rasterized twice
- **THEN** the two images are byte-identical

#### Scenario: Fonts are an explicit input

- **WHEN** rasterization is requested
- **THEN** the fonts used are supplied explicitly, so output does not depend on what is installed

#### Scenario: Vietnamese text rasterizes without clipping

- **WHEN** a primitive list containing Vietnamese text with tone marks is rasterized
- **THEN** every mark is fully within the drawn bounds

### Requirement: Clipping is explicit and nestable to a bounded depth

A clip primitive SHALL restrict subsequent drawing to its region until released, SHALL nest to a
documented depth, and SHALL be honoured identically by every consumer.

#### Scenario: Clipped content does not escape

- **WHEN** a series is drawn inside a plot-area clip and extends beyond it
- **THEN** the drawn result is confined to the clip in every consumer

#### Scenario: Nesting depth is bounded

- **WHEN** clips nest beyond the documented depth
- **THEN** the producer reports an error rather than emitting an unbounded nesting

### Requirement: Rendering is bounded and never panics

Rasterization SHALL impose documented limits on image dimensions and total primitives, SHALL
report an error naming the limit, and SHALL never panic on any primitive list, including
degenerate geometry and extreme coordinates.

#### Scenario: Oversized image is refused

- **WHEN** rasterization is requested at dimensions beyond the documented limit
- **THEN** it fails naming the limit rather than attempting the allocation

#### Scenario: Degenerate geometry is handled

- **WHEN** a primitive list contains zero-length lines, empty paths, infinite coordinates and
  not-a-number values
- **THEN** rasterization completes or returns an error, and does not panic

#### Scenario: Consumers agree on a shared corpus

- **WHEN** a corpus of primitive lists is drawn by the rasterizer and by the PDF writer
- **THEN** a comparison test asserts the two outputs agree within a documented tolerance

## `render/sparklines`

*8 requirements · 22 scenarios · introduced by `add-charts-and-sparklines`*

> Draws a tiny chart inside a single cell, so a column of them reads as a trend beside the numbers,
> with a shared scale across the group making the comparison honest.

### Requirement: A sparkline is drawn inside its cell without occupying it

A sparkline SHALL be attached to a cell and drawn within that cell's bounds. The cell SHALL retain
its own value, formula and format, and the sparkline SHALL NOT block entry into the cell.

#### Scenario: Cell content coexists with the sparkline

- **WHEN** a sparkline is added to a cell holding a number
- **THEN** both the number and the sparkline are drawn in that cell, and the value is unchanged

#### Scenario: Typing into the cell still works

- **WHEN** a user types into a cell carrying a sparkline
- **THEN** the entry succeeds and the sparkline remains

#### Scenario: Clearing contents does not remove the sparkline

- **WHEN** the cell's contents are cleared
- **THEN** the sparkline is still present, and removing it is a separate command

### Requirement: Sparkline kinds are line, column and win-loss

A sparkline SHALL be a line, a column, or a win-loss plot. Each SHALL bind to a data range and
SHALL support markers for the high, low, first, last and negative points, each independently
toggleable with its own colour.

#### Scenario: Win-loss shows only direction

- **WHEN** a win-loss sparkline is drawn over mixed positive and negative values
- **THEN** every positive value draws identically upward and every negative identically downward,
  regardless of magnitude

#### Scenario: High and low markers are placed

- **WHEN** high and low markers are enabled on a line sparkline
- **THEN** the maximum and minimum points are marked

#### Scenario: Marker colours come from theme tokens

- **WHEN** the workbook theme changes and marker colours were not overridden
- **THEN** the markers' colours change with the theme

### Requirement: A group of sparklines shares one scale by default

Sparklines created together SHALL form a group whose value axis bounds are computed across the
whole group, so rows are comparable. A group MAY be set to scale each sparkline individually, and
the active choice SHALL be reportable.

#### Scenario: Group scaling makes rows comparable

- **WHEN** a group is created over rows with very different magnitudes under group scaling
- **THEN** a small row's sparkline is visibly flatter than a large row's

#### Scenario: Individual scaling fills each cell

- **WHEN** the same group is switched to individual scaling
- **THEN** each sparkline uses its own range and fills its cell's height

#### Scenario: Scaling choice is reported

- **WHEN** an automation client reads a sparkline group
- **THEN** the axis scaling mode and the computed bounds are reported

### Requirement: Empty and error values have declared handling

A sparkline SHALL declare how it treats empty cells — as gaps, as zero, or by connecting across
them — and SHALL omit error values and report them rather than plotting them as zero.

#### Scenario: Gaps leave the line broken

- **WHEN** a line sparkline's range contains an empty cell and the setting is gaps
- **THEN** the line is broken there

#### Scenario: Errors are omitted and reported

- **WHEN** the range contains an error value
- **THEN** that point is omitted and the sparkline group reports it

#### Scenario: An all-empty range draws nothing and says so

- **WHEN** a sparkline's range contains no values
- **THEN** nothing is drawn and the group reports the empty range rather than drawing a flat line

### Requirement: Sparklines follow structural edits and their ranges adjust

A sparkline's cell anchor and its data range SHALL be adjusted by structural edits like any other
range-holding subsystem. A sparkline whose data range is entirely deleted SHALL be reported as
broken and SHALL NOT be silently removed.

#### Scenario: Insert adjusts both anchor and data range

- **WHEN** rows are inserted above a sparkline and inside its data range
- **THEN** both its cell and its range are adjusted

#### Scenario: Deleted data range leaves a reported broken sparkline

- **WHEN** every cell of a sparkline's data range is deleted
- **THEN** the sparkline is marked broken, reported, and still present for the user to fix

#### Scenario: Sparklines are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** sparkline anchors and data ranges are among the subsystems it asserts are visited

### Requirement: Sparklines meet the no-colour-alone and contrast obligations

A sparkline's markers SHALL be distinguishable by position and shape as well as colour, and any
drawn element SHALL meet the glyph contrast requirement against the cell's background in both the
light and dark themes.

#### Scenario: Markers are distinguishable without colour

- **WHEN** high, low and negative markers are all enabled
- **THEN** they are distinguishable by position and shape, not only by colour

#### Scenario: Contrast holds in both themes

- **WHEN** the sparkline's drawn elements are checked against the cell background
- **THEN** every pair meets the glyph contrast requirement in both themes

### Requirement: Sparkline operations are commands available headless

Creating, grouping, ungrouping, configuring, clearing and listing sparklines SHALL each be a
registered command with a headless path. Listing SHALL report each group's kind, cells, data
ranges, markers and scaling.

#### Scenario: Creating a group headless

- **WHEN** an automation client creates a sparkline group over a column of rows
- **THEN** the group exists with group scaling and is reported

#### Scenario: Listing reports the group's configuration

- **WHEN** an automation client lists a sheet's sparklines
- **THEN** each group's kind, cells, ranges, enabled markers and scaling mode are reported

### Requirement: Sparkline rendering is bounded and never panics

A sparkline SHALL impose a documented maximum point count, drawing a reported subsample beyond
it rather than refusing, and SHALL never panic on any data, including a range of errors,
infinities or a single point.

#### Scenario: Oversized range is subsampled and reported

- **WHEN** a sparkline's range exceeds the documented point count
- **THEN** a subsample is drawn and the group reports that subsampling occurred

#### Scenario: Single point draws without dividing by zero

- **WHEN** a sparkline's range contains exactly one value
- **THEN** it draws by the documented rule without panicking

#### Scenario: Pathological values are handled

- **WHEN** the range contains infinities and not-a-number values
- **THEN** those points are reported as unplottable and the rest draws

---

# Domain: `io/`

File formats, import and export, print layout, PDF. 6 capabilities, 43 requirements.

## `io/delimited-text`

*7 requirements · 23 scenarios · introduced by `file-formats-print-and-export`*

> Imports and exports comma- and tab-separated text, including the legacy Vietnamese encodings that
> a decade of exports from older systems still use, so a user does not meet mojibake where their own
> language should be.

### Requirement: Encoding is detected, reported and overridable

Importing delimited text SHALL detect the encoding, report which encoding it used, and let the
user choose a different one before committing the import. Detection SHALL cover UTF-8 with and
without a byte-order mark, UTF-16 with either byte order, the Windows Vietnamese code page, and
the legacy Vietnamese encodings still common in exported data.

#### Scenario: Byte-order mark is honoured and not imported

- **WHEN** a UTF-8 file beginning with a byte-order mark is imported
- **THEN** the encoding is reported as UTF-8 and the mark does not appear in the first cell

#### Scenario: Legacy Vietnamese encoding is detected

- **WHEN** a file written in a legacy Vietnamese encoding is imported
- **THEN** the Vietnamese text appears with correct diacritics and the detected encoding is
  reported

#### Scenario: User overrides a wrong guess

- **WHEN** detection is wrong and the user selects another encoding in the import preview
- **THEN** the preview re-decodes immediately and the import uses the chosen encoding

#### Scenario: Undecodable bytes are located, not silently replaced

- **WHEN** bytes cannot be decoded in the chosen encoding
- **THEN** the import reports their row and column and substitutes a replacement character, rather
  than failing silently or appearing clean

### Requirement: The delimiter and quoting rules are explicit

Import SHALL accept a chosen delimiter, SHALL detect a likely one to offer, and SHALL honour
quoting: a quoted field may contain the delimiter, a newline and doubled quotes. Export SHALL
quote a field whenever it contains the delimiter, a quote or a line break.

#### Scenario: Quoted field containing the delimiter

- **WHEN** a quoted field contains the delimiter character
- **THEN** it imports as one cell containing that character

#### Scenario: Quoted field containing a newline

- **WHEN** a quoted field spans two lines
- **THEN** it imports as one cell containing a line break

#### Scenario: Export quotes when it must

- **WHEN** a cell containing a comma, a quote and a line break is exported as comma-separated text
- **THEN** the field is quoted and its inner quote is doubled, and reimporting yields the original
  text

#### Scenario: Semicolon-delimited export under vi-VN

- **WHEN** a vi-VN user exports delimited text with the locale list separator
- **THEN** fields are separated by semicolons and the export result states the delimiter used

### Requirement: Columns are typed on import with a preview and per-column control

Import SHALL offer a preview in which each column's treatment can be set to text, number, date
with an order, or skipped, using the active locale's conventions by default. A column set to text
SHALL preserve leading zeros and long digit strings exactly.

#### Scenario: Leading zeros are preserved as text

- **WHEN** a column of Vietnamese phone numbers with leading zeros is set to text
- **THEN** every value keeps its leading zero and none is converted to a number

#### Scenario: Long digit strings are not rounded

- **WHEN** a column of nineteen-digit identifiers is set to text
- **THEN** each value is stored exactly, with no loss of digits

#### Scenario: Dates import in the chosen order

- **WHEN** a date column is set to day-month-year
- **THEN** ambiguous values are read in that order, regardless of the active locale

#### Scenario: Default typing follows the locale

- **WHEN** the preview opens under vi-VN with no per-column choices made
- **THEN** numbers are read with comma decimals and dates in day-month-year order

### Requirement: Import does not evaluate anything it reads

A field beginning with a character that would start a formula SHALL be imported as text unless the
user explicitly asks for formula interpretation. VietCell SHALL NOT evaluate imported content, and
SHALL NOT follow any address or command a field contains.

#### Scenario: Formula-looking field stays text by default

- **WHEN** a field begins with an equals sign
- **THEN** it is imported as text and nothing is evaluated

#### Scenario: Explicit formula interpretation is opt-in and reported

- **WHEN** the user enables formula interpretation in the preview
- **THEN** such fields are parsed as formulas and the import result states that interpretation was
  enabled

#### Scenario: Command-like content is inert

- **WHEN** an imported field contains text resembling a command or an external address
- **THEN** importing and displaying it causes no action

### Requirement: Export states what it cannot carry

Exporting delimited text loses formulas, formatting, charts, multiple sheets and annotations.
The export SHALL report exactly what was dropped and which sheet was written, and SHALL NOT
present itself as a full save.

#### Scenario: Export reports the losses

- **WHEN** a multi-sheet formatted workbook is exported as delimited text
- **THEN** the result names the sheet written and lists formulas, formatting and the other sheets
  as not carried

#### Scenario: Values, not formulas, are written

- **WHEN** a sheet of formulas is exported
- **THEN** the file contains the computed values under the cells' number formats, and the result
  says formulas were not carried

#### Scenario: Automation receives the same report

- **WHEN** an automation client exports the same workbook
- **THEN** its result carries the same list of what was dropped

### Requirement: Export encoding defaults to UTF-8 and is stated

Delimited export SHALL default to UTF-8, SHALL allow a byte-order mark to be included for tools
that need it, SHALL allow another encoding to be chosen, and SHALL state the encoding it used.
Characters the chosen encoding cannot represent SHALL be reported with their locations.

#### Scenario: Default export is UTF-8 and says so

- **WHEN** a workbook with Vietnamese text is exported with default settings
- **THEN** the file is UTF-8, the result states the encoding, and the text reimports unchanged

#### Scenario: Byte-order mark is available

- **WHEN** the user enables the byte-order mark for compatibility with another tool
- **THEN** the file begins with it and the result says so

#### Scenario: Unrepresentable characters are reported

- **WHEN** a legacy encoding is chosen that cannot represent some characters in the sheet
- **THEN** the export reports each affected cell rather than substituting silently

### Requirement: Delimited parsing is bounded and never panics

Import SHALL impose documented limits on line length, field length, field count per row and total
rows, and SHALL report an error naming the limit. No input SHALL cause a panic, an unbounded
allocation or a hang.

#### Scenario: Enormous single line is refused

- **WHEN** a file contains one line longer than the documented limit
- **THEN** the import fails naming the limit and no document is left half-built

#### Scenario: Hostile corpus is safe

- **WHEN** the hostile delimited corpus is imported — unterminated quotes, mixed line endings,
  embedded NUL bytes, a million columns, lone high bytes
- **THEN** each returns an error or imports with located warnings, and none panics or hangs

## `io/file-detection-and-recovery`

*7 requirements · 21 scenarios · introduced by `file-formats-print-and-export`*

> Works out what a file actually is before trusting its name, fails understandably on a damaged
> one, and gets a user's unsaved work back after a crash or a power cut.

### Requirement: Format is detected from content, not from the extension

Opening a file SHALL identify its format by inspecting its content, and SHALL use the extension
only as a tie-breaker. A mismatch between content and extension SHALL be reported.

#### Scenario: Mislabelled file opens by content

- **WHEN** a delimited text file is named with a spreadsheet extension
- **THEN** it is detected as delimited text, imported as such, and the mismatch is reported

#### Scenario: Extension-free file opens

- **WHEN** a file with no extension is opened
- **THEN** its format is detected from content and it opens

#### Scenario: Unrecognized content is refused clearly

- **WHEN** a file matches no supported format
- **THEN** the open fails saying the format was not recognized, naming what was inspected, rather
  than attempting a parse

### Requirement: A damaged file produces a clear report and loses nothing already open

A corrupt or truncated file SHALL fail with a message distinguishing corruption from an
unsupported format and from unsupported encryption. The failure SHALL leave any already-open
document untouched.

#### Scenario: Truncated file is identified as damaged

- **WHEN** a truncated package is opened
- **THEN** the result says the file appears damaged, naming where parsing stopped

#### Scenario: Three failure kinds are distinguishable

- **WHEN** a corrupt file, an unsupported format and an encrypted file are each opened through the
  command line
- **THEN** each produces a distinct message and exit status

#### Scenario: Open failure does not disturb the session

- **WHEN** an open fails for any reason while another document is open
- **THEN** that document, its selection and its history are unchanged

### Requirement: Partial recovery is offered where content survives

When a damaged file still contains readable content, VietCell SHALL offer to open what it could
read, clearly marked as a recovered partial document, and SHALL list what was lost. It SHALL NOT
present a recovered document as the original.

#### Scenario: Recoverable content is offered

- **WHEN** a damaged file's first two sheets are readable
- **THEN** the user is offered a recovered document containing them, with the loss listed

#### Scenario: Recovered document will not overwrite the original

- **WHEN** the user saves a recovered document
- **THEN** the save defaults to a new file, and overwriting the original requires an explicit
  confirmation

#### Scenario: Automation recovery is explicit

- **WHEN** an automation client opens a damaged file
- **THEN** the result reports the damage and does not return a document unless recovery was
  explicitly requested

### Requirement: Saving is atomic and never destroys the previous file on failure

A save SHALL write to a temporary location and replace the target only after the write and its
integrity check succeed. A failed save SHALL leave the previous file intact and report the
failure.

#### Scenario: Interrupted save leaves the old file

- **WHEN** a save is interrupted by a write error partway through
- **THEN** the original file is unchanged and the result reports the failure

#### Scenario: Written file is verified before replacing

- **WHEN** a save completes its write
- **THEN** the output is checked to be readable before it replaces the target

#### Scenario: Read-only target is reported before work begins

- **WHEN** the target file or its directory is not writable
- **THEN** the save fails early saying so, in the interface language

### Requirement: Unsaved work is recorded periodically and offered after a crash

VietCell SHALL record unsaved changes to a recovery location at a documented interval and on
documented events, and on the next start SHALL offer to restore any recovery data it finds,
identifying the document and the time of the last record.

#### Scenario: Recovery is offered after an abnormal exit

- **WHEN** VietCell starts after a previous run ended without saving
- **THEN** it lists the recoverable documents with their last-record times and offers to restore
  them

#### Scenario: Declining recovery does not delete the data immediately

- **WHEN** the user declines recovery
- **THEN** the recovery data is retained for the documented period, so the choice is reversible

#### Scenario: Successful save clears the recovery record

- **WHEN** a document is saved normally
- **THEN** its recovery record is removed

#### Scenario: Recovery data is written where the platform expects

- **WHEN** recovery data is written
- **THEN** it goes to the documented per-user application data location, not beside the user's
  file

### Requirement: Opening the same file twice is detected

Opening a file that is already open in this session SHALL activate the existing document rather
than opening a second copy. A file locked or in use by another application SHALL be reported, and
MAY be opened read-only at the user's choice.

#### Scenario: Second open activates the first

- **WHEN** an already-open file is opened again
- **THEN** its existing document is activated and no second copy appears

#### Scenario: File in use is reported with a read-only option

- **WHEN** a file is locked by another application
- **THEN** the result says so and offers to open a read-only copy

### Requirement: File paths are handled without assumption about the platform

Path handling SHALL work with Vietnamese characters and spaces in file and directory names, with
long paths on platforms that support them, and with paths that differ only in case on
case-insensitive filesystems. A path that cannot be used SHALL be reported with the reason.

#### Scenario: Vietnamese path opens and saves

- **WHEN** a workbook is saved to a directory whose name contains Vietnamese diacritics and
  spaces, then reopened from it
- **THEN** both operations succeed and the stored path is correct

#### Scenario: Case-insensitive collision is not a silent overwrite

- **WHEN** a save targets a name differing only in case from an existing file on a
  case-insensitive filesystem
- **THEN** the user is told it will replace that file, and must confirm

#### Scenario: Unusable path is explained

- **WHEN** a path exceeds the platform's limit or contains a character the platform forbids
- **THEN** the save fails naming the reason, in the interface language

## `io/foreign-format-import`

*7 requirements · 16 scenarios · introduced by `file-formats-print-and-export`*

> Opens the other spreadsheet formats people still send — the binary package format, the open
> document format and the older binary format — as data, so a user is not blocked by a file their
> colleague's tool produced, while being honest about what did not come across.

### Requirement: Foreign formats are imports, not round-trip formats

Each foreign format SHALL be readable. VietCell SHALL NOT claim to write it unless a change
implements writing, and a workbook opened from one SHALL be presented as needing a save in
VietCell's own format.

#### Scenario: Opening marks the document for conversion

- **WHEN** a file in a read-only foreign format is opened
- **THEN** the document is presented as requiring a save in the supported format, and a plain save
  offers that format rather than overwriting the original

#### Scenario: Writing an unimplemented format is refused

- **WHEN** a save is requested in a format VietCell can only read
- **THEN** the command fails saying that format cannot be written, in the interface language

### Requirement: Import carries data, structure and formatting where it can

Importing SHALL carry cell values, formulas where the format expresses them, sheet structure,
number formats, and cell formatting as far as the format and the model allow. Anything not
carried SHALL be reported with its location.

#### Scenario: Values and formulas arrive

- **WHEN** a workbook with formulas is imported from a foreign format
- **THEN** the formulas arrive as formulas and recalculate to the same values

#### Scenario: Unsupported element is located

- **WHEN** the file contains an element the import cannot carry
- **THEN** the result names the element and its sheet and location

#### Scenario: Vietnamese text survives the import

- **WHEN** a foreign-format file containing Vietnamese text is imported
- **THEN** the text arrives with correct diacritics, whatever internal encoding the format used

### Requirement: Each import states its coverage in documentation and at run time

For each foreign format, VietCell SHALL document what it reads and what it does not, and the
import result SHALL be consistent with that documentation. A format SHALL NOT be listed as
supported on the strength of opening the file without error.

#### Scenario: Documentation and behaviour agree

- **WHEN** the documented coverage for a format is compared against the import's reported
  capabilities
- **THEN** a test asserts they match

#### Scenario: Partial import is reported as partial

- **WHEN** an import carries the data but not the charts
- **THEN** the result is a partial outcome naming the charts, not a success

### Requirement: An unreadable region does not abort the whole import

When one sheet, one part or one record cannot be read, the import SHALL carry what it can, report
the unreadable region with its location, and leave the affected cells empty rather than failing
the whole file.

#### Scenario: One corrupt sheet does not lose the others

- **WHEN** a file's third sheet is unreadable
- **THEN** the other sheets import, the third is reported as unreadable, and the document opens

#### Scenario: Unreadable cells are empty and flagged

- **WHEN** a region of cells cannot be decoded
- **THEN** those cells are blank, the result names the region, and the interface shows the warning

### Requirement: Legacy text inside binary formats is decoded by its declared code page

A binary format that stores text in a code page SHALL have that code page honoured, including the
Vietnamese code page, and the import SHALL report the code page it used. An undeclared or
implausible code page SHALL be reported and overridable.

#### Scenario: Declared Vietnamese code page is used

- **WHEN** an older binary file declares the Vietnamese code page
- **THEN** its text decodes with correct diacritics and the code page is reported

#### Scenario: Implausible code page is reported

- **WHEN** the declared code page produces text that fails validation
- **THEN** the import reports the suspicion and offers an override rather than importing mojibake
  silently

### Requirement: Foreign-format parsing is bounded, hostile-input safe and never panics

Each importer SHALL impose documented limits on record count, record size, nesting and total
allocated memory, SHALL reject a file exceeding one with an error naming the limit, and SHALL
never panic, hang or over-allocate on any input.

#### Scenario: Malformed record stream is refused cleanly

- **WHEN** a binary file's record stream is truncated mid-record
- **THEN** the import reports the truncation with its offset and the session is unaffected

#### Scenario: Hostile foreign corpus is safe

- **WHEN** the hostile corpus for each foreign format is imported — cyclic references,
  self-referential records, absurd dimensions, negative lengths
- **THEN** each returns an error or imports with located warnings, and none panics or hangs

#### Scenario: Memory stays bounded on a hostile file

- **WHEN** a file declares dimensions far larger than its content
- **THEN** allocation follows the content, not the declaration, and the documented memory limit is
  not exceeded

### Requirement: Format support is discoverable

VietCell SHALL report, through the command line and the agent interface, which formats it can
read and which it can write, so a caller can decide before attempting an operation.

#### Scenario: Listing supported formats

- **WHEN** a client asks which formats are supported
- **THEN** it receives the read list and the write list separately

#### Scenario: Attempting an unsupported write is consistent with the listing

- **WHEN** a client attempts a write in a format absent from the write list
- **THEN** the failure matches what the listing implied

## `io/pdf-export`

*6 requirements · 17 scenarios · introduced by `file-formats-print-and-export`*

> Writes the paginated sheet to a PDF that anyone can open and that renders Vietnamese text
> correctly on a machine that has never seen the fonts, so a report can be sent rather than
> printed.

### Requirement: PDF output uses the same pagination as printing

PDF export SHALL use the print path's pagination, so the page count, page ranges, titles, headers
and footers match what printing produces for the same settings.

#### Scenario: Page ranges match

- **WHEN** a sheet is paginated and then exported to PDF with the same settings
- **THEN** the PDF's page count equals the reported page count and each page covers the reported
  range

#### Scenario: Headers and footers appear as in print

- **WHEN** headers and footers with fields are configured
- **THEN** the PDF shows them with the same field values printing would use

### Requirement: Fonts needed to render the text are embedded

The PDF SHALL embed the glyphs required by the text it contains, so Vietnamese characters with
stacked tone marks render correctly on a viewer with no matching font installed. A character for
which no glyph is available SHALL be reported with its cell rather than silently omitted.

#### Scenario: Vietnamese renders on a bare viewer

- **WHEN** a PDF containing Vietnamese text with tone marks is opened on a system without those
  fonts
- **THEN** the text renders correctly with every mark in place

#### Scenario: Text is extractable and searchable

- **WHEN** text is copied or searched in the exported PDF
- **THEN** the Vietnamese text comes back as the same characters the cells hold

#### Scenario: Missing glyph is reported, not dropped

- **WHEN** a character has no glyph in any available font
- **THEN** the export result names the cell and the character, and the outcome is not a plain
  success

#### Scenario: Only needed glyphs are embedded

- **WHEN** a document uses a small subset of a large font
- **THEN** the embedded font is subset, and the file size reflects the subset

### Requirement: Visual content is drawn as vectors where it is vector

Cell borders, fills, charts, sparklines and shapes SHALL be written as vector drawing operations
rather than rasterized, so the output scales. Images SHALL be embedded in a documented set of
formats without re-encoding when the format is already supported.

#### Scenario: A chart stays sharp when magnified

- **WHEN** a PDF containing a chart is magnified
- **THEN** the chart's lines and text remain sharp

#### Scenario: An embedded image is not re-encoded

- **WHEN** a sheet contains an image in a supported format
- **THEN** the PDF embeds it without re-encoding, which a byte comparison demonstrates

#### Scenario: Conditional formatting visuals are drawn

- **WHEN** a range with data bars and icon sets is exported
- **THEN** the bars and icons appear in the output

### Requirement: Export is deterministic and reproducible

Exporting the same workbook with the same settings SHALL produce byte-identical output. Any
inherently varying content, such as a timestamp, SHALL be either omitted or taken from an explicit
input.

#### Scenario: Two exports are identical

- **WHEN** an unchanged workbook is exported twice with the same settings
- **THEN** the two files are byte-identical

#### Scenario: Timestamps come from an input

- **WHEN** a creation timestamp would be written
- **THEN** it is taken from an explicit parameter or omitted, so determinism holds

### Requirement: Export is available headless and reports its outcome

PDF export SHALL be a registered command available from the command line and the agent interface,
writing to a caller-supplied destination, and SHALL report the page count, the file size and any
warnings.

#### Scenario: Export from the command line

- **WHEN** a user exports a workbook to PDF from the command line
- **THEN** the file is written and the page count and warnings are reported

#### Scenario: Export in the browser build

- **WHEN** the browser build exports to PDF
- **THEN** the bytes are produced the same way and handed to the user, with no filesystem
  dependency in the writer

#### Scenario: Unwritable destination is reported first

- **WHEN** the destination cannot be written
- **THEN** the command fails early saying so, before rendering

### Requirement: The PDF writer is bounded and never panics

The writer SHALL impose documented limits on page count, embedded image size and total output
size, SHALL report an error naming the limit when exceeded, and SHALL never panic on any workbook
it is given, including one with pathological content.

#### Scenario: Oversized export is refused with a named limit

- **WHEN** an export would exceed the documented page count limit
- **THEN** it fails naming the limit rather than producing a partial file

#### Scenario: Pathological content does not panic

- **WHEN** the hostile workbook corpus is exported — enormous row heights, thousands of shapes,
  deeply clipped content, text with dense combining marks
- **THEN** each export succeeds or returns an error, and none panics

#### Scenario: A failed export leaves no partial file

- **WHEN** an export fails partway
- **THEN** no partial file remains at the destination

## `io/print-layout`

*8 requirements · 24 scenarios · introduced by `close-feature-matrix-quick-wins-2`*

> Decides how a sheet becomes pages — paper, margins, scaling, what repeats at the top of each page
> — so a printed or exported report looks the way a Vietnamese office expects, on A4.

### Requirement: Page setup is stored per sheet with Vietnamese defaults

Each sheet SHALL store its paper size, orientation, margins, centring, scaling, print quality and
first page number. A new workbook SHALL default to A4 paper when the active locale is vi-VN, and
the default SHALL come from the locale rather than being hard-coded.

#### Scenario: A4 is the default under vi-VN

- **WHEN** a new workbook is created with the data locale set to vi-VN
- **THEN** its sheets default to A4 paper

#### Scenario: Paper size list includes the sizes in use

- **WHEN** the paper size list is shown
- **THEN** it includes the ISO A series and the North American sizes, each with its dimensions

#### Scenario: Settings are per sheet

- **WHEN** one sheet is set to landscape and another is left portrait
- **THEN** each prints in its own orientation

### Requirement: Scaling fits content by percentage or by page count

Scaling SHALL support a percentage and a fit-to-pages mode specifying a maximum width and height
in pages, with either dimension left unconstrained. The effective scale SHALL be reported so the
user knows what was applied.

#### Scenario: Fit to one page wide

- **WHEN** fit-to-pages is set to one page wide with height unconstrained
- **THEN** the content is scaled so no page break falls inside a column, and the effective
  percentage is reported

#### Scenario: Scaling below the legible limit is reported

- **WHEN** fitting would require a scale below the documented minimum
- **THEN** the minimum is applied and the result reports that the content will not fit

#### Scenario: Percentage scaling is exact

- **WHEN** a percentage is set
- **THEN** pagination reflects exactly that percentage

### Requirement: The printed area is defined by a print area or the used range

A sheet SHALL support one or more print areas; with none set, the used range SHALL be printed.
Hidden rows and columns SHALL NOT print. An empty print area SHALL produce a clear result rather
than a blank page.

#### Scenario: Print area limits the output

- **WHEN** a print area is set to a subset of the sheet
- **THEN** only that range paginates

#### Scenario: Multiple areas print as separate page groups

- **WHEN** two non-adjacent print areas are set
- **THEN** each paginates separately, in a documented order

#### Scenario: Nothing to print is reported

- **WHEN** the print area is empty
- **THEN** the command reports that there is nothing to print rather than emitting a blank page

### Requirement: Title rows and columns repeat on every page

A sheet SHALL support rows to repeat at the top and columns to repeat at the left of every page.
Repeated titles SHALL NOT be counted twice when they fall inside the printed range.

#### Scenario: Header row repeats

- **WHEN** a header row is set to repeat and the content spans three pages
- **THEN** that row appears at the top of all three

#### Scenario: Title inside the range is not duplicated

- **WHEN** the repeating row is itself inside the print area
- **THEN** it appears once as content on its own page and once as a title on the others

### Requirement: Page order and page breaks are controllable

A sheet SHALL support down-then-over and over-then-down page order, manual page breaks on rows
and columns, and the removal of all manual breaks. Automatic breaks SHALL be recomputed when
scaling, paper or content changes.

#### Scenario: Page order changes the sequence

- **WHEN** a wide and tall sheet is printed in each order
- **THEN** the page sequence differs as documented

#### Scenario: Manual break forces a new page

- **WHEN** a manual row break is inserted
- **THEN** pagination starts a new page at that row

#### Scenario: Breaks are recomputed after a scale change

- **WHEN** scaling changes
- **THEN** automatic breaks are recomputed and manual breaks are preserved

### Requirement: Headers and footers support fields and translated presets

Headers and footers SHALL have left, centre and right sections, support fields for page number,
page count, date, time, file name, sheet name and path, and offer preset combinations. Field
values SHALL format through the active locale; preset names SHALL be translated.

#### Scenario: Date field uses locale format

- **WHEN** a footer contains the date field and the data locale is vi-VN
- **THEN** the printed date is in day-month-year order

#### Scenario: Page numbering respects the first page number

- **WHEN** the first page number is set to 5
- **THEN** the page-number field begins at 5 and the page-count field reflects the total printed
  pages

#### Scenario: Preset names are translated

- **WHEN** the header presets are listed with the interface language set to Vietnamese
- **THEN** their names are Vietnamese

#### Scenario: Long Vietnamese header text does not overlap

- **WHEN** a header's three sections together exceed the page width with Vietnamese text
- **THEN** the sections are elided or wrapped as documented rather than overlapping

### Requirement: Printed extras are optional and explicit

Printing SHALL offer gridlines, row and column headings, black-and-white, draft quality, and the
placement of comments and cell errors — printed as displayed, at the end, or not at all — each
stored per sheet.

#### Scenario: Gridlines are off by default

- **WHEN** a new sheet is printed without changing settings
- **THEN** gridlines do not print

#### Scenario: Errors can print as blank

- **WHEN** cell errors are set to print as blank
- **THEN** erroring cells appear empty in the output and their values are unchanged

#### Scenario: Comments can print at the end

- **WHEN** comments are set to print at the end of the sheet
- **THEN** they appear after the content with their cell references

### Requirement: Pagination is deterministic, headless and reportable

Pagination SHALL be computed by the engine with no interface involvement, SHALL be identical for
the same inputs, and SHALL be reportable: a command SHALL return the page count and each page's
cell range, so a caller can check layout without rendering.

#### Scenario: Page count is available headless

- **WHEN** an automation client asks for a sheet's pagination
- **THEN** it receives the page count and each page's range

#### Scenario: Pagination is reproducible

- **WHEN** the same sheet is paginated twice with identical settings
- **THEN** the results are identical

#### Scenario: Pagination accounts for the rendered text

- **WHEN** a sheet contains Vietnamese text whose tone marks increase line height
- **THEN** row heights used for pagination reflect the rendered height, so no line is clipped

## `io/spreadsheet-package`

*8 requirements · 24 scenarios · introduced by `close-feature-matrix-quick-wins`*

> Reads and writes the packaged XML spreadsheet format that is the common currency of file
> exchange, so a workbook VietCell saves opens correctly elsewhere and a workbook written elsewhere
> opens here without losing what it carried.

### Requirement: Both conformance forms are read; one is written

VietCell SHALL read the format in both its transitional and strict conformance forms, and SHALL
write one documented form. The open result SHALL report which form a file used.

#### Scenario: Strict-form file opens

- **WHEN** a file written in the strict conformance form is opened
- **THEN** it opens with its content intact and the result reports the strict form

#### Scenario: Transitional-form file opens

- **WHEN** a file written in the transitional form is opened
- **THEN** it opens with its content intact and the result reports the transitional form

#### Scenario: Saved form is documented

- **WHEN** VietCell saves a workbook
- **THEN** the written form is the documented one, and the documentation states which

### Requirement: Everything the model carries round-trips

A workbook saved by VietCell and reopened SHALL be equivalent in every modelled property: cell
values and formulas, styles and number formats, sheet structure, row and column attributes,
frozen panes and outlines, defined names, tables, conditional formatting, validation,
annotations, protection flags, and the authoring locale.

#### Scenario: Round trip preserves the model

- **WHEN** a workbook exercising every modelled property is saved and reopened
- **THEN** a structural comparison reports no difference

#### Scenario: Vietnamese text and names survive

- **WHEN** a workbook with Vietnamese sheet names, defined names, table column labels and cell
  text is saved and reopened
- **THEN** every string is unchanged, including its diacritics

#### Scenario: Formulas are written in the interchange form

- **WHEN** a workbook whose formulas were entered under vi-VN is saved
- **THEN** the stored formulas use the interchange separators, so another application reads them
  correctly

#### Scenario: Two saves are byte-identical

- **WHEN** an unchanged workbook is saved twice
- **THEN** the two files are byte-identical

### Requirement: Parts VietCell does not model are preserved, not dropped

A part of the package that VietCell does not model SHALL be carried through a round trip
unchanged where the format allows, and the open result SHALL report which parts are being
preserved opaquely rather than understood.

#### Scenario: Unmodelled part survives a round trip

- **WHEN** a file containing a part VietCell does not model is opened and saved
- **THEN** that part is present in the output unchanged, and the open result named it as preserved

#### Scenario: Preservation that is impossible is reported as loss

- **WHEN** an edit makes an unmodelled part inconsistent with the workbook, so it cannot be
  preserved
- **THEN** the save result reports the loss, naming the part, rather than dropping it silently

#### Scenario: Macro content is preserved without execution

- **WHEN** a file containing macro code is opened and saved
- **THEN** the macro content is carried through, is not executed, and the open result reports its
  presence

### Requirement: What cannot be carried is reported, never silently lost

Opening a file SHALL report every element VietCell could not read or model, naming the sheet and
cell or object where possible. Saving SHALL report every element it could not write. Neither
SHALL be presented as plain success.

#### Scenario: Unsupported feature is named on open

- **WHEN** a file uses a feature VietCell does not implement
- **THEN** the open result lists it with its location, and the interface shows the list

#### Scenario: Automation receives the warnings

- **WHEN** an automation client opens the same file
- **THEN** its result carries the same warning list

#### Scenario: A lossy save warns before overwriting

- **WHEN** saving would lose content that the open result flagged
- **THEN** the user is warned and must confirm, and an automation save reports the loss in its
  result

### Requirement: Reading is lenient; writing is conformant

The reader SHALL accept files that deviate from the specification where the deviation is
unambiguous, reporting each deviation as a warning. The writer SHALL produce output that
conforms, and SHALL NOT reproduce a deviation it read.

#### Scenario: A common deviation is accepted with a warning

- **WHEN** a file written by another application deviates from the specification in a way whose
  intent is unambiguous
- **THEN** it opens, and the deviation is reported as a warning

#### Scenario: An ambiguous deviation is refused

- **WHEN** a deviation could mean two different things
- **THEN** the affected content is reported as unreadable rather than guessed

#### Scenario: Output conforms regardless of input

- **WHEN** a file containing a deviation is opened and saved
- **THEN** the output conforms, and a validator reports no violation

### Requirement: Reading operates on bytes with no filesystem assumption

The reader and writer SHALL work on byte slices and streams, with no dependency on a filesystem
or a platform path API, so the same code serves the desktop, the command line and the browser
build.

#### Scenario: The browser build opens a file

- **WHEN** a workbook is opened in the browser build from bytes the user supplied
- **THEN** it opens exactly as in the desktop build, with the same warnings

#### Scenario: No filesystem access from the format crate

- **WHEN** the layer check inspects the format crate's dependencies
- **THEN** it reports no filesystem or path-API dependency

### Requirement: Reading is bounded, hostile-input safe and never panics

The reader SHALL impose documented limits on package entry count, uncompressed size, compression
ratio, XML nesting depth and entity expansion, and SHALL reject a file exceeding one with an error
naming the limit. No file SHALL cause a panic, an unbounded allocation, or an infinite loop.

#### Scenario: Compression bomb is refused

- **WHEN** a package whose uncompressed size vastly exceeds its compressed size is opened
- **THEN** it is refused with an error naming the ratio limit, and memory use stays bounded

#### Scenario: Entity expansion is refused

- **WHEN** a part declares recursively expanding entities
- **THEN** the read fails naming the expansion limit

#### Scenario: Hostile corpus is safe

- **WHEN** the hostile-file corpus is opened — truncated packages, cyclic relationships,
  mislabelled parts, enormous attribute values, deeply nested XML
- **THEN** each returns an error or opens with warnings, and none panics or hangs

#### Scenario: A rejected file leaves the session usable

- **WHEN** a file is refused for exceeding a limit
- **THEN** no document is opened, the session is unaffected, and the message names the limit

### Requirement: Encrypted files are identified and refused honestly

A password-protected or encrypted file SHALL be identified as such and refused with a message
saying VietCell cannot open it yet. It SHALL NOT be reported as corrupt, and VietCell SHALL NOT
attempt to circumvent the protection.

#### Scenario: Encrypted file is named as encrypted

- **WHEN** an encrypted workbook is opened
- **THEN** the result says the file is password-protected and unsupported, in the interface
  language

#### Scenario: It is not misreported as corrupt

- **WHEN** the same file is opened through the command line
- **THEN** the exit status and message identify it as unsupported encryption, distinct from a
  corrupt file

---

# Domain: `analysis/`

PivotTables, what-if, solver, data tools. 4 capabilities, 34 requirements.

## `analysis/data-tools`

*7 requirements · 26 scenarios · introduced by `add-auto-filter-and-outline`*

> The small operations that turn messy data into usable data — splitting a column, dropping
> duplicates, consolidating ranges, subtotalling an outline — specified so each one says exactly
> what it changed and what it could not.

### Requirement: Text to columns splits by delimiter or fixed width

Splitting SHALL accept a chosen delimiter with optional consecutive-delimiter collapsing and a
text qualifier, or fixed column positions, with a preview and per-column typing identical to the
delimited-text import. It SHALL report how many columns it will need before overwriting anything.

#### Scenario: Overwrite is reported before it happens

- **WHEN** a split would need more columns than are empty to the right
- **THEN** the user is told how many cells will be overwritten and must confirm, and an automation
  call fails unless overwriting was requested

#### Scenario: Qualified field keeps its delimiter

- **WHEN** a field is wrapped in the text qualifier and contains the delimiter
- **THEN** it becomes one cell containing that character

#### Scenario: Column typing preserves leading zeros

- **WHEN** a resulting column is typed as text
- **THEN** Vietnamese phone numbers in it keep their leading zeros

#### Scenario: Fixed-width split respects character positions

- **WHEN** fixed positions are set over Vietnamese text
- **THEN** the split happens at character positions, not byte positions

### Requirement: Duplicate removal compares chosen columns and reports counts

Removing duplicates SHALL compare a chosen set of columns, keep the first occurrence in the
current order, and report how many rows were removed and how many remain. Comparison SHALL use
the locale's case-insensitive, diacritic-sensitive text equality.

#### Scenario: Counts are reported

- **WHEN** duplicates are removed from a range
- **THEN** the result reports the number removed and the number of unique rows remaining

#### Scenario: Case-insensitive comparison

- **WHEN** two rows differ only in the letter case of a compared Vietnamese column
- **THEN** they are treated as duplicates

#### Scenario: Diacritics distinguish rows

- **WHEN** two rows differ only by a Vietnamese diacritic in a compared column
- **THEN** they are not duplicates, consistent with the diacritic-sensitive default

#### Scenario: Removal is one undo step

- **WHEN** a removal of two hundred rows is undone
- **THEN** every removed row returns in its original position

### Requirement: Consolidation combines several ranges by position or by label

Consolidation SHALL combine several source ranges, aligning them by position or by matching row
and column labels, applying a chosen aggregation, with an option to link to the sources. A label
present in some sources and not others SHALL appear with the sources that have it and SHALL be
reported.

#### Scenario: Consolidation by label aligns different orders

- **WHEN** two ranges have the same Vietnamese row labels in different orders and are consolidated
  by label
- **THEN** each label's values are combined correctly regardless of order

#### Scenario: A label missing from one source is reported

- **WHEN** a label appears in only one of three sources
- **THEN** its row shows the contribution of that source and the result reports the partial
  coverage

#### Scenario: Linked consolidation updates

- **WHEN** consolidation is created with links and a source value changes
- **THEN** the consolidated result updates on recalculation

#### Scenario: Non-numeric cells are reported, not coerced

- **WHEN** a source range contains text where a number is expected
- **THEN** those cells are excluded and reported with their locations

### Requirement: Outline subtotals insert aggregate rows and group them

Subtotalling SHALL sort or assume sorted data, insert a subtotal row at each change of a chosen
grouping column, apply a chosen aggregation to chosen value columns, add a grand total, and create
an outline so the detail can be collapsed. Replacing existing subtotals SHALL be an explicit
choice.

#### Scenario: Subtotal rows appear at group changes

- **WHEN** subtotals are applied on a sorted Vietnamese category column
- **THEN** a subtotal row appears after each category with translated captions and a grand total
  at the end

#### Scenario: Outline collapses the detail

- **WHEN** the resulting outline is collapsed to the subtotal level
- **THEN** only subtotal and grand total rows are visible

#### Scenario: Subtotals exclude hidden detail where documented

- **WHEN** the aggregation is one documented to respect hidden rows and some detail is hidden
- **THEN** the subtotal reflects only visible rows, and the behaviour is documented

#### Scenario: Unsorted data is reported

- **WHEN** subtotals are applied to data not sorted by the grouping column
- **THEN** the user is warned that groups will repeat, and an automation call reports it

### Requirement: Pattern fill infers a transformation and reports its confidence

A pattern fill SHALL infer a text transformation from one or more worked examples and apply it to
the remaining rows, SHALL report which rows it filled and which it could not, and SHALL leave
unfilled rows empty rather than guessing. It SHALL be undoable as one step.

#### Scenario: A consistent pattern fills

- **WHEN** two examples show a full name split to a given name and the data is consistent
- **THEN** the remaining rows are filled and the result reports how many

#### Scenario: Rows that do not match are left empty and reported

- **WHEN** some rows do not fit the inferred pattern
- **THEN** those rows are left empty and the result names them

#### Scenario: No inferable pattern is refused

- **WHEN** the examples admit no consistent transformation
- **THEN** the command fails saying no pattern could be inferred, and nothing is written

#### Scenario: Vietnamese text is handled by character

- **WHEN** the pattern involves taking a number of leading characters from Vietnamese text
- **THEN** the transformation operates on characters, keeping diacritics intact

### Requirement: Range and table conversion preserves content

Converting a range to a table SHALL create a table over it, detecting a header row with the
detection reported. Converting a table back to a range SHALL keep the values, the resolved
formatting and the formulas, replacing structured references with equivalent range references and
reporting the rewrite.

#### Scenario: Header detection is reported

- **WHEN** a range is converted to a table
- **THEN** whether a header row was detected is reported and can be overridden before confirming

#### Scenario: Structured references are rewritten on conversion back

- **WHEN** a table referenced by structured references is converted to a range
- **THEN** those formulas are rewritten to equivalent range references in one undo step, and the
  result reports how many were rewritten

#### Scenario: Formatting is preserved as resolved formats

- **WHEN** a banded table is converted to a range
- **THEN** the resulting cells keep their appearance as ordinary formatting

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

## `analysis/pivot-filter-surfaces`

*7 requirements · 22 scenarios · introduced by `pivot-tables-and-analysis`*

> Gives a pivot report visible, clickable filters — buttons for a field's items and a scrollable
> date range — that can drive several pivot tables at once, so a dashboard filters as a whole.

### Requirement: A filter surface is an object bound to one or more pivot tables

A slicer or a timeline SHALL be an object on a sheet, bound to a named field and connected to one
or more pivot tables sharing a cache for that field. Changing its selection SHALL filter every
connected pivot table.

#### Scenario: One slicer filters two pivot tables

- **WHEN** a slicer is connected to two pivot tables and an item is deselected
- **THEN** both pivot tables recompute without that item

#### Scenario: Connections are listed and editable

- **WHEN** an automation client reads a slicer
- **THEN** it receives the bound field and the list of connected pivot tables

#### Scenario: Disconnecting leaves the pivot table unfiltered by it

- **WHEN** a pivot table is disconnected from a slicer
- **THEN** that pivot table no longer responds to the slicer and its other filters remain

### Requirement: A slicer shows a field's items as selectable buttons

A slicer SHALL list the distinct items of its field, in the active locale's collation order,
with multiple selection, a clear-filter action, and a visible indication of items that have no
records under the other active filters.

#### Scenario: Vietnamese items are listed in collation order

- **WHEN** a slicer is created on a field of Vietnamese place names
- **THEN** its buttons are ordered by Vietnamese alphabetical order

#### Scenario: Items with no data are marked

- **WHEN** another filter leaves some of this field's items with no records
- **THEN** those buttons are marked as having no data, and whether they are shown or hidden follows
  the slicer's setting

#### Scenario: Clearing restores every item

- **WHEN** the clear-filter action is used
- **THEN** every item is selected and the connected pivot tables show all records

#### Scenario: Deselecting every item is reported

- **WHEN** the user deselects all items
- **THEN** the connected pivot tables show the documented empty result and report that the filter
  excludes everything, rather than appearing broken

### Requirement: A timeline filters a date field by period

A timeline SHALL be bound to a date field and SHALL filter by a contiguous range at a chosen
granularity — years, quarters, months or days — with the granularity switchable and the selected
range adjustable.

#### Scenario: Selecting months filters the range

- **WHEN** a timeline at month granularity selects three consecutive months
- **THEN** the connected pivot tables include only records in those months

#### Scenario: Granularity change keeps the covered range

- **WHEN** the granularity changes from months to quarters
- **THEN** the selection covers the quarters containing the previously selected months, and the
  change is reported

#### Scenario: Vietnamese period labels

- **WHEN** a timeline is displayed with the interface language and data locale set to Vietnamese
- **THEN** its period labels use Vietnamese month and quarter naming

#### Scenario: A non-date field is refused

- **WHEN** a timeline is created on a field whose cached values are not dates
- **THEN** the command fails saying a date field is required, in the interface language

### Requirement: The report filter area filters without a separate object

A pivot table SHALL support fields in a filter area, selectable from a list with single or
multiple selection, and SHALL be able to produce one copy of the report per filter item on
separate sheets.

#### Scenario: Filter field restricts the report

- **WHEN** a field in the filter area is set to one item
- **THEN** the report shows only records with that item

#### Scenario: Report per item produces separate outputs

- **WHEN** the show-pages action is used on a filter field
- **THEN** one sheet per item is produced, each with the report filtered to that item, and the
  result reports how many were created

#### Scenario: Multiple selection is indicated

- **WHEN** several items are selected in a filter field
- **THEN** the interface indicates that multiple items are selected rather than showing one

### Requirement: Filter surfaces are objects and follow the object rules

A slicer and a timeline SHALL obey the visual object requirements: anchoring, geometry, z-order,
grouping, alternative text, and adjustment by structural edits. Their colours SHALL come from
theme tokens.

#### Scenario: Anchoring applies

- **WHEN** rows are inserted above a slicer anchored to cells
- **THEN** it moves by the inserted height

#### Scenario: Alternative text is required and reportable

- **WHEN** the accessibility check runs
- **THEN** a slicer without alternative text is listed with its sheet and position

#### Scenario: Theme change restyles the surface

- **WHEN** the workbook theme changes
- **THEN** the slicer's and timeline's colours change with it unless explicitly overridden

### Requirement: Filter surfaces are fully keyboard operable

A slicer's buttons and a timeline's range SHALL be reachable and operable by keyboard with no
focus trap, each control exposing its role, its translated name and its selected state, and the
resulting filter change SHALL be announced.

#### Scenario: Keyboard selection works

- **WHEN** a user moves focus into a slicer and toggles items with the keyboard
- **THEN** the selection changes and focus never becomes trapped

#### Scenario: State is exposed

- **WHEN** assistive technology inspects a slicer button
- **THEN** it reports the button's role, its translated name and whether it is selected

#### Scenario: Filter change is announced

- **WHEN** a keyboard selection changes the filter
- **THEN** the change is announced through a live region

### Requirement: Filter surface operations are commands available headless

Creating, connecting, disconnecting, selecting, clearing, configuring and listing slicers and
timelines SHALL each be a registered command with a headless path, and selection state SHALL be
readable and settable without the interface.

#### Scenario: Setting a slicer selection headless

- **WHEN** an automation client sets a slicer's selected items
- **THEN** the connected pivot tables recompute and the result reports the new selection

#### Scenario: Reading a timeline's range

- **WHEN** an automation client reads a timeline
- **THEN** it receives the bound field, the granularity and the selected range

## `analysis/pivot-tables`

*12 requirements · 40 scenarios · introduced by `add-pivot-tables`*

> Summarizes a list of records into a cross-tabulated report that can be rearranged by moving
> fields, so a user answers questions about their data by dragging rather than by writing formulas.

### Requirement: A pivot table reads a cached snapshot of its source

A pivot table SHALL be built from a cache taken from a range or a table in the workbook. The cache
SHALL hold the source's field names and values, and the pivot table SHALL be computed from the
cache rather than from the live source, so the report is stable until refreshed.

#### Scenario: Source change does not alter the report until refresh

- **WHEN** a value in the source range is changed
- **THEN** the pivot table's output is unchanged until it is refreshed

#### Scenario: Refresh picks up the change

- **WHEN** the pivot table is refreshed
- **THEN** its output reflects the current source

#### Scenario: Stale state is visible

- **WHEN** the source has changed since the last refresh
- **THEN** the pivot table is reported as stale in the interface and in automation results

#### Scenario: Vietnamese field names are preserved

- **WHEN** the source's header row holds Vietnamese labels with diacritics
- **THEN** the cache holds those labels unchanged and they appear as field names

### Requirement: Fields are assigned to four areas

Each source field SHALL be assignable to the row area, the column area, the values area, or the
filter area, with an order within each area. A field MAY appear in the values area more than once
with different aggregations.

#### Scenario: Moving a field rearranges the report

- **WHEN** a field is moved from the row area to the column area
- **THEN** the report is recomputed with that field across the top

#### Scenario: One field aggregated twice

- **WHEN** a numeric field is added to the values area twice, as a sum and as an average
- **THEN** both columns appear with distinct, translated default captions

#### Scenario: Field order within an area is honoured

- **WHEN** two row fields are reordered
- **THEN** the report's nesting order changes accordingly

### Requirement: Aggregation functions are declared per value field

A value field SHALL declare its aggregation from a documented set — at least sum, count, count of
numbers, average, maximum, minimum, product, standard deviation and variance in both sample and
population forms. The default for a field SHALL be documented and SHALL depend on whether the
field's values are numeric.

#### Scenario: Numeric field defaults to sum

- **WHEN** a field whose cached values are all numeric is added to the values area
- **THEN** its aggregation defaults to sum

#### Scenario: Text field defaults to count

- **WHEN** a field containing text is added to the values area
- **THEN** its aggregation defaults to count

#### Scenario: Blanks and text are excluded from numeric aggregation

- **WHEN** a value field containing numbers, blanks and text is summed
- **THEN** only the numbers contribute, consistent with the function library's range rules

#### Scenario: An error in the source is reported, not aggregated

- **WHEN** the source contains an error value in an aggregated field
- **THEN** the affected cell reports the error rather than silently skipping it

### Requirement: Subtotals and grand totals are computed from the source, not from displayed values

Subtotals and grand totals SHALL be computed by applying the aggregation to the underlying records,
not by summing the displayed subtotals. Each row and column field SHALL have independently
togglable subtotals, and grand totals SHALL be independently togglable for rows and columns.

#### Scenario: Average grand total is not an average of averages

- **WHEN** a value field aggregated as an average has a grand total
- **THEN** the grand total is the average over all records, which differs from the average of the
  displayed subtotals

#### Scenario: Subtotals are togglable per field

- **WHEN** subtotals are turned off for an outer row field
- **THEN** its subtotal rows disappear and the inner field's remain

#### Scenario: Multiple subtotal functions per field

- **WHEN** a row field is set to show both a sum and a count subtotal
- **THEN** both subtotal rows appear, with translated captions

### Requirement: Items can be sorted, manually ordered and filtered

Row and column items SHALL be sortable ascending or descending by their label using the active
locale's collation, or by a value field, and SHALL support a manual order the user sets. Items
SHALL be individually includable and excludable, and a label or value filter SHALL be applicable
per field.

#### Scenario: Vietnamese labels sort by locale collation

- **WHEN** a row field of Vietnamese place names is sorted ascending under vi-VN
- **THEN** the order follows Vietnamese alphabetical order

#### Scenario: Sorting by a value field reorders items

- **WHEN** row items are sorted descending by a value column
- **THEN** the item with the largest value appears first

#### Scenario: Manual order survives a refresh

- **WHEN** items are manually reordered and the pivot table is refreshed with the same items
  present
- **THEN** the manual order is preserved

#### Scenario: A new item after refresh is placed and reported

- **WHEN** a refresh introduces an item that was not in the manual order
- **THEN** it is placed by the documented rule and the refresh result reports the new item

### Requirement: Values can be displayed as a share or a difference

A value field SHALL support display variants computed from the aggregated results — percentage of
the grand total, of a row, of a column, of a parent, a running total, a rank, and a difference
from a chosen item — in addition to its raw aggregation.

#### Scenario: Percentage of column total

- **WHEN** a value field is shown as a percentage of its column total
- **THEN** each cell shows its share and the column's cells sum to one hundred percent

#### Scenario: Running total accumulates in the item order

- **WHEN** a value field is shown as a running total over a row field
- **THEN** each cell is the accumulation in the field's current item order

#### Scenario: Division by a zero base is reported

- **WHEN** a percentage display's base aggregates to zero
- **THEN** the cell reports the division error rather than showing zero or blank

### Requirement: Dates and numbers can be grouped into bands

A date field SHALL be groupable by year, quarter, month, week and day, with several levels at
once; a numeric field SHALL be groupable into equal-width bands with a chosen start, end and
width. A value that cannot be grouped SHALL be placed in a reported other band rather than
dropped.

#### Scenario: Date grouping creates levels

- **WHEN** a date field is grouped by year and month
- **THEN** two row levels appear, with Vietnamese month names under vi-VN

#### Scenario: Ungroupable values are reported

- **WHEN** a date field's cached values include text that is not a date
- **THEN** those records are placed in a reported other band and the grouping result names them

#### Scenario: Numeric bands use the stated width

- **WHEN** a numeric field is grouped from zero in bands of one hundred
- **THEN** the item labels show the band ranges formatted through the active locale

### Requirement: Calculated fields and items are formulas over the cache

A pivot table SHALL support a calculated field, defined by a formula over its other fields, and a
calculated item, defined by a formula over a field's other items. Their formulas SHALL be
evaluated against the aggregated values, and the evaluation basis SHALL be documented.

#### Scenario: Calculated field computes per cell

- **WHEN** a calculated field divides one value field by another
- **THEN** each cell shows the quotient of that cell's aggregated values, not the aggregate of
  per-record quotients

#### Scenario: Calculated item combines items

- **WHEN** a calculated item sums two items of a row field
- **THEN** a new row appears with their combined values and the original items remain

#### Scenario: A calculated field referring to a missing field is reported

- **WHEN** a calculated field's formula refers to a field no longer in the cache
- **THEN** the field is reported as broken and its cells show the unknown-name error

### Requirement: Layout form, blank handling and formatting are configurable

A pivot table SHALL support compact, outline and tabular layout forms, repeated item labels,
blank rows between groups, a text to show for empty cells and for error cells, and whether to
preserve cell formatting on refresh.

#### Scenario: Layout form changes the row structure

- **WHEN** the layout is switched from compact to tabular
- **THEN** each row field occupies its own column

#### Scenario: Empty-cell text is used

- **WHEN** a custom text is set for empty cells
- **THEN** cells with no records show that text rather than being blank

#### Scenario: Formatting is preserved across a refresh

- **WHEN** preserve-formatting is enabled and the pivot table is refreshed
- **THEN** manually applied cell formats remain

### Requirement: Drilling to the source rows is available

A pivot table SHALL be able to produce the source records behind a given result cell, written to a
new sheet or returned to a caller, and SHALL report when the cache no longer matches the live
source so the drill may be stale.

#### Scenario: Drill produces the contributing records

- **WHEN** a user drills into a result cell
- **THEN** the records that contributed to it are produced with the cache's field names as headers

#### Scenario: Stale cache is flagged on drill

- **WHEN** the source has changed since the last refresh and a drill is requested
- **THEN** the result is produced from the cache and reported as potentially stale

#### Scenario: Drill is available headless

- **WHEN** an automation client requests a drill for a cell
- **THEN** it receives the contributing records

### Requirement: Pivot tables follow structural edits and report conflicts

A pivot table's source range, its own output range and its cache SHALL be adjusted by structural
edits. A pivot table whose output would overlap another pivot table or existing content SHALL
refuse to refresh and report the conflict rather than overwriting.

#### Scenario: Insertion adjusts the source range

- **WHEN** rows are inserted inside the source range
- **THEN** the pivot table's source grows and a refresh includes the new rows

#### Scenario: Overlapping output is refused

- **WHEN** a refresh would expand the output over existing content
- **THEN** the refresh fails naming the conflicting cells and the previous output remains

#### Scenario: Pivot ranges are in the structural coverage test

- **WHEN** the structural-edit coverage test runs
- **THEN** pivot source, output and cache ranges are among the subsystems it asserts are visited

### Requirement: Pivot operations are commands available headless, and bounded

Creating, configuring, refreshing, drilling and deleting a pivot table SHALL each be a registered
command with a headless path, and listing SHALL report the full field layout. The cache SHALL have
documented limits on records and distinct items, reporting an error naming the limit.

#### Scenario: Building a pivot table headless

- **WHEN** an automation client creates a pivot table over a table and assigns fields to areas
- **THEN** the pivot table is created and its computed output is reported

#### Scenario: Listing the layout

- **WHEN** an automation client reads a pivot table
- **THEN** it receives the source, the field assignments with order, the aggregations, the display
  variants and the filters

#### Scenario: Cache limit is named

- **WHEN** a source exceeds the documented record or distinct-item limit
- **THEN** creation fails naming the limit rather than attempting the cache

#### Scenario: External data sources are refused honestly

- **WHEN** a file's pivot table references an external data connection
- **THEN** it is reported as an unsupported source with its location, and is not silently rebuilt
  from nothing

## `analysis/what-if`

*8 requirements · 27 scenarios · introduced by `add-forecast-seasonality`*

> Answers the question "what input would give me this answer" — by solving for a single cell, by
> tabulating a formula across one or two varying inputs, by saving named sets of inputs, and by
> optimizing under constraints.

### Requirement: Goal seeking solves one input for a target result

Goal seeking SHALL take a formula cell, a target value and one input cell, and SHALL find an input
value that brings the formula to the target within a documented tolerance. It SHALL report the
iterations used and whether it converged, and SHALL NOT leave a non-converged value in place
without saying so.

#### Scenario: A solvable case converges

- **WHEN** goal seeking is run on a monotonic formula with a reachable target
- **THEN** the input cell holds a value bringing the formula within the documented tolerance, and
  the result reports convergence and the iteration count

#### Scenario: Non-convergence is reported and reversible

- **WHEN** the target is unreachable
- **THEN** the result reports non-convergence, names the closest value found, and the user can
  accept it or restore the original input

#### Scenario: Automation must choose explicitly

- **WHEN** an automation client runs goal seeking that does not converge
- **THEN** the result is a non-success outcome, and the input cell is restored unless the caller
  asked to keep the closest value

#### Scenario: A non-formula target is refused

- **WHEN** goal seeking targets a cell that holds no formula, or an input cell the formula does not
  depend on
- **THEN** the command fails explaining which, in the interface language

### Requirement: Data tables tabulate a formula over one or two varying inputs

A one-variable data table SHALL compute a formula for each value in a row or column of inputs; a
two-variable data table SHALL compute one formula over a row and a column of inputs. Results
SHALL fill the table's interior and SHALL recompute when the formula or the inputs change.

#### Scenario: One-variable table fills its column

- **WHEN** a one-variable data table is created over a column of input values
- **THEN** each row holds the formula's result for its input

#### Scenario: Two-variable table fills its grid

- **WHEN** a two-variable data table is created over a row and a column of inputs
- **THEN** each interior cell holds the formula's result for that pair

#### Scenario: Results recompute on change

- **WHEN** the formula the table references is edited
- **THEN** the table's results recompute

#### Scenario: An erroring combination is reported per cell

- **WHEN** one input combination makes the formula error
- **THEN** that cell holds the error and the rest are computed

### Requirement: Scenarios save and restore named sets of input values

A scenario SHALL be a named set of values for a chosen set of changing cells, with an optional
comment. Showing a scenario SHALL write its values into those cells as one undoable step, and a
summary report SHALL compare scenarios against chosen result cells.

#### Scenario: Showing a scenario is one undo step

- **WHEN** a scenario with five changing cells is shown and the user undoes once
- **THEN** all five cells return to their previous values

#### Scenario: Summary report compares scenarios

- **WHEN** a summary is produced over three scenarios and two result cells
- **THEN** a new sheet shows each scenario's changing values and the resulting values, with
  translated headings

#### Scenario: A scenario referring to deleted cells is reported

- **WHEN** a changing cell of a saved scenario has been deleted
- **THEN** the scenario is reported as broken and showing it fails rather than writing to the wrong
  cells

#### Scenario: Vietnamese scenario names and comments round-trip

- **WHEN** a scenario is named and commented in Vietnamese, saved and reopened
- **THEN** both are unchanged

### Requirement: The optimizer maximizes or minimizes an objective under constraints

A constrained optimizer SHALL take an objective cell, a goal of maximize, minimize or a target
value, a set of variable cells, and constraints including bounds, equalities, inequalities,
integer and binary restrictions. It SHALL report the solution, the objective value, and whether
the constraints are satisfied.

#### Scenario: A linear problem is solved

- **WHEN** the optimizer is run on a linear objective with linear constraints and a feasible
  region
- **THEN** the variable cells hold a solution satisfying every constraint, and the result reports
  the objective value

#### Scenario: Integer restrictions are honoured

- **WHEN** a variable is restricted to integers
- **THEN** the reported solution's value for it is an integer

#### Scenario: Constraint violation is never reported as success

- **WHEN** the returned solution violates a constraint beyond the documented tolerance
- **THEN** the result reports the violation naming the constraint, and is not a success

### Requirement: The optimizer reports its method, its limits and its failure modes

The optimizer SHALL document its method and its stopping criteria, and SHALL distinguish in its
result: an optimum found, a feasible solution found but optimality not proven, no feasible
solution found, the iteration or time limit reached, and the model being outside the method's
scope. It SHALL NOT present any of the latter as an optimum.

#### Scenario: Infeasible model is named as infeasible

- **WHEN** the constraints cannot all be satisfied
- **THEN** the result says no feasible solution was found, and the variable cells are restored

#### Scenario: Limit reached is distinguished from optimal

- **WHEN** the iteration or time limit stops the search with a feasible solution in hand
- **THEN** the result says the limit was reached and optimality is not proven

#### Scenario: Out-of-scope model is refused

- **WHEN** the model's structure is outside the documented scope of the available methods
- **THEN** the result says so rather than returning a local result as though it were optimal

#### Scenario: The method is documented

- **WHEN** the documentation is compared against the implemented stopping criteria and tolerances
- **THEN** a test asserts they match

### Requirement: Optimizer reports are produced on request

The optimizer SHALL be able to produce, on a new sheet, an answer report listing the objective and
each variable and constraint with its final value and slack, and a sensitivity report where the
method supports one. A report the method cannot produce SHALL be refused with a reason.

#### Scenario: Answer report lists constraints and slack

- **WHEN** an answer report is requested after a successful run
- **THEN** a sheet lists the objective, each variable's initial and final value, and each
  constraint's value, status and slack, with translated headings

#### Scenario: Unsupported report is refused with a reason

- **WHEN** a sensitivity report is requested for a model whose method does not support one
- **THEN** the command fails saying why, rather than producing an empty or meaningless sheet

### Requirement: What-if models are saved with the workbook

Goal-seek settings are transient, but scenarios, data table definitions and optimizer models —
objective, variables, constraints and options — SHALL be stored in the workbook and SHALL survive
a save and reopen. Several named optimizer models SHALL be storable per sheet.

#### Scenario: Optimizer model survives a round trip

- **WHEN** a workbook with a saved optimizer model is saved and reopened
- **THEN** the objective, variables, constraints and options are unchanged and the model runs

#### Scenario: Data table definition survives

- **WHEN** a workbook containing a two-variable data table is saved and reopened
- **THEN** the table recomputes to the same results

#### Scenario: Models follow structural edits

- **WHEN** rows are inserted inside a range an optimizer model's constraints reference
- **THEN** the model's references are adjusted, and a fully deleted reference leaves the model
  reported as broken rather than silently changed

### Requirement: What-if operations are commands available headless and bounded

Goal seeking, data tables, scenarios and the optimizer SHALL each be registered commands with
headless paths, with documented limits on variables, constraints, iterations and time, and SHALL
report the limit reached rather than running unbounded.

#### Scenario: Optimizer from automation

- **WHEN** an automation client defines and runs an optimizer model
- **THEN** the outcome, the objective value and the variable values are reported, with
  non-convergence reported as a non-success outcome

#### Scenario: Time limit is enforced and reported

- **WHEN** a run exceeds the documented time limit
- **THEN** it stops, the result says the time limit was reached, and the session stays responsive

#### Scenario: Variable and constraint limits are named

- **WHEN** a model exceeds the documented variable or constraint count
- **THEN** the command fails naming the limit before starting the search

---

# Domain: `ui/`

Application shell, ribbon, grid, dialogs, accessibility. 7 capabilities, 57 requirements.

## `ui/accessibility`

*9 requirements · 27 scenarios · introduced by `add-spelling-and-accessibility-checks`*

> Makes VietCell usable without a mouse and without sight: every control reachable by keyboard,
> every surface describing itself, and the grid — the hardest part — navigable and readable by a
> screen reader.

### Requirement: Every interactive element is reachable and operable by keyboard

Every control, including drawn surfaces such as the grid, charts, slicers and sparklines, SHALL be
reachable by keyboard in a documented traversal order and operable without the pointer. A feature
reachable only by pointer SHALL be treated as incomplete.

#### Scenario: The whole interface is traversable

- **WHEN** the traversal test walks the interface from its initial focus using only keyboard
  navigation
- **THEN** every control registered in the shell is reached

#### Scenario: Drawn surfaces are reachable

- **WHEN** a sheet contains a chart, a slicer and a sparkline group
- **THEN** each can be focused and operated by keyboard

#### Scenario: A pointer-only feature fails a check

- **WHEN** a control is added with no keyboard activation path
- **THEN** the keyboard-coverage check fails naming it

### Requirement: Keyboard focus moves the toolkit's real focus, never only a highlight

Navigation SHALL move the interface toolkit's actual focus, so assistive technology follows it.
Painting a highlight without moving focus SHALL NOT satisfy a navigation requirement.

#### Scenario: Assistive technology follows navigation

- **WHEN** keyboard navigation moves between controls
- **THEN** the accessibility tree reports the focused element changing to match

#### Scenario: A highlight without focus fails

- **WHEN** a surface indicates its current item by drawing only
- **THEN** the focus-consistency test fails naming the surface

### Requirement: There is no focus trap anywhere

Focus SHALL always be escapable: within a dialog it cycles and the cancel binding returns it to
the origin; within a pane, an editor, a drawn surface or a menu, a documented binding returns
focus to the containing surface. No state SHALL leave focus unable to move.

#### Scenario: Every surface can be left

- **WHEN** the no-trap test enters each focusable surface and applies the documented escape
  binding
- **THEN** focus returns to the containing surface in every case

#### Scenario: Editing can always be left

- **WHEN** a cell editor is open with a suggestion list showing
- **THEN** successive cancel presses close the list, cancel editing and return focus to the grid

#### Scenario: A modal surface still releases focus

- **WHEN** a dialog is open
- **THEN** cancelling or confirming returns focus to the control that opened it

### Requirement: Every control exposes role, name, state and editability

Each control and drawn surface SHALL expose its role, a translated accessible name beginning with
its visible label, its current value or state, and whether it is editable. An icon-only control's
name SHALL come from its tooltip.

#### Scenario: Name starts with the visible label

- **WHEN** the naming test compares every control's accessible name with its visible label
- **THEN** each name begins with that label

#### Scenario: Icon-only controls are named

- **WHEN** an icon-only button is inspected
- **THEN** its accessible name is its translated tooltip text

#### Scenario: State is exposed for toggles and selections

- **WHEN** a toggle button, a selected slicer item and a locked cell are inspected
- **THEN** each reports its state, and the locked cell reports that it is not editable

#### Scenario: Names are translated

- **WHEN** the accessibility tree is read with the interface language set to Vietnamese
- **THEN** the accessible names are Vietnamese

### Requirement: The grid is navigable and readable as a table

The grid SHALL expose itself as a table with row and column counts, SHALL expose the active cell's
position, its displayed value, its formula when it has one, and its row and column headers, and
SHALL announce the position and content as the active cell moves.

#### Scenario: Active cell is announced with its context

- **WHEN** the active cell moves
- **THEN** its reference, its displayed value and its row and column header text are announced

#### Scenario: Formula is available, not only the result

- **WHEN** a cell containing a formula is focused
- **THEN** both the displayed result and the formula are exposed

#### Scenario: Selection extent is announced

- **WHEN** the selection is extended
- **THEN** the new extent is announced, including the number of rows and columns

#### Scenario: A large grid does not flood announcements

- **WHEN** navigation moves rapidly across many cells
- **THEN** announcements are coalesced by the documented rule rather than queueing one per cell

### Requirement: Changes away from focus are announced through a live region

A change the user needs to know about that does not move focus — a command's warnings, a
recalculation completing, a filter changing the visible rows, a validation refusal, a stale state
— SHALL be announced through a live region with the appropriate urgency.

#### Scenario: Warnings are announced

- **WHEN** a command returns warnings
- **THEN** their presence and count are announced

#### Scenario: A refusal is announced, not only shown

- **WHEN** a validation rule refuses an entry
- **THEN** the message is announced as well as displayed

#### Scenario: Routine progress is not interruptive

- **WHEN** a long operation reports progress
- **THEN** it is announced at the documented non-interruptive urgency

### Requirement: Drawn visual content has an accessible reading

A chart, a sparkline group, a conditional-formatting visual and an image SHALL each expose a
reading: the author's alternative text where present, and otherwise a generated description
derived from the content — a chart's title, axis labels and series names, a sparkline's trend
summary, a data bar's value relative to its range.

#### Scenario: A chart describes itself

- **WHEN** a chart with no alternative text is focused
- **THEN** a generated description including its type, title, axis labels and series names is
  exposed

#### Scenario: Author text takes precedence

- **WHEN** the author supplied Vietnamese alternative text
- **THEN** that text is used unchanged, whatever the interface language

#### Scenario: A data bar's meaning is available

- **WHEN** a cell carrying a data bar is focused
- **THEN** the cell's value and its position within the rule's range are exposed

### Requirement: Accessibility is verified by automated checks in continuous integration

The project SHALL run automated checks for keyboard coverage, focus consistency, absence of focus
traps, name-begins-with-label, state exposure, live-region coverage and colour-only signals, and
those checks SHALL run on every change.

#### Scenario: The checks run in continuous integration

- **WHEN** the repository check command runs
- **THEN** every accessibility check listed here runs and is reported as passed, failed or
  skipped

#### Scenario: A regression fails the build

- **WHEN** a change removes a control's accessible name
- **THEN** the naming check fails naming the control

#### Scenario: A screenshot is accompanied by its accessibility tree

- **WHEN** the interface is captured for review or a test
- **THEN** the accessibility tree is captured alongside it, so the review covers both

### Requirement: Accessibility limits are reported honestly

Where a platform or the toolkit prevents VietCell from exposing something — an unsupported
accessibility interface, a surface a screen reader cannot reach — the limitation SHALL be
documented and reported to the user rather than left to be discovered.

#### Scenario: An unsupported platform feature is documented

- **WHEN** the accessibility documentation is compared against the implemented exposure
- **THEN** every known gap is listed with the platform it affects

#### Scenario: A gap is surfaced in the application

- **WHEN** a user on an affected platform reaches such a surface
- **THEN** the limitation is stated rather than the surface silently doing nothing

## `ui/application-shell`

*9 requirements · 27 scenarios · introduced by `add-grid-header-selection-shortcuts-and-filter-arrow`*

> The frame around the sheet — window, ribbon, status bar, sheet tabs — organized so a user finds
> the command they want where they expect it, and so every one of those controls is just a command
> being run.

### Requirement: Every control runs a registered command and nothing else

A ribbon button, menu item, quick-access button, status-bar control or keyboard shortcut SHALL
invoke a registered command through the engine's execution entry point. No control SHALL mutate
document state directly or implement behaviour the engine does not expose.

#### Scenario: A button is a command invocation

- **WHEN** any ribbon button is activated
- **THEN** it executes its registered command and renders the outcome, which a test asserts for
  every button in the ribbon

#### Scenario: No control has private behaviour

- **WHEN** the shell's controls are enumerated and compared against the command registry
- **THEN** every control maps to a command id, and a control without one fails the test

#### Scenario: A disabled command disables its control

- **WHEN** a command's enablement predicate reports it cannot run
- **THEN** its control is disabled and exposes the reason to assistive technology

### Requirement: The ribbon is organized into tabs and groups with a stable catalogue

The ribbon SHALL present commands in named tabs containing named groups, from a declared catalogue
that maps each command to its placement. Tab and group names SHALL be translated. The catalogue
SHALL be comparable against the registry so a command with no placement is reportable.

#### Scenario: Placement comes from the catalogue

- **WHEN** the ribbon is built
- **THEN** each command appears in the tab and group the catalogue assigns it

#### Scenario: Unplaced commands are reportable

- **WHEN** the catalogue is compared against the registry
- **THEN** commands with no ribbon placement are listed, so the gap is visible rather than
  invisible

#### Scenario: Vietnamese tab names fit

- **WHEN** the ribbon is shown with the interface language set to Vietnamese
- **THEN** tab and group names are Vietnamese and no label overlaps another

### Requirement: The ribbon adapts to the window width without hiding commands silently

When the window is narrower than a tab's content, the ribbon SHALL make the remaining groups
reachable — by scrolling the tab with visible affordances at its edges, or by collapsing groups
into a menu — and SHALL NOT drop a command from view with no way to reach it.

#### Scenario: Narrow window keeps commands reachable

- **WHEN** the window is narrowed until a tab's groups do not fit
- **THEN** the hidden groups remain reachable through a visible affordance

#### Scenario: Reachability is keyboard-operable

- **WHEN** the same state is navigated by keyboard
- **THEN** every group in the tab can be reached without the pointer

#### Scenario: Tab content stays within its documented height

- **WHEN** each tab is measured at the minimum supported window width
- **THEN** its content fits the ribbon's documented row count, which a test asserts per tab

### Requirement: The quick-access area is user-configurable and persisted

A small always-visible area SHALL hold commands the user chooses, SHALL be reorderable, SHALL be
resettable to a documented default, and SHALL persist in user preferences rather than in the
workbook.

#### Scenario: A command is added and persists

- **WHEN** a user adds a command to the quick-access area and restarts
- **THEN** it is still there

#### Scenario: It is not stored in the workbook

- **WHEN** a workbook is saved and inspected
- **THEN** it contains no quick-access configuration

#### Scenario: Reset restores the default

- **WHEN** the user resets the area
- **THEN** it holds exactly the documented default commands

### Requirement: The status bar shows state and offers quick aggregates

The status bar SHALL show the current mode, the selection's summary aggregates over a documented
configurable set, the calculation mode when it is manual, a progress indication for long
operations, and the zoom control. Aggregates SHALL be computed over the selection and SHALL be
togglable.

#### Scenario: Selection aggregates update

- **WHEN** a range of numbers is selected
- **THEN** the enabled aggregates are shown for it, formatted through the active locale

#### Scenario: Manual calculation is surfaced

- **WHEN** calculation mode is manual and values are stale
- **THEN** the status bar shows the stale state

#### Scenario: Long operations show progress and can be interrupted

- **WHEN** an operation runs longer than the documented responsiveness threshold
- **THEN** progress is shown and the interruption affordance is available and keyboard-reachable

### Requirement: Sheet tabs navigate and reorder sheets

Sheet tabs SHALL show each visible sheet's name and tab colour, allow selection, reordering,
renaming, insertion and deletion through commands, scroll when they exceed the width, and offer a
list for direct navigation when there are many.

#### Scenario: Vietnamese tab names display fully

- **WHEN** sheets with long Vietnamese names are shown
- **THEN** names are shown or elided with the full name available on hover and to assistive
  technology

#### Scenario: Reordering is a command

- **WHEN** a tab is dragged to a new position
- **THEN** the sheet-move command runs and the move is undoable

#### Scenario: Many sheets are navigable

- **WHEN** there are more sheets than fit
- **THEN** a navigation list offers every visible sheet, keyboard-reachable

### Requirement: Several windows can show one workbook

A workbook SHALL be openable in more than one window, each with its own selection, scroll
position, active sheet and zoom, sharing one document and one history. A window arrangement
command SHALL tile the open windows.

#### Scenario: Two windows share edits

- **WHEN** a cell is edited in one window on a workbook open in two
- **THEN** the other window shows the change

#### Scenario: Selections are independent

- **WHEN** different ranges are selected in each window
- **THEN** each window keeps its own selection

#### Scenario: Undo is shared

- **WHEN** an edit made in one window is undone from the other
- **THEN** the edit is reverted and both windows update

### Requirement: Settings are discoverable, documented and persisted

A settings surface SHALL expose the interface language, the data locale, the theme, the
calculation mode default, the author name, the recovery interval and the documented remaining
preferences, with each setting's effect stated. Settings SHALL persist per user.

#### Scenario: Language change applies without restart

- **WHEN** the interface language is changed to Vietnamese
- **THEN** the interface is Vietnamese immediately and remains so after a restart

#### Scenario: Each setting states its effect

- **WHEN** the settings surface is shown
- **THEN** every setting carries a translated description of what it changes

#### Scenario: Settings are not stored in the workbook

- **WHEN** a workbook is saved and inspected
- **THEN** it contains none of these preferences

### Requirement: The shell reports outcomes, including partial and unsupported ones

The shell SHALL render every command outcome variant distinctly: success quietly, warnings in a
surface the user can review, partial completion naming what was not done, and an unsupported
refusal saying so. It SHALL NOT render a partial or unsupported outcome as success.

#### Scenario: Warnings are reviewable

- **WHEN** a command returns warnings
- **THEN** they are shown in a surface listing each with its location, dismissible and
  re-openable

#### Scenario: Unsupported is visibly a refusal

- **WHEN** a command returns an unsupported outcome
- **THEN** the shell states that the operation is not supported, in the interface language

#### Scenario: A rendering test covers every variant

- **WHEN** the outcome-rendering test runs
- **THEN** it asserts a distinct presentation for each variant

## `ui/browser-build`

*8 requirements · 21 scenarios · introduced by `ui-shell-and-accessibility`*

> Runs the same VietCell in a browser through WebAssembly, so a user can open a workbook without
> installing anything — and says plainly which few things the browser cannot do.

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

## `ui/dialogs-and-panes`

*7 requirements · 22 scenarios · introduced by `add-flash-fill-and-text-to-columns`*

> How a command asks the user for something it needs, and how the panes that stay open beside the
> sheet behave — without the engine ever waiting on a person.

### Requirement: A dialog is requested by a command outcome, never opened by the engine

A command that needs input SHALL return a dialog request describing the fields it needs. The
interface SHALL present it, collect the values, and execute the command again with them. The
engine SHALL NOT block on input and SHALL NOT know whether a dialog was shown.

#### Scenario: Menu invocation produces a request

- **WHEN** a command with parameters is invoked from a menu with none supplied
- **THEN** it returns a dialog request and changes nothing

#### Scenario: Confirming re-executes with parameters

- **WHEN** the user completes the dialog and confirms
- **THEN** the command is executed with those parameters and its outcome is rendered

#### Scenario: Cancelling changes nothing

- **WHEN** the user cancels the dialog
- **THEN** no command runs and the document and selection are unchanged

#### Scenario: Automation never sees a dialog

- **WHEN** the same command is executed with full parameters by an automation client
- **THEN** it runs to completion and returns no dialog request

### Requirement: A dialog's fields come from the command's declared parameters

The fields a dialog presents SHALL be derived from the command's parameter declarations — type,
required state, default and translated label — so a parameter added to a command appears in its
dialog without separate interface work.

#### Scenario: A new parameter appears in the dialog

- **WHEN** a parameter is added to a command's declaration
- **THEN** its field appears in the dialog with its translated label and default

#### Scenario: Validation matches the engine's

- **WHEN** a value failing the parameter's declared type is entered
- **THEN** the dialog reports it before executing, with the same message the engine would give

#### Scenario: Defaults are shown as defaults

- **WHEN** a dialog opens for a command with optional parameters
- **THEN** their fields show the documented defaults

### Requirement: Modality is minimal and never blocks the whole application

A dialog SHALL be modal only to the document it acts on, SHALL allow the user to switch to another
window, and SHALL never prevent the application from being closed. A dialog that needs a sheet
selection SHALL allow selecting on the sheet while it is open.

#### Scenario: Another window stays usable

- **WHEN** a dialog is open for one document
- **THEN** another window on a different document remains interactive

#### Scenario: Range selection while open

- **WHEN** a dialog has a range field and the user selects on the sheet
- **THEN** the field takes the selected range and the dialog stays open

#### Scenario: The application can still be closed

- **WHEN** a close is requested with a dialog open
- **THEN** the close proceeds through the normal unsaved-changes decision rather than being blocked

### Requirement: Dialogs are fully keyboard operable with an explicit focus order

A dialog SHALL be reachable and completable by keyboard alone, with a documented initial focus, a
logical traversal order, confirm and cancel bindings, and no focus trap: focus SHALL cycle within
the dialog while it is open and SHALL return to its origin when it closes.

#### Scenario: Completable without the pointer

- **WHEN** a dialog is opened and completed using only the keyboard
- **THEN** every field is reachable and the command executes

#### Scenario: Focus returns to its origin

- **WHEN** a dialog is cancelled
- **THEN** focus returns to the control that opened it

#### Scenario: Focus cycles rather than escaping

- **WHEN** traversal reaches the last control and continues
- **THEN** focus returns to the first control of the dialog, not to the sheet behind it

### Requirement: Dialogs expose their structure to assistive technology

A dialog SHALL expose its role as a dialog, its translated title, each field's role, translated
name, value and state, and the relationship between a field and its error message. Opening and
closing SHALL be announced.

#### Scenario: Title and fields are exposed

- **WHEN** assistive technology inspects an open dialog
- **THEN** it reports the dialog's title and each field's role, name, value and state

#### Scenario: Field errors are associated

- **WHEN** a field's value is rejected
- **THEN** the error message is associated with that field and announced

#### Scenario: Names start with the visible label

- **WHEN** a field's accessible name is compared with its visible label
- **THEN** the name begins with that label, which a test asserts for every dialog field

### Requirement: Task panes stay open beside the sheet and are dockable

A task pane SHALL be able to remain open while the user works, SHALL be dockable to a side,
resizable and closable, SHALL remember its state per user, and SHALL act only through commands
like any other surface.

#### Scenario: A pane stays open across edits

- **WHEN** a task pane is open and cells are edited
- **THEN** the pane stays open and reflects the new state

#### Scenario: Pane state persists

- **WHEN** a pane's side and size are changed and the application restarted
- **THEN** the pane reopens with that side and size

#### Scenario: A pane acts through commands

- **WHEN** a control in a pane is activated
- **THEN** it executes a registered command, which the shell's control-to-command test covers

### Requirement: Long operations report progress and can be interrupted from the interface

A command expected to run longer than the documented responsiveness threshold SHALL report
progress to the interface and SHALL be interruptible. Interruption SHALL leave the document in the
consistent state the engine defines, and the interface SHALL say what was completed.

#### Scenario: Progress appears for a long operation

- **WHEN** a recalculation or a file read exceeds the threshold
- **THEN** progress is shown and the interface remains responsive

#### Scenario: Interruption is reported honestly

- **WHEN** the user interrupts
- **THEN** the interface states what completed and what did not, and the document is in the
  engine's defined consistent state

#### Scenario: Interruption is keyboard-reachable

- **WHEN** the interruption affordance is shown
- **THEN** it can be activated by keyboard

## `ui/formula-entry`

*8 requirements · 25 scenarios · introduced by `ui-shell-and-accessibility`*

> Where a user writes a formula — in the cell or in the formula bar — with the help that makes it
> possible: coloured references, click-to-insert, function suggestions, and an error marked exactly
> where it is.

### Requirement: A cell is editable in place and in the formula bar, consistently

Editing SHALL be possible in the cell and in the formula bar, with the same content, the same
caret behaviour and the same commit and cancel semantics. Committing SHALL run the cell-entry
command; cancelling SHALL leave the cell unchanged.

#### Scenario: The two editors agree

- **WHEN** editing is started in the cell, text is typed, and focus moves to the formula bar
- **THEN** the formula bar shows the same in-progress text with the caret preserved

#### Scenario: Cancelling restores the previous content

- **WHEN** a cell's content is edited and the cancel key is pressed
- **THEN** the cell holds its previous content and no undo step was added

#### Scenario: Committing runs the command

- **WHEN** editing is committed
- **THEN** the cell-entry command runs and its outcome, including a parse failure, is reported

### Requirement: The formula bar grows and then scrolls

The formula bar SHALL grow with its content up to a documented number of lines and SHALL scroll
beyond that, keeping the caret visible. One line SHALL be at least the height the interface font's
row requires, so a counted line always fits.

#### Scenario: Multi-line formula expands the bar

- **WHEN** a formula containing line breaks is edited
- **THEN** the bar grows up to the documented maximum and then scrolls with the caret in view

#### Scenario: Line height accommodates the font

- **WHEN** the interface font's row is taller than the nominal line height
- **THEN** the bar's line height is increased so no line is clipped

#### Scenario: Vietnamese text is not clipped

- **WHEN** Vietnamese text with stacked tone marks is edited in the bar
- **THEN** every mark is fully visible

### Requirement: References in the edited formula are coloured and outlined

While a formula is being edited, each distinct reference SHALL be given a colour from a documented
sequence, and the referenced range SHALL be outlined on the sheet in the same colour. The colours
SHALL come from theme tokens and SHALL remain distinguishable without colour perception.

#### Scenario: Reference and range share a colour

- **WHEN** a formula with three references is edited
- **THEN** each reference's text and its outlined range share a colour from the sequence

#### Scenario: Outlines are distinguishable without colour

- **WHEN** several reference outlines are shown
- **THEN** they are also distinguished by a second channel, such as line pattern, so colour is not
  the only signal

#### Scenario: Colours follow the theme

- **WHEN** the theme changes
- **THEN** the reference colours change with it and still meet the contrast requirement on the
  sheet

### Requirement: Clicking or selecting on the sheet inserts a reference

While editing at a position where a reference is valid, selecting a cell or range on the sheet
SHALL insert its reference at the caret, and dragging SHALL update the inserted reference live. A
keyboard mode SHALL do the same without the pointer.

#### Scenario: Click inserts a reference

- **WHEN** a cell is clicked while the caret is after an operator
- **THEN** that cell's reference is inserted at the caret

#### Scenario: Keyboard pointing works

- **WHEN** the keyboard pointing mode is entered and the arrow keys are used
- **THEN** the reference updates as the pointed cell moves, and committing accepts it

#### Scenario: Pointing is refused where a reference is invalid

- **WHEN** the caret is inside a text literal
- **THEN** clicking a cell does not insert a reference

#### Scenario: Anchor cycling is available

- **WHEN** the anchor-cycling binding is used with the caret in a reference
- **THEN** the reference cycles through the four anchoring combinations

### Requirement: Function autocomplete suggests and explains

Typing a function name's prefix SHALL offer matching functions with their translated descriptions,
selectable by keyboard. Once a call is open, an argument hint SHALL show the function's arguments
with the current one emphasized, using the active locale's argument separator.

#### Scenario: Prefix offers matches

- **WHEN** a user types an equals sign and two letters
- **THEN** functions whose names begin with those letters are offered, with Vietnamese
  descriptions under a Vietnamese interface

#### Scenario: Argument hint tracks the caret

- **WHEN** the caret moves between arguments of an open call
- **THEN** the hint emphasizes the argument the caret is in

#### Scenario: The hint shows the locale separator

- **WHEN** the data locale is vi-VN
- **THEN** the argument hint separates arguments with a semicolon

#### Scenario: Autocomplete never changes the text without intent

- **WHEN** a suggestion is offered and the user continues typing or dismisses it
- **THEN** the typed text is unchanged and nothing is inserted

### Requirement: Names and table columns are offered where they are valid

Autocomplete SHALL offer defined names and, inside a structured reference, the table's column
names, including Vietnamese names with spaces, inserting the correct bracketing automatically.

#### Scenario: Vietnamese column name completes with brackets

- **WHEN** a structured reference is opened and a Vietnamese column label's prefix is typed
- **THEN** the column is offered and inserting it adds the required bracketing

#### Scenario: Defined names are offered

- **WHEN** a name's prefix is typed where an operand is valid
- **THEN** matching defined names are offered with their scope indicated

### Requirement: Entry errors are marked at the reported position

When a formula fails to parse or a locale separator is ambiguous, the editor SHALL mark the
reported position, show the translated explanation, keep the text so the user can fix it, and
leave the cell's previous content in place.

#### Scenario: Missing parenthesis is marked

- **WHEN** a formula missing a closing parenthesis is committed
- **THEN** the position is marked in the editor, the explanation is shown in the interface
  language, and the text remains for editing

#### Scenario: Ambiguous separator is explained

- **WHEN** a vi-VN user separates arguments with commas
- **THEN** the error names the expected separator and marks the position

#### Scenario: The cell is untouched until a successful commit

- **WHEN** entry fails
- **THEN** the cell's previous content and the undo history are unchanged

### Requirement: Entry is fully keyboard operable and announced

Every entry affordance — editing, pointing, autocomplete, the argument hint, anchor cycling, error
marking — SHALL be operable by keyboard with no focus trap, and SHALL expose its role, name and
state. Opening a suggestion list and a parse error SHALL be announced.

#### Scenario: Suggestions are navigable and announced

- **WHEN** the suggestion list opens
- **THEN** it is announced, its items are navigable by keyboard, and the focused item's name and
  description are exposed

#### Scenario: Error is announced, not only coloured

- **WHEN** a parse error is marked
- **THEN** the explanation is announced through a live region in addition to being marked visually

#### Scenario: Escape leaves no trap

- **WHEN** the cancel key is pressed with a suggestion list open
- **THEN** the list closes, a second press cancels editing, and focus returns to the grid

## `ui/grid-view`

*9 requirements · 25 scenarios · introduced by `add-auto-filter-and-outline`*

> Draws and navigates the sheet itself: a million rows scrolled smoothly, a selection that behaves
> the way a user's hands expect, and columns you can resize — all without rendering a cell nobody
> can see.

### Requirement: Only the visible window is rendered

The grid SHALL render only the rows and columns intersecting the viewport plus a documented
overscan, and its per-frame work SHALL be proportional to the visible cell count rather than to
the sheet's used range or the grid's dimensions.

#### Scenario: Frame cost is independent of sheet size

- **WHEN** the same viewport is rendered over a sheet of a hundred cells and over one of a million
- **THEN** the measured per-frame cell work is comparable, which a benchmark records

#### Scenario: Scrolling to the far corner is immediate

- **WHEN** the view is scrolled to the last cell of the grid on a sparse sheet
- **THEN** the frame renders within the documented budget

#### Scenario: Rendering reads display values, not raw values

- **WHEN** cells carrying number formats are rendered
- **THEN** the displayed text comes from the formatting path with the active locale, computed for
  the visible window only

### Requirement: Selection supports a cell, ranges and several areas

The grid SHALL support an active cell within a selection, a contiguous range selection, several
non-adjacent areas, whole-row and whole-column selection, and select-all. The active cell SHALL
move within the selection without changing it.

#### Scenario: Active cell cycles within the selection

- **WHEN** a range is selected and the key that advances the active cell is pressed repeatedly
- **THEN** the active cell moves through the range and wraps, and the selection is unchanged

#### Scenario: Multiple areas accumulate

- **WHEN** a second range is added to the selection with the additive modifier
- **THEN** both areas are selected and a command applied to the selection affects both

#### Scenario: Whole-column selection is bounded work

- **WHEN** an entire column is selected on a sparse sheet
- **THEN** the selection is recorded as the column, not as a million cells, and the status-bar
  aggregates compute over the used range

### Requirement: Keyboard navigation covers the documented movement set

The grid SHALL support, by keyboard: moving one cell in each direction, extending the selection,
jumping to the edge of a data region, moving to the beginning and end of the row and of the used
range, paging, moving between sheets, and going to a named cell or range. Each SHALL be a
documented binding.

#### Scenario: Jump to the data-region edge

- **WHEN** the jump-to-edge binding is used from inside a block of data
- **THEN** the active cell moves to the last contiguous non-empty cell in that direction

#### Scenario: Extending the selection follows the same movements

- **WHEN** each movement binding is combined with the extend modifier
- **THEN** the selection extends by the same movement

#### Scenario: Bindings are documented and discoverable

- **WHEN** the keyboard reference is compared against the implemented bindings
- **THEN** a test asserts they match

### Requirement: Scrolling at the grid's bounds stops rather than wrapping

Scrolling and navigation SHALL stop at the first and last row and column. Attempting to move past
a bound SHALL leave the active cell and the scroll position unchanged, with the limit announced
rather than silently ignored.

#### Scenario: Moving up from the first row does nothing visible

- **WHEN** the active cell is in the first row and the move-up binding is used
- **THEN** nothing changes and the limit is announced

#### Scenario: Scroll position never exceeds the bounds

- **WHEN** a large scroll gesture is applied at the last row
- **THEN** the view stays at the last row

### Requirement: Rows and columns can be resized, autofitted and hidden by pointer and keyboard

Resizing SHALL be possible by dragging a boundary, by entering an exact size, and by autofitting
to content, for a single row or column or for every selected one, and each SHALL be a command.
Resizing SHALL have a documented minimum, with zero size being hiding rather than a size.

#### Scenario: Multi-selection resize applies to all

- **WHEN** several columns are selected and one boundary is dragged
- **THEN** every selected column takes the new width in one undo step

#### Scenario: Autofit accounts for Vietnamese text height

- **WHEN** a row containing Vietnamese text with stacked tone marks is autofitted
- **THEN** the height accommodates the rendered marks with no clipping

#### Scenario: Resize is keyboard-reachable

- **WHEN** the exact-size command is invoked from the keyboard with a column selected
- **THEN** the size can be entered and applied without the pointer

### Requirement: Frozen panes and splits render and navigate correctly

The grid SHALL render frozen rows and columns pinned while the rest scrolls, and SHALL render
split panes each with its own scroll position. Navigation SHALL cross pane boundaries sensibly and
the active cell SHALL remain visible.

#### Scenario: Frozen header stays in view

- **WHEN** panes are frozen below the header row and the view is scrolled down
- **THEN** the header row remains visible and aligned with the scrolled columns

#### Scenario: Navigation scrolls the active cell into view

- **WHEN** navigation moves the active cell outside the visible area
- **THEN** the view scrolls the minimum needed to show it, accounting for frozen panes

#### Scenario: Split panes scroll independently

- **WHEN** the view is split and one pane is scrolled
- **THEN** the other pane keeps its position

### Requirement: Zoom scales the grid without changing stored sizes

Zoom SHALL scale the rendered grid between documented limits, SHALL be settable exactly and by a
fit-to-selection action, SHALL be per window, and SHALL NOT change stored row heights or column
widths.

#### Scenario: Zoom does not change stored sizes

- **WHEN** the zoom is changed and the workbook saved
- **THEN** stored row heights and column widths are unchanged

#### Scenario: Fit to selection chooses a zoom

- **WHEN** fit-to-selection is used on a wide range
- **THEN** the zoom changes so the range fits, clamped to the documented limits

#### Scenario: Text remains legible at the minimum zoom

- **WHEN** the grid is at the minimum zoom
- **THEN** rendered text meets the contrast requirement and is not rendered below its documented
  minimum size

### Requirement: Overlays draw in a defined order above the cells

Conditional formatting visuals, sparklines, the selection outline, the fill handle, comment
indicators, spill borders, and objects SHALL draw in a documented order, and no overlay SHALL
obscure the active cell's content or the selection outline.

#### Scenario: Selection outline stays visible over an object

- **WHEN** a selected cell lies under a floating object
- **THEN** the selection outline remains visible

#### Scenario: Draw order is tested

- **WHEN** the overlay-order test renders a cell carrying every overlay kind
- **THEN** the resulting order matches the documented order

### Requirement: The grid renders large sheets within a measured budget and never panics

Rendering SHALL meet a documented frame budget on a stated reference machine for a documented
workbook, measured by benchmark, and SHALL never panic on any sheet state, including extreme row
heights, zero-width columns, deeply nested overlays and cells containing a megabyte of text.

#### Scenario: Frame budget is measured

- **WHEN** the grid benchmark runs on the documented workbook and reference machine
- **THEN** it records the frame time and fails if it exceeds the documented budget

#### Scenario: Pathological sheet state renders or reports

- **WHEN** the hostile sheet corpus is rendered
- **THEN** each frame completes, and none panics

#### Scenario: Oversized cell text is elided, not fatal

- **WHEN** a cell holds a megabyte of text
- **THEN** the visible portion is rendered, the rest elided, and the frame stays within budget

## `ui/theming`

*7 requirements · 19 scenarios · introduced by `ui-shell-and-accessibility`*

> Every colour in the interface named once, with a light and a dark value, so a theme change
> restyles the whole application and no pair of colours can quietly fall below readable contrast.

### Requirement: Every interface colour comes from a named token

The interface SHALL draw every colour from a named token, each with a light and a dark value. No
colour literal SHALL appear outside the token definitions, enforced by a repository check rather
than by review.

#### Scenario: A hard-coded colour fails the check

- **WHEN** a colour literal is introduced outside the token definitions
- **THEN** the repository check fails naming the file and the literal

#### Scenario: A token change restyles everywhere

- **WHEN** a token's value is changed
- **THEN** every surface using it changes, with no second definition to update

#### Scenario: Tokens are enumerable

- **WHEN** the token set is enumerated
- **THEN** every token reports its name and both values

### Requirement: Light and dark are both complete and selectable

The interface SHALL support a light theme, a dark theme, and following the operating system's
preference. Every token SHALL have a value in both themes, and switching SHALL take effect without
a restart.

#### Scenario: Switching is immediate

- **WHEN** the theme is switched
- **THEN** the interface redraws in the new theme without a restart

#### Scenario: Following the system works

- **WHEN** the theme is set to follow the system and the system preference changes
- **THEN** the interface follows

#### Scenario: No token is missing a value

- **WHEN** the token completeness test runs
- **THEN** every token has both a light and a dark value, or the test fails naming the token

### Requirement: Every foreground and background pair meets contrast

A repository test SHALL enumerate every foreground-on-background token pair the interface actually
draws and SHALL assert text pairs meet a 4.5:1 ratio and glyph and control-boundary pairs meet
3:1, in both themes. A new pair SHALL be added to that enumeration.

#### Scenario: A failing pair fails the build

- **WHEN** a token value is changed so a drawn pair falls below its ratio
- **THEN** the contrast test fails naming the pair, the ratio and the theme

#### Scenario: A new pair must be enumerated

- **WHEN** a surface draws a foreground-on-background combination not in the enumeration
- **THEN** a check fails so the pair is added rather than going untested

#### Scenario: Both themes are covered

- **WHEN** the contrast test runs
- **THEN** every pair is asserted in the light and the dark theme

### Requirement: The sheet surface is specified independently of the interface theme

The sheet's own background SHALL be specified by the workbook, not by the interface theme. Colours
drawn on the sheet — reference outlines, selection, indicators, conditional visuals and object
content — SHALL be chosen to meet contrast against the sheet's background rather than against the
interface's.

#### Scenario: Dark interface keeps a light sheet readable

- **WHEN** the dark theme is active and the workbook's sheet background is light
- **THEN** sheet-drawn colours are chosen for contrast against the light sheet and remain readable

#### Scenario: Sheet-drawn colours are a separate token group

- **WHEN** the token set is inspected
- **THEN** sheet-drawn colours form their own group whose contrast is asserted against the sheet
  background

### Requirement: Colour is never the only carrier of information

Any state the interface conveys with colour SHALL also be conveyed by a second channel — a shape,
an icon, a pattern, a label or a position. This applies to selection, errors, warnings, staleness,
validation state, reference outlines and every drawn indicator.

#### Scenario: Error state has a second channel

- **WHEN** a cell or field is shown in an error state
- **THEN** an icon, a label or a shape conveys it in addition to the colour

#### Scenario: Staleness is not colour alone

- **WHEN** values are stale under manual calculation
- **THEN** the status is stated in text as well as indicated by colour

#### Scenario: The audit lists colour-only signals

- **WHEN** the colour-only audit runs over the interface's state indicators
- **THEN** it reports any indicator conveyed by colour alone, and the list is empty

### Requirement: Fonts, sizes and spacing come from theme tokens too

Text sizes, control sizes and spacing SHALL come from named tokens, so a density or
text-size preference changes them coherently. The interface SHALL honour the operating system's
text-scaling preference where the platform provides one.

#### Scenario: System text scaling is honoured

- **WHEN** the operating system's text scale is increased
- **THEN** interface text scales accordingly and layout adapts without overlap

#### Scenario: A size literal fails the check

- **WHEN** a text or control size literal is introduced outside the token definitions
- **THEN** the repository check fails naming it

#### Scenario: Layout survives the largest supported scale

- **WHEN** the interface is rendered at the largest supported text scale with Vietnamese labels
- **THEN** no label overlaps another and every control remains reachable

### Requirement: Theme changes do not alter the workbook

Changing the interface theme SHALL NOT modify any document, add an undo step, or change what is
saved. The workbook's own theme — the one chart and cell colours resolve against — SHALL be
separate and SHALL be changed only by a command.

#### Scenario: Theme switch leaves the document clean

- **WHEN** the interface theme is switched with a saved workbook open
- **THEN** the workbook is still reported as saved and no undo step was added

#### Scenario: Workbook theme is a command

- **WHEN** the workbook's theme is changed
- **THEN** it happens through a registered command and is undoable

---

# Domain: `automation/`

CLI, the agent interface, control channel, filesystem sandbox. 5 capabilities, 40 requirements.

## `automation/agent-interface`

*9 requirements · 26 scenarios · introduced by `automation-cli-mcp-and-sandbox`*

> Lets a software agent work on a workbook — read it, change it, ask what it can do — through a tool
> protocol, with outcomes it cannot mistake for success and no capability the commands do not
> already grant.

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

## `automation/command-line`

*8 requirements · 22 scenarios · introduced by `automation-cli-mcp-and-sandbox`*

> Lets VietCell be used from a terminal or a script — convert a file, evaluate a formula, run a
> batch of commands, render a sheet — with output a program can parse and exit codes a pipeline can
> branch on.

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

## `automation/control-channel`

*8 requirements · 19 scenarios · introduced by `automation-cli-mcp-and-sandbox`*

> Lets a developer or a test drive an already-running VietCell window — run a command, read state,
> take a screenshot — without replacing the application with a headless one.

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

## `automation/filesystem-sandbox`

*7 requirements · 20 scenarios · introduced by `automation-cli-mcp-and-sandbox`*

> Confines what an automated caller can read and write to directories the person starting it named
> explicitly, so a workbook or an agent cannot reach the rest of the machine.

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

## `automation/scripts-and-recording`

*8 requirements · 22 scenarios · introduced by `automation-cli-mcp-and-sandbox`*

> Lets a user capture a sequence of actions and play it back — the useful part of a macro — without
> introducing a language that evaluates code, so a recording can be read, reviewed and trusted.

### Requirement: A script is a sequence of commands with parameters, not code

A script SHALL be an ordered list of entries, each naming a registered command and its parameters.
There SHALL be no expression evaluation, no control flow beyond a documented repeat count, and no
mechanism to invoke anything outside the command registry.

#### Scenario: A script is readable as a list

- **WHEN** a script is inspected
- **THEN** it reads as command ids with parameters, with no code to interpret

#### Scenario: An unknown command id is refused before running

- **WHEN** a script names a command that is not registered
- **THEN** running it fails naming the entry and the unknown id, before any entry executes

#### Scenario: There is no escape to arbitrary execution

- **WHEN** the script format is inspected for a way to execute code or a process
- **THEN** none exists, which a test asserts

### Requirement: Recording captures what the user did as commands

Recording SHALL capture each executed command with the parameters it ran with, in order. A command
declared non-recordable SHALL be omitted. Selection changes SHALL be captured only where a command
expresses them.

#### Scenario: A session records as commands

- **WHEN** a user records a session of formatting and editing
- **THEN** the script holds those commands with their parameters in order

#### Scenario: The stop action is not recorded

- **WHEN** the user stops a running script while recording
- **THEN** the stop command is absent from the recording, so replaying cannot stop its own run

#### Scenario: A failed command is not recorded as successful

- **WHEN** a command fails during recording
- **THEN** it is either omitted or recorded with a marker that it failed, as documented, and never
  as a plain success

### Requirement: Replay runs as one undo step and rolls back on failure

Replaying a script SHALL run its entries inside one undo group, so a single undo reverts the whole
replay. If an entry fails, the replay SHALL stop, roll the group back, and report which entry
failed and why.

#### Scenario: A replay undoes as one

- **WHEN** a thirty-entry script is replayed and the user undoes once
- **THEN** every change is reverted

#### Scenario: Failure rolls back and names the entry

- **WHEN** the twelfth entry fails
- **THEN** the first eleven are reverted and the result names entry twelve and the failure

#### Scenario: Continue-on-failure is explicit

- **WHEN** a replay is requested with the documented continue-on-failure option
- **THEN** it proceeds past failures and the result lists every failed entry, and the outcome is
  partial rather than success

### Requirement: Replay can be stepped and inspected

A script SHALL be runnable one entry at a time, reporting after each the entry executed, its
outcome and the resulting selection, so a user or a test can inspect progress. Stepping SHALL be
available headless.

#### Scenario: Stepping reports after each entry

- **WHEN** a script is stepped
- **THEN** each step reports the entry, its outcome and the resulting selection

#### Scenario: A stepped run can be abandoned

- **WHEN** a stepped run is abandoned part-way
- **THEN** the open group is rolled back and undo works normally again

#### Scenario: Stepping is available headless

- **WHEN** an automation client steps a script
- **THEN** it receives the same per-entry reports

### Requirement: A running script can be stopped and the state recovered

A running or abandoned script SHALL be stoppable by the user through a command that rolls back the
groups it left open. That command SHALL NOT be recordable and SHALL NOT be invocable as a script
entry.

#### Scenario: Stopping restores undo

- **WHEN** a long replay is stopped
- **THEN** its changes are rolled back and undo works on that document again

#### Scenario: A script cannot stop itself

- **WHEN** a script entry names the stop command
- **THEN** loading the script fails naming that entry as not permitted

### Requirement: Scripts are stored as readable files and are portable

A script SHALL be stored in a documented, human-readable text format that a reviewer can read and
a version-control system can diff, and SHALL be portable between machines and platforms. Paths
inside a script SHALL be resolved relative to a documented base and SHALL be subject to the
sandbox.

#### Scenario: A script is reviewable in a diff

- **WHEN** a script is committed and changed
- **THEN** the diff shows the command entries that changed

#### Scenario: Paths in a script are sandboxed

- **WHEN** a script entry names a file outside the configured roots
- **THEN** that entry is refused with the containment error and the replay reports it

#### Scenario: Vietnamese parameters round-trip

- **WHEN** a script holds Vietnamese text parameters, is saved and reloaded
- **THEN** the parameters are unchanged, with diacritics intact

### Requirement: Scripts respect locale explicitly

A script SHALL record the data locale its parameters were captured under, and replay SHALL use the
recorded locale unless overridden, so a script recorded under vi-VN behaves identically on a
machine configured differently.

#### Scenario: A vi-VN recording replays identically elsewhere

- **WHEN** a script recorded under vi-VN is replayed on a machine whose locale differs
- **THEN** the results match the original run, and the result reports the locale used

#### Scenario: Override is explicit and reported

- **WHEN** a replay overrides the recorded locale
- **THEN** the result states which locale was used

### Requirement: Script execution is bounded and never panics

Script loading and replay SHALL impose documented limits on entry count, repeat count, parameter
size and total run time, SHALL report an error naming the limit, and SHALL never panic or hang on
any script file, including malformed and hostile ones.

#### Scenario: Entry limit is named

- **WHEN** a script exceeds the documented entry count
- **THEN** loading fails naming the limit before any entry runs

#### Scenario: A hostile script file is rejected cleanly

- **WHEN** the hostile script corpus is loaded — malformed syntax, enormous parameters, deeply
  nested structures, absurd repeat counts
- **THEN** each is rejected with an error and none panics

#### Scenario: Run time limit stops and reports

- **WHEN** a replay exceeds the documented run time
- **THEN** it stops, rolls back or reports a partial outcome as documented, and names the limit
