# Design

## Context

See `proposal.md` — Why.

Three constraints already in place shape everything here. The layer check forbids toolkit,
windowing, graphics-surface and native-dialog crates below the interface layer, and
`layers.toml` already assigns `vietcell-ui` layer 6 and `vietcell`, `vietcell-cli` and
`vietcell-web` layer 7, so no manifest amendment is needed to add them. `cargo xtask assets`
already refuses a dependency whose licence is not satisfiable from `licences.toml`. And
`ui-shell-and-accessibility` has already recorded the decision to draw in immediate mode, which
narrows the toolkit question rather than leaving it open.

What is missing is the one binding this project has deliberately avoided making: which toolkit.
Until it is made, `crates/ui` cannot be written at all, and the application cannot exist.

## Goals / Non-Goals

**Goals:**

- Make the binding, with the reasoning recorded where a reviewer will find it.
- Settle the licence questions the toolkit's dependency tree raises *before* any of it is added,
  because each has a different answer and one of them is a defect in an existing check.
- Make reachability a check, not a habit, and arrange for it to be cheap to satisfy — a rule that
  is expensive to obey gets exemptions recorded until the exemption list is the real answer.

**Non-Goals:**

- Choosing the interface's visual design. Tokens and contrast belong to `ui/theming`.
- Anything the proposal already lists as out of scope.
- A second rendering path for printing or export. `render/drawing-primitives` owns toolkit-free
  drawing, and the interface draws through the toolkit; they meet nowhere.

## Decisions

### The toolkit is egui with eframe

Both are at 0.37, pinned, with `default-features = false` so each feature is chosen rather than
inherited.

*Why over the alternatives.* Immediate mode is already decided, which rules out Iced and Dioxus:
both are retained-mode with their own widget trees, and adopting one would mean reversing a
recorded decision rather than implementing it. Slint is a separate matter — it is retained-mode
with a markup language, which would put interface structure outside Rust and conflict with the
project's "apps are Rust only" posture. Drawing everything ourselves on a bare surface is the
honest alternative, and it is what `render/` already does for charts; the reason not to extend it
to the whole interface is accessibility. Exposing role, name and state to a screen reader is a
platform integration, not a drawing problem, and writing it per platform is a large amount of
work with no spreadsheet in it.

*What eframe supplies that matters here:* `accesskit`, which is how `ui/accessibility`'s
requirements become checks a test can read rather than claims in a document; `wgpu`, so the
surface is one code path on desktop and in the browser, which `ui/browser-build` needs;
`clipboard`, `x11` and `wayland`. `egui_extras` for table layout. `egui_kittest` with `wgpu` and
`snapshot` as a development dependency, which is what makes "verifiable without a display" true.

*What is explicitly not taken.* The reference project reads its interface on top of nine
`craft-*` crates — a shared internal set belonging to another organisation, carrying its
conventions, its release cadence and a pinned git revision. VietCell takes none of them. What was
taken from reading that project is the knowledge of which *published* crates solve which problem,
which is recorded in `ATTRIBUTION.md` as the reason those crates are here.

### Fonts are chosen, not inherited

egui's `default_fonts` feature pulls `epaint_default_fonts`, which ships under
`(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`. The `AND` means all three must be
satisfied, and two of them are not on the permitted list. The feature is therefore **off**, and
VietCell installs its own font definitions.

This is not a concession. Vietnamese carries vowels with both a diacritic and a tone mark, and
`model/styles-and-formatting` already requires that no character renders as a missing-glyph box.
A font had to be chosen for that coverage whichever way the licence question went; the licence
simply makes the choice happen now rather than at the first screenshot with tofu in it.

Consequences to carry into the tasks: one interface font is embedded so the chrome can never
render tofu regardless of what the host has installed, while cell content continues to use the
requested family with the substitution reporting already specified. Interface glyphs — close,
expand, drag handles — are **drawn**, not written as emoji characters. Writing them as text is
what forces a dependency on an emoji font, and a host without one renders them as boxes.

### The licence findings are three separate decisions

An audit of the resolved tree ran before this design: **378 packages ship, 394 including the test
harness.** Nineteen fail the current check, and they are not one problem.

**Seventeen are a defect in our own check.** They declare `MIT/Apache-2.0`, `Apache-2.0/MIT` or
`Unlicense/MIT` — the pre-SPDX form where a slash means OR. The expression evaluator in
`xtask/src/assets.rs` reads SPDX only, so it rejects seventeen permissively licensed crates,
`bitflags` and `rustc-hash` among them. The fix is in the evaluator: treat `/` as `OR` when it
appears between licence identifiers, and say in its documentation that this is legacy syntax
accepted deliberately. This is worth fixing before the work rather than during it, because the
alternative is seventeen entries in an exception list that would each be wrong.

