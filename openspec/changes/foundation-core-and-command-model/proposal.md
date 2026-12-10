# Proposal

## Why

VietCell has no code yet. Before any spreadsheet feature can be specified, the project needs
the load-bearing decisions that every later change inherits: what a cell address is, what a
cell value is, how an action reaches the engine, how it is undone, and how user-facing text is
translated. Getting these wrong is the one class of mistake a later change cannot absorb — a
GUI-only action, a panel that mutates state directly, or an English-only string path would have
to be unwound across the whole product. This change fixes them once, as verifiable behaviour,
so the ten area changes that follow can be written and built in parallel.

## What Changes

- Establish the **engine-first workspace layering** and the layer check that enforces it, so no
  crate below the UI layer can depend on a GUI toolkit, windowing, or native-dialog crate.
- Introduce the **cell and range addressing** model: A1 and R1C1 notation, sheet-qualified and
  absolute/relative references, and a grid of 1,048,576 rows × 16,384 columns, matching the
  documented worksheet limits VietCell must interchange with.
- Introduce the **value model**: the blank/number/text/logical/error variants, the documented
  error set (`#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#NUM!`, `#N/A`, `#NULL!`, `#SPILL!`,
  `#CALC!`, `#GETTING_DATA`), the coercion rules between them, and the 1900 and 1904 date-serial
  systems. The tenth member exists only for interchange fidelity: VietCell never produces it,
  because external data connections are out of scope in every change, but a file written by
  another application can carry it and must round-trip unchanged.
- Introduce the **command registry**: one registered command per user-visible action, invoked as
  `Session::execute(id, params)` and nothing else. Commands declare id, label, menu placement,
  shortcut, parameters, an enabled predicate, whether they are undoable, and whether they are
  recordable. Results carry warnings and explicit "not supported" outcomes.
- Introduce the **session and history** model: copy-on-write document snapshots, bounded undo
  and redo, undo groups that make many commands one step and roll back together, and a
  never-crash guard that restores the document when a command panics. Outside an undo group
  recovery restores the pre-command state; within a group it rolls back the entire outermost
  group, closes it and preserves the history that predates the group.
- Introduce the **translation system**: English strings as keys, Vietnamese (vi-VN) as a
  first-class shipping locale, and a missing-translation fallback that degrades to English
  instead of failing.

## Capabilities

### New Capabilities
- `platform/layering-and-build-constraints`: the crate layer graph, the forbidden-dependency
  rules that keep the engine toolkit-free, the workspace-wide ban on `unsafe`, the no-panic rule
  for non-test code, and the clean-room provenance rules for code, assets and fixtures.
- `core/cell-addressing`: cell and range addresses in A1 and R1C1 form, absolute and relative
  components, sheet-qualified references, grid bounds and the overflow behaviour at those bounds.
- `core/value-model`: the cell value variants, the error value set and their propagation, the
  coercion rules between numbers, text and logicals, and date/time serial conversion under the
  1900 and 1904 systems.
- `engine/command-registry`: the command contract — identity, discoverability, parameters,
  defaults, enablement, dialog-versus-direct invocation, and result reporting including warnings
  and unsupported outcomes — plus the rule that this is the only path that changes engine state.
- `engine/session-and-history`: documents, selection, undo and redo, undo groups and rollback,
  the history retention budget, and the never-crash guard around command execution.
- `localization/translation-system`: how user-facing text is declared, keyed, translated and
  looked up; the first-class status of vi-VN; and the fallback when a translation is absent.

### Modified Capabilities
<!-- None: this is the first change in the project and no specs exist yet. -->

## Capability domains

This change establishes the project's spec organization. Every VietCell change SHALL place its
capabilities under exactly one of these domain prefixes, and SHALL NOT introduce a new one
without a change that amends this list:

| Domain | Owns |
|---|---|
| `platform/` | Build and workspace constraints, layering, provenance, release gates |
| `core/` | Addresses, values, errors, date serials — the vocabulary everything shares |
| `localization/` | Translation system, locale data, number formats, collation |
| `engine/` | Session, documents, command registry, history, clipboard |
| `model/` | Workbook, sheets, cell storage, styles, tables, names, visual-object data |
| `calc/` | Tokenizing, parsing, evaluation, dependency graph, the function library |
| `render/` | Toolkit-free drawing: chart layout, sparklines, rasterization |
| `io/` | File formats, import and export, print layout, PDF |
| `analysis/` | PivotTables, what-if, solver, data tools |
| `ui/` | Application shell, ribbon, grid, dialogs, accessibility |
| `automation/` | CLI, the agent (MCP) interface, control channel, filesystem sandbox |
| `assist/` | Model-mediated suggestions (added by the `ai-assistant` change, which amends this list) |

## Impact

- Creates the Cargo workspace and its layer-zero and engine crates; no existing code is affected.
- Defines the API surface every later change calls: `Session::execute`, the value and address
  types, and the translation macro. A change to these after implementation is **BREAKING** for
  every dependent crate, which is why they are specified first.
- Adds the build-time checks (layer graph, `unsafe` ban, asset provenance) that CI will run on
  every later change.

## Out of scope

Owned by other VietCell changes, which depend on this one:

- Number-format codes, locale data, Vietnamese collation and currency — `locale-and-number-formats`.
- Workbook, sheets, cell storage, styles, tables, names — `workbook-model-and-editing`.
- Formula tokenizing, parsing, evaluation, dependency graph, spills — `formula-engine`.
- The worksheet function library — `function-library`.
- XLSX/CSV/ODS read and write, print layout, PDF export — `file-formats-print-and-export`.
- Charts, sparklines, images and shapes — `charts-and-visual-objects`.
- PivotTables, what-if, data tools — `pivot-tables-and-analysis`.
- The desktop and web shell, ribbon, grid rendering, dialogs — `ui-shell-and-accessibility`.
- The CLI, the agent (MCP) interface and its filesystem sandbox — `automation-cli-mcp-and-sandbox`.
