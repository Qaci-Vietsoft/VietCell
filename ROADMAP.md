# VietCell — spec roadmap

VietCell is a self-reliant spreadsheet application written in pure Rust, targeting Microsoft
Excel's documented behaviour as its parity goal, with Vietnamese (vi-VN) as a first-class locale.

The native desktop application and CLI are runnable. Verified implementation progress and
remaining gaps are recorded in [`docs/demo-progress.md`](docs/demo-progress.md).
Every change below has OpenSpec planning artifacts (proposal, spec deltas, design, tasks).
Implementation progress is recorded in its task list. Shared VietSoft design and launcher
constraints are reconciled in [`docs/vietsoft-integration.md`](docs/vietsoft-integration.md).

## Delivery priority

The operator's delivery order, confirmed 2026-12-10, is **MVP / Must, then
Beta / Should, then GA / Could**. The source of scope is the 48 supplied rows in
[`docs/reference/cel-demo-scope.json`](docs/reference/cel-demo-scope.json): 37 MVP rows,
8 Beta rows and 3 GA rows. A source marker such as `C` or `C+M` is not implementation evidence.

Stay in the MVP phase until every MVP row has its requested behaviour implemented and
validated, with evidence and remaining limitations recorded. Partial rows remain outstanding.
Only then start the Beta / Should feature queue. After all Beta rows are implemented and
validated, continue directly to the GA / Could queue. Apply the same completion and evidence
requirements to each phase. Dependencies needed for the active phase may be implemented
earlier; this does not promote an unrelated feature from a later phase.
The change dependencies below still determine the technical order within each phase.

Before implementing each feature, inspect the pinned GridCraft source for existing backend,
interface, file-codec and test implementations. Reuse all compatible, commercially permitted
components to accelerate delivery, adapting them to VietCell commands, models and Vietnamese
interface. Check the applicable terms for code and assets, preserve required licence notices
and provenance in `ATTRIBUTION.md` and `third_party`, and validate the integrated behaviour.

The initial [GA source review](docs/reference/gridcraft-ga-candidates.json) records candidates
at revision `0f2589bfef85b5a6abb4feef6ec3ce2831215e40`. Source availability is not evidence
of a completed VietCell feature. In particular, Slicer source was located, while Timeline
availability remains unconfirmed in the inspected snapshot.

## Project constraints

The binding constraints live in `openspec/config.yaml` and apply to every change:

- **Clean room.** Requirements about Excel come only from Microsoft's public documentation, the
  published interchange specifications (ECMA-376 / ISO-IEC 29500), and black-box observation. No
  decompilation, no reading an Office installation, no copied code, assets or interface wording.
  Feature names are described in our own words.
- **GridCraft** (github.com/storytold/gridcraft, MIT OR Apache-2.0) is an allowed reference whose
  architecture may be learned from, and whose code may be reused **only** with attribution recorded
  in `ATTRIBUTION.md` in the same change. VietCell keeps its own architecture and its own code.
- **Engine-first layering**, enforced by a check: no crate below the interface layer may depend on
  a GUI toolkit, windowing or native-dialog crate.
- **Every state change is a registered command** run as `Session::execute(id, params)`.
- **Every feature works without the GUI**, through the command line and the agent interface.
- **No `unsafe`**, workspace-wide; non-test code does not panic.
- **Nothing partial is presented as success** — in the interface, the command line or automation.
- **Vietnamese is a shipping requirement** of every user-facing change, not a later translation
  pass.

## Capability domains

Every capability lives under exactly one of these prefixes. Adding a prefix requires a change that
amends this list.

| Domain | Owns |
|---|---|
| `platform/` | Build and workspace constraints, layering, provenance, release gates |
| `core/` | Addresses, values, errors, date serials |
| `localization/` | Translation system, locale data, number formats, collation |
| `engine/` | Session, documents, command registry, history, clipboard |
| `model/` | Workbook, sheets, cell storage, styles, tables, visual-object data |
| `calc/` | Tokenizing, parsing, evaluation, dependency graph, the function library |
| `render/` | Toolkit-free drawing: chart layout, sparklines, rasterization |
| `io/` | File formats, import and export, print layout, PDF |
| `analysis/` | PivotTables, what-if, solver, data tools |
| `ui/` | Application shell, ribbon, grid, dialogs, accessibility |
| `automation/` | CLI, the agent interface, control channel, filesystem sandbox |
| `assist/` | Model-mediated suggestions: provider and consent, formula and data assistance |