**One is a genuine licence question, and it is narrow.** `colored` is MPL-2.0, reached only
through `dify`, the image-diffing library inside the test harness. It is the *only* flagged crate
that is development-only: 16 of the 394 packages are dev-only and that is the one with a licence
outside the list. MPL-2.0 obliges source disclosure for modified files of the covered work; it
obliges nothing about a product that was merely tested with it. So `licences.toml` gains a second
list for development-only dependencies, with MPL-2.0 permitted there and not for shipping, and
the check learns which closure a dependency is in. That is a real addition to the check: it
currently treats every dependency the same.

**One ships and is settled by turning the feature off,** as above.

*Alternative considered for the second:* permit MPL-2.0 outright. Rejected — the distinction
between what ships and what tests is worth having in the policy, and will be needed again.

### Reachability is read from the registry and the bindings, not from a list someone maintains

The check derives what it can and asks for only what it cannot. The command registry is already
enumerable, and `automation/command-line` already requires the command line to expose the whole
registry, so the command-line and agent surfaces are satisfied by construction and the check
confirms rather than demands. The interface surface is the one needing a binding.

So `crates/ui` holds a binding table — command id to the control that reaches it and the
translation key of its label — and the check compares three things: the registry, that table, and
a file of recorded absences. A command in the registry and in neither of the other two fails.
A command in the absence file and in the binding table fails as stale. A command in the absence
file and not in the registry fails as an orphan.

*Why a table rather than scanning the interface source.* The lint check already scans source
text, and that approach is right for finding a suppression anywhere in a file. It is wrong here:
"is this command reachable" is a question about structure, and a table is a structure the
interface itself uses to build its controls. Deriving the answer from the thing that does the
work means the table cannot be accurate and the interface wrong at the same time.

*Why "demonstrated" is a separate status from "bound".* A binding table entry is a claim. The
status a reviewer wants is whether a test activated the control and observed the document change.
Three statuses — reachable and demonstrated, bound but undemonstrated, deliberately absent —
report that honestly; collapsing them to two would make an untested binding look finished.

### The skeleton satisfies existing requirements; it does not add any

Each piece of the minimal application implements a subset of a requirement that already exists:
the window and the outcome reporting from `ui/application-shell`, viewport-bounded rendering and
single-cell selection from `ui/grid-view`, in-place and formula-bar editing from
`ui/formula-entry`, token-sourced colour from `ui/theming`, and registry exposure from
`automation/command-line`. The tasks name which. `ui-shell-and-accessibility` and
`automation-cli-mcp-and-sandbox` keep their requirements unchanged and extend these crates when
their turn comes.

The one thing the skeleton must get right rather than approximately is that every action goes
through `Session::execute`. A skeleton that writes a cell directly "for now" is the thing the
layering exists to prevent, and it would be invisible in a screenshot.

### Where this sits in the order

After `foundation-core-and-command-model`, and after group 1 of `workbook-model-and-editing`
(tasks 1.1–1.6, cell storage) — a grid with no cell store has nothing to draw. The rest of
`workbook-model-and-editing` is not required and keeps its place. `ROADMAP.md` records this in
the Requires and Deferred-tasks columns it already uses.

## Risks / Trade-offs

**An exemption list becomes the real answer.** If recording an absence is easier than adding a
control, the absence file grows until the check means nothing → the check reports counts, so a
growing exemption list is visible rather than quiet; and a recorded absence needs a reason, which
is harder to write than a menu entry for a command that should have one.

**Pinning 0.37 means a toolkit upgrade is a change of its own.** → Accepted deliberately. A
floating version makes the interface tests' recorded comparisons fail for reasons unrelated to
any change, which trains people to re-record them without looking.

**Snapshot comparisons are brittle across platforms.** Font rasterisation differs, so a recorded
image from one machine can fail on another → record on one platform in continuous integration and
treat a local difference as information rather than failure; prefer assertions about the
accessibility tree, which is text, over images wherever the behaviour can be stated that way.

**The interface arrives before most of the engine, so it will show an application that cannot do
much.** → That is the point, and it is also the risk: a demonstration of a nearly empty
spreadsheet can read as a worse result than a test count. The status area reporting unsupported
outcomes truthfully is what keeps it honest rather than looking broken.

**378 shipping dependencies is a large surface for a project whose first value was
self-reliance.** → Worth stating plainly rather than hiding in a lock file. The alternative,
drawing and integrating accessibility ourselves, trades dependency count for a volume of
platform code with no spreadsheet in it. The count belongs in the attribution file where it can
be reviewed.

## Open Questions

- Which font is embedded for the interface. It must cover Vietnamese including stacked marks and
  carry a licence on the permitted list; whether that is one family or a pair, and whether
  OFL-1.1 is added to the permitted list to widen the choice, can be settled when the task is
  reached without changing anything above.
- Whether the browser build is exercised in continuous integration from the start or after
  `ui/browser-build` is implemented. The toolkit choice makes it possible either way.

### Follow-up: pending interface paths retain an owner

Absence records distinguish a design decision from an implementation backlog. `until` names an
active OpenSpec change that owes the missing path. The check reports the two absence states
separately, groups pending commands by owner, and rejects unknown or archived owners, including
OpenSpec's date-prefixed archives. This does not make a pending command reachable.
