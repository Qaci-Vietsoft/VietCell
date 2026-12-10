# Proposal

## Why

The implementation order puts the first runnable build at the end: the desktop application is
created in `ui-shell-and-accessibility` and the command line in `automation-cli-mcp-and-sandbox`,
which the roadmap schedules last. Fifteen of sixteen changes would therefore land with nothing
anyone can run, which has two costs. Reviewers and the people funding the work have no artefact
to judge, only test counts. More seriously, a command surface designed without an interface
exercising it is a surface whose gaps are found late: the first time a panel needs something the
registry cannot express, almost everything is already built on it.

Engine-first layering does not require this order. It requires that the interface be a client of
the engine, not that it arrive last. This change inserts a minimal runnable build as soon as the
engine and cell storage exist, and adds the rule that keeps it honest from then on: a command
that no interface can reach is not finished.

## What Changes

- Names the interface toolkit. The project currently specifies an immediate-mode interface
  without choosing one, which is the one decision blocking `crates/ui` from being written at all.
  egui and eframe are chosen, with the feature set, the layer confinement and the font question
  stated. No `craft-*` crate from the GridCraft organisation is reused.
- Adds a reachability rule and the check that enforces it. `ui/application-shell` already
  requires that every interface control runs a registered command; nothing requires the
  converse, that every registered command be reachable from the interface. That gap is what lets
  engine behaviour accumulate invisibly. A command SHALL be reachable from the interface or carry
  a recorded reason why not, enforced by `cargo xtask`, not by review.
- Builds the minimal application: a window, a scrolling grid over the real cell store, typing a
  value into a cell and seeing it, undo and redo, a formula bar showing the selected cell, and a
  status area that reports an outcome truthfully. Every action goes through `Session::execute`.
- Builds `apps/vietcell-cli` far enough to perform the same operations headless, so the rule
  that every feature works without a GUI holds from the first runnable build rather than being
  retrofitted.
- Re-sequences the roadmap so this change runs after `foundation-core-and-command-model` and the
  cell-storage group of `workbook-model-and-editing`. `ui-shell-and-accessibility` and
  `automation-cli-mcp-and-sandbox` then extend crates that exist instead of creating them; their
  requirements do not change.

## Capabilities

### New Capabilities

- `platform/interface-toolkit`: which toolkit the interface is built on, which of its features are
  used and why, that it is confined to the interface layer and above, which fonts the product
  ships and under what terms, and what is deliberately not reused from the reference project.
- `platform/feature-reachability`: that every registered command is reachable from the interface
  or carries a recorded reason it is not, that a recorded reason goes stale when the command
  gains an interface path, and that reachability is demonstrated by an automated interface test
  rather than asserted.

### Modified Capabilities

None. The minimal application satisfies a subset of requirements that already exist in
`ui/application-shell`, `ui/grid-view`, `ui/formula-entry`, `ui/theming` and
`automation/command-line`. Implementing a subset earlier is a sequencing decision recorded in
`ROADMAP.md`, not a change to what those capabilities require, so no delta is written against
them. The tasks name which existing requirement each piece satisfies.

## Impact

**New crates.** `crates/ui` (`vietcell-ui`, layer 6), `apps/vietcell` and `apps/vietcell-cli`
(layer 7). All three are already assigned layers in `layers.toml`, so the layer check accepts
them without amendment.

**Dependencies.** The toolkit tree resolves to 394 external packages. An audit against
`licences.toml` ran before this proposal and found three things that must be settled first, none
of which is discoverable later without rework:

- Seventeen crates declare their licence in the pre-SPDX form `MIT/Apache-2.0`, where the slash
  means OR. `cargo xtask assets` rejects them, because the expression evaluator written for it
  reads SPDX only. That is a defect in the existing check, not a licence problem, and it blocks
  seventeen permissively licensed crates.
- `colored` is MPL-2.0, reached only through the interface test harness as a dev-dependency and
  never shipped. Whether the permitted list should distinguish a shipping dependency from a
  development one is a decision this change has to make rather than discover.
- `epaint_default_fonts` ships under `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`, and
  it does ship. The font licences are not on the permitted list. This meets a product requirement
  from the other side: Vietnamese text with stacked tone marks needs a font chosen for that
  coverage, so the fonts the product ships are a decision to take deliberately in either case.

**Existing checks.** `cargo xtask assets` needs the slash form handled and the shipping-versus-
development question answered. `cargo xtask ci` gains the reachability check. The dev profile
needs dependency optimisation raised, without which an immediate-mode interface is too slow to
use in a debug build.

**Out of scope**, each owned elsewhere: the ribbon, dialogs, panes, accessibility beyond what the
toolkit gives for free, zoom, frozen panes and the browser build, all owned by
`ui-shell-and-accessibility`; the full command line, the agent interface and the filesystem
sandbox, owned by `automation-cli-mcp-and-sandbox`; formulas, functions, number formats, file
reading and writing, charts and pivots, each owned by its own change. The grid shows values and
edits them; it does not calculate.

**Depends on** `foundation-core-and-command-model` complete, for `Session::execute`, the command
registry and the undo history; and on group 1 of `workbook-model-and-editing`, tasks 1.1 to 1.6,
for cell storage. The rest of `workbook-model-and-editing` is not required.
