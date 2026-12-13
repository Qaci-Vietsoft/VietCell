# Design

## Context

See `proposal.md` — Why. This change consumes everything before it: the model it renders, the
commands it invokes, the outcomes it reports, the dialog requests it fulfils, and the drawing
primitives it draws.

It is also the only crate in the workspace permitted a toolkit dependency. The layer check has
existed since the foundation change specifically so that this one cannot leak upward — and so
that the engine stays usable headless no matter what happens to the interface.

## Goals / Non-Goals

**Goals:**

- A grid whose per-frame cost depends on the viewport, not the sheet.
- An interface that is structurally incapable of having behaviour the engine lacks.
- Accessibility verified by automated checks, not asserted in a document.
- One interface codebase serving desktop and browser, with platform differences confined to the
  application crates.

**Non-Goals:**

- Adding engine behaviour. If a panel needs something, the command belongs in the change that owns
  it.
- Collaborative presence and real-time shared editing.
- A touch-first or phone layout. Declared absent rather than half-built.
- Pixel-matching another product's interface. Familiar placement, our own drawing and wording.

## Decisions

### Immediate-mode drawing with an explicit retained-state layer

The interface uses an immediate-mode GUI: the frame is drawn from current state each time, which
suits a grid whose visible content changes constantly and keeps there from being a second copy of
the model to desynchronize.

What immediate mode does *not* suit is state that must persist across frames — a dialog's
in-progress field values, a pane's size, an editor's caret. Those live in an explicit per-window
state struct, not in widget-local memory, so they are inspectable, testable and serializable to
preferences.

*Alternative considered:* a retained-widget toolkit. Better for complex dialogs and for native
accessibility, worse for the grid, and it would make the virtualized grid a custom widget anyway.
The accessibility cost is the real trade, and it is why accessibility is specified here with
automated checks rather than assumed from the toolkit.

### The control-to-command table is data, and a test proves it is total

Every control is declared as `(control_id, command_id, placement)` in a catalogue. The ribbon is
built from it; a test enumerates the shell's controls and fails on any without a command id. That
test is what makes "every panel acts only through commands" enforceable rather than aspirational —
and therefore what keeps the automation interface complete.

The same catalogue is compared against the command registry to list commands with no placement,
so a command that exists but is unreachable in the interface is visible rather than lost.

### The grid draws from a viewport query, never from an iteration over the sheet

Each frame computes the visible row and column ranges from the scroll position and the run-length
dimension data, then asks the engine for display values for exactly that rectangle. Nothing walks
the used range. This is what the frame-cost-independent-of-sheet-size requirement means
mechanically.

Display values come from the engine's formatting path with the active locale, computed per visible
cell per frame, which is why `locale-and-number-formats` specifies a parse cache: the format code
is parsed once, not once per cell per frame.

### Selection is stored as areas, never as a cell set

A whole-column selection is one area record, not a million cells. Status-bar aggregates over such
a selection compute over the intersection with the used range. Expanding a selection into a cell
set would make select-all an out-of-memory bug.

### Dialogs are a request-render-re-execute loop, with fields derived from parameters

The engine returns `UiRequest::Dialog(spec)`; the interface renders fields from the command's
declared parameter list; confirming re-executes with the collected values. The engine never
blocks, which is the whole reason the agent interface can drive any command.

Deriving fields from the parameter declarations means a new parameter appears in its dialog with no
interface change — and it means the dialog's validation is the engine's validation, so the two
cannot disagree.

Hand-built dialogs remain possible for a few surfaces where a derived form would be poor, but they
must still execute the same command with the same parameters; the derived form is the default so
the common case needs no interface work.

### Accessibility is a set of tests, each one mechanical

Specifying accessibility is cheap and ignoring it is easy, so each obligation is paired with a
check that can fail a build:

- **Keyboard coverage** — walk the control catalogue, assert each has an activation path.
- **Focus consistency** — assert the toolkit's focused element changes when navigation moves; a
  drawn highlight with unchanged focus fails. This is the check that catches the most common
  immediate-mode mistake.
- **No focus trap** — enter each focusable surface, apply the documented escape binding, assert
  focus returns.
- **Name begins with label** — compare accessible name against visible label for every control.
- **Live-region coverage** — assert each away-from-focus change kind announces.
- **Colour-only audit** — enumerate state indicators, assert each has a second channel.
- **Contrast** — enumerate drawn token pairs, assert ratios in both themes.

A screenshot capture also captures the accessibility tree, so a visual review cannot skip it.

### Grid accessibility exposes a table, with coalesced announcements

The grid exposes table semantics (row and column counts, the active cell's position, its header
text, its value and its formula). Rapid navigation coalesces announcements by a documented rule
rather than queueing one per cell — otherwise holding an arrow key makes a screen reader unusable,
which is a failure mode that only shows up in real use.