## Changes and their dependencies

The numbers in this table are **identifiers, not an order**. Change 17 was added after the
others and runs second; the implementation order is the list further down, and it is the one to
follow.

A change's *requirements* depend only on the changes listed under "Requires". Four pairs also
have a **task-level** entanglement, where one change's task list writes into a crate or
application another change creates; those tasks say so inline, and the "Deferred tasks" column
names them. Do not read the Requires column as a clean build order on its own.

| # | Change | Requires | Deferred tasks | Capabilities |
|---|---|---|---|---|
| 1 | `foundation-core-and-command-model` | — | — | 6 |
| 2 | `locale-and-number-formats` | 1 | 1.6 needs `crates/model` from 3; 5.2 needs 4 | 3 |
| 3 | `workbook-model-and-editing` | 1, 2 | 7.2 and 7.6's formula arm need `crates/formula` from 4 | 7 |
| 4 | `formula-engine` | 1, 2, 3 | — | 6 |
| 5 | `function-library` | 1, 2, 3, 4 | — | 3 |
| 6 | `file-formats-print-and-export` | 1–4 | — | 6 |
| 7 | `charts-and-visual-objects` | 1, 2, 3 | — | 5 |
| 8 | `pivot-tables-and-analysis` | 1–5, 7 | — | 4 |
| 9 | `ui-shell-and-accessibility` | all preceding | 8.2 needs the check from 10's task 2.2 | 7 |
| 10 | `automation-cli-mcp-and-sandbox` | 1, 6, 7 | group 5 needs `apps/vietcell` from 9 | 5 |
| 11 | `vietnamese-language-features` | 1, 2, 5 | — | 2 |
| 12 | `ai-assistant` | 1, 4, 5, 10 | — | 3 |
| 13 | `merged-cells-and-rich-content` | 1–4, 6, 7 | — | 4 |
| 14 | `formula-auditing-and-view-modes` | 1, 4, 6, 9 | — | 3 |
| 15 | `sharing-and-version-history` | 1, 3, 6, 9 | — | 3 |
| 16 | `python-mode` | 1, 4, 6 | — | 2 |
| 17 | `runnable-shell-and-feature-reachability` | 1 | needs the cell storage of group 1 of 3 (tasks 1.1–1.4 and 1.6; 1.5's code is in place, its box waits on a save path) | 2 |

71 capabilities in total, each with its own spec delta file. Changes 1 to 10 are the parity and
foundation set; 11 to 16 were added after a feature-by-feature audit against the Microsoft and
Google ribbon, and cover the gaps that audit found. Change 17 was added to make the product
runnable early: under the original order the first build anyone could run arrived last, which
delayed finding gaps in the command surface until almost everything was built on it.

Changes 9 and 10 are **mutually entangled at the task level**: 10 creates the command line and
the headless-completeness check, while 9 creates the desktop application the control channel
drives and the control catalogue that check compares against. Neither fully completes before the
other. Groups 1–4 of change 10 need nothing from 9; group 5 of change 10 and task 8.2 of change 9
land last, in either order.

### What each change establishes

1. **`foundation-core-and-command-model`** — the decisions no later change can absorb: the layer
   graph and its enforcement, cell and range addressing, the value and error model with both date
   systems, the command registry and its outcome variants, session history with undo groups and the
   never-crash guard, and the translation system with vi-VN as a shipping locale.

2. **`locale-and-number-formats`** — the format-code language and the General format, per-locale
   conventions with vi-VN specified (comma decimal, dot grouping, semicolon list separator, đồng
   currency, day-month-year), and Vietnamese text services: NFC normalization, case folding,
   alphabetical collation, opt-in diacritic-insensitive matching.

3. **`workbook-model-and-editing`** — sheets and their attributes, the copy-on-write sparse cell
   store that makes the history budget achievable, interned styles with five-level precedence,
   defined names and auto-expanding tables, conditional formatting and validation through one write
   choke point, annotations, and the editing operations (clipboard, paste special, fill, structural
   insert and delete, sort, filter, find and replace).

4. **`formula-engine`** — the formula language with locale-aware entry and interchange-stable
   storage, printing in either notation and any dialect, reference adjustment for copy, fill, move
   and structural edits, evaluation with special forms and lambdas, dependency-driven recalculation
   with range nodes and cycle detection, and dynamic arrays with spilling.

5. **`function-library`** — the function registry where arity, argument shapes, volatility and help
   are data the engine enforces, so no function body re-implements a shared rule; the honest
   three-way coverage report (present / working / incomplete) against a cited published list; and
   bilingual help and search.

6. **`file-formats-print-and-export`** — packaged XML read and write with preserved unmodelled
   parts and byte-identical output, delimited text with legacy Vietnamese encoding detection,
   foreign-format imports, content-based detection with atomic save and recovery, print layout
   defaulting to A4 under vi-VN, and PDF export with font subsetting that renders Vietnamese
   correctly.

7. **`charts-and-visual-objects`** — objects anchored to the grid, the chart definition as data
   bound to ranges, toolkit-free chart layout into a closed primitive vocabulary with injected text
   metrics, the deterministic rasterizer, and sparklines — with no-colour-alone and contrast as
   renderer requirements rather than interface afterthoughts.

8. **`pivot-tables-and-analysis`** — the columnar pivot cache with always-visible staleness,
   aggregation computed from records so a grand total of averages is correct, slicers and timelines
   sharing cache filter state, and a what-if layer whose outcome type cannot express "optimal" when
   it only found "feasible".

9. **`ui-shell-and-accessibility`** — the shell, the virtualized grid, formula entry with reference
   colouring and autocomplete, dialogs derived from command parameters, theme tokens with an
   enumerated contrast matrix, accessibility as seven mechanical checks that fail a build, and the
   browser build with its honestly-reported limits.

10. **`automation-cli-mcp-and-sandbox`** — the command line and the agent interface both generated
    from the registry (which is what makes headless completeness testable), the filesystem sandbox
    enforced at use with an adversarial test suite, the default-off local-only control channel, and
    scripts as reviewable data with no evaluation.

## Reading the specs

Three views of the same content:

| Where | What it is | Good for |
|---|---|---|
| `SPEC.md` | **Generated**, all 52 capabilities in one file with an index | reading end to end, searching, sharing |
| `openspec/specs/<capability>/spec.md` | the current spec per capability | diffing, reviewing one capability |
| `openspec/changes/<change>/specs/.../spec.md` | the delta a change proposes | seeing what a change adds |
| `docs/feature-matrix.md` | **generated-checked**: every ribbon feature mapped to the capability that specifies it | answering "is feature X specified, and where?" |

`SPEC.md` is derived from `openspec/specs/` — never edit it by hand:

```bash
python tools/build-spec-book.py          # regenerate SPEC.md
python tools/build-spec-book.py --check  # fail if SPEC.md is stale (for CI)
python tools/check-feature-matrix.py --check  # fail if the matrix cites a capability that does not exist
```

`openspec/specs/` is populated from the deltas by the sync or archive workflow; the
delta is the source of truth while a change is still in flight.

## Working on this

```bash
openspec list                          # every change and its task progress
openspec list --specs                  # the 52 capabilities and their requirement counts
openspec show <change>                 # one change
openspec validate <change> --strict    # must stay clean
openspec validate --specs --strict     # main specs must stay clean
```

Implementation is in progress through the OpenSpec apply workflow on change 1, which must land whole: every
later change calls its types and its command entry point.

A workable order, accounting for the deferred tasks above:

1. **Change 1** complete.
2. **Group 1 of change 3** (tasks 1.1–1.6, cell storage), then **change 17**. This is where the
   product first becomes something anyone can run, and where the reachability check starts
   holding later changes to it. Change 3's remaining groups stay in step 3 below.
3. **Changes 2 and the rest of 3 together.** They are entangled: change 2's locale loader and
   formatter are needed before change 3 can display a cell, and change 2's task 1.6 writes into
   the crate change 3's group 1 created in step 2. Treat them as one landing, 2's groups 1–4
   before 3's group 2.
4. **Change 4**, then the deferred formula tasks in 2 and 3 (2.5.2, 3.7.2, 3.7.6's formula arm).
5. **Changes 5, 6 and 7 in parallel** — none depends on another.
6. **Change 8**, which needs 5 and 7.
7. **Changes 9 and 10 together**, as described above: 10's groups 1–4 first, then 9, then 10's
   group 5 and 9's task 8.2. Both now **extend** `crates/ui`, `apps/vietcell` and
   `apps/vietcell-cli`, which change 17 created, rather than creating them; their requirements
   are unchanged.

From step 2 onward, every change lands with a path to its commands in the application, or a
recorded reason it has none. `cargo xtask reachability` is what enforces that, and it runs inside
`cargo xtask ci`.

Changes 5, 6, 7 and the 9/10 pair are the four places where separate contributors can work without
colliding.