### Drawn content describes itself from the primitive list

A chart's generated description is derived by traversing its primitive list's text runs — which is
why `render/drawing-primitives` requires a text run to carry its full untruncated string. The
alternative, re-deriving a description from the chart definition, would be a second implementation
that drifts from what is drawn.

### Theme tokens with a checked, enumerated contrast matrix

Tokens have light and dark values; a repository check forbids colour and size literals outside the
definitions; the contrast test enumerates the pairs the interface *actually draws*. Enumerating
drawn pairs rather than all combinations matters: the all-pairs matrix is mostly meaningless and
would either fail constantly or be suppressed.

Sheet-drawn colours are a separate token group checked against the *workbook's* sheet background,
because the sheet does not follow the interface theme. Getting this wrong produces an interface
that looks correct in dark mode and has invisible selection outlines on the sheet.

### Platform differences live in the application crates only

`crates/ui` has no target-conditional behaviour. `apps/vietcell` (desktop) and
`apps/vietcell-web` (browser) provide file access, printing, menus and font loading through a
small platform trait. A check fails on a conditional-compilation branch in `crates/ui` or below
that changes behaviour by target — which is what makes "same code, two targets" verifiable rather
than claimed.

Browser-unavailable capabilities surface as the platform trait returning unsupported, which flows
through the existing command-outcome mechanism and disables the control with a reason. No new
reporting path.

### Long operations: cooperative progress on one thread

Recalculation and file reading already support cooperative interruption. The interface polls
progress between frames and shows the interruption affordance. No worker threads, which keeps the
browser build working and avoids a second concurrency model.

## Risks / Trade-offs

- **Immediate-mode accessibility is weaker than a retained toolkit's.** → This is the change's
  main risk, and it is why every obligation here has a mechanical check. The focus-consistency
  check in particular is non-negotiable: a highlight that is not focus is the default failure of
  this architecture.
- **Per-frame formatting of visible cells could cost too much.** → The format parse cache exists
  for this; the grid benchmark measures it on a documented workbook and fails on regression.
- **A derived dialog can produce a poor form for a complex command.** → Hand-built dialogs are
  allowed, but must execute the same command with the same parameters, so the escape hatch cannot
  create interface-only behaviour.
- **The control-to-command catalogue is extra bookkeeping.** → It is also the only thing making
  the headless-completeness guarantee testable; the bookkeeping is the feature.
- **Vietnamese labels are often longer than English and the ribbon is width-constrained.** → The
  per-tab fit test runs at the minimum supported width with the Vietnamese catalogue, so the
  failure appears in continuous integration rather than for the user.
- **Announcement coalescing can hide a change the user needed.** → The rule is documented and
  tested; urgent kinds (refusals, errors) are never coalesced.
- **Browser and desktop can drift.** → The no-behavioural-fork check plus a shared-result test on
  the same workbook; drift becomes a failing build.

## Migration Plan

No migration. Order: theming tokens and the contrast test land first, so nothing is drawn with a
literal; then the shell and the control-to-command catalogue; then the grid with its benchmark;
then formula entry; then dialogs and panes; accessibility checks land alongside each surface rather
than at the end, since a retrofit is what this change exists to avoid. The browser application
crate lands once the interface is stable, with the no-fork check from its first commit.

## Open Questions

- Whether a few complex dialogs warrant hand-built forms from the start. Deferrable: the derived
  form satisfies the spec, and a hand-built one is an additive change under the same constraint.
- The documented announcement-coalescing interval. Deferrable: the spec requires a documented,
  tested rule, not a particular interval; it needs measurement with a real screen reader.

## Implemented reuse checkpoint

The operator requested direct reuse of portable GridCraft UI code to accelerate the demo.
`crates/ui/src/gridcraft` ports its icon renderer, five ribbon widget/layout functions, ribbon
card/tabs and per-tab overflow arrows from revision 0f2589bfef85b5a6abb4feef6ec3ce2831215e40.
The MIT licence option is used with full notices in third_party/gridcraft. VietCell supplies
its own command dispatch, catalogue, theme tokens, font family aliases and document state.
No internal craft-* dependency or brand asset is imported. Unimplemented command controls
are disabled. The full ribbon/overflow task acceptance criteria remain open until every
planned command, minimum-width layout and keyboard path is implemented and verified.

The next MVP checkpoint exposes Find all, Replace, series fill, Sort and Remove duplicates
through schema-derived forms and the existing generic CLI. Their five interface debts now
have AccessKit interaction evidence. Optional-parameter destructive commands still open forms;
errors preserve inputs, and a partial command that committed an edit closes with its warnings.
Row-reordering regressions also keep notes/links and relative formula references with their
rows. This is incremental evidence for shell/dialog work; the broader tasks in `tasks.md`
remain unchecked until every stated acceptance criterion is met.
