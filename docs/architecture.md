# Architecture

How VietCell is put together, and which of those decisions are enforced by a check rather than
by review. Everything here is checked by `cargo xtask ci`; where a rule is only partly
checkable, this document says which part is not.

The authority for the layer assignment is [`layers.toml`](../layers.toml), not this page. A test
in `xtask` compares the two in both directions, so a crate named here that is not assigned a
layer fails, and so does a crate assigned a layer that this page never mentions.

## Layers

Every crate has exactly one layer, and **a crate may depend only on crates in strictly lower
layers**. There is no exception and no mechanism for one. The numbering is sparse on purpose:
the gap at 4 leaves room to split layer 3 or 5 later without renumbering everything above it.

| Layer | What lives there | Crates |
|---|---|---|
| **L0** | Vocabulary and self-contained formats. Depends on nothing else in VietCell. | `vietcell-core`, `vietcell-i18n`, `vietcell-numfmt`, `vietcell-pdf` |
| **L1** | Language and text processing over the layer-0 vocabulary. | `vietcell-formula`, `vietcell-functions`, `vietcell-spell`, `vietcell-python` |
| **L2** | The document: what is stored, how it recalculates, how it is read and written. | `vietcell-model`, `vietcell-calc`, `vietcell-io` |
| **L3** | Toolkit-free drawing: geometry and primitives, no surface and no window. | `vietcell-chart` |
| **L5** | The session: documents, the command registry, history, and assistance over them. | `vietcell-engine`, `vietcell-assist` |
| **L6** | Interfaces a person or an agent drives. **The first layer allowed a GUI toolkit.** | `vietcell-ui`, `vietcell-agent` |
| **L7** | Binaries. Each wires one interface to the engine and owns its platform concerns. | `vietcell`, `vietcell-cli`, `vietcell-web` |
| **L8** | Repository tooling. Not shipped, not depended on by any product crate. | `xtask` |

`xtask` is assigned a layer rather than exempted, because the rule is that *every* crate has
exactly one. Putting it above the applications says the truthful thing: it may use anything
below it, and nothing in the product may use it.

A crate named in `layers.toml` need not exist yet. The specification plans sixteen changes and
each creates its crates when its turn comes, so the manifest is the whole intended architecture
and the check tolerates an entry with no crate behind it. The reverse is the error the check
exists to catch: a crate in the workspace with no entry in the manifest.

### Why the engine comes first

The layering exists to keep one property true: **every feature works without the GUI**. The
interface is a client of the engine, never the place behaviour lives. Three consequences follow,
and each is checked:

- The engine and everything below it must build and run with no interface crate present.
- Every state change goes through a registered command, so whatever a panel can do, the command
  line and the agent interface can do too.
- The interface can be replaced — a different toolkit, a browser build, no interface at all —
  without touching anything below L6.

## The forbidden-dependency rule

**No crate below L6 may depend, directly or transitively, on a GUI toolkit, windowing,
graphics-surface or native file-dialog crate.** The specification states these as categories so
the toolkit stays a later decision; the concrete crate names are listed in `layers.toml` under
`[forbidden]`, grouped by category. Add a name there when a new one appears; never add an
exception below L6.

`cargo xtask layers` reports the shortest path from the offending crate to the forbidden one,
because the useful question about a transitive edge is which dependency pulled it in — for
example `vietcell-calc -> some-helper -> winit`, not merely "calc reaches winit".

### Which dependency kinds count

This differs by rule, deliberately.

- **Layer edges count every kind, dev-dependencies included.** A test in a layer-0 crate that
  reaches for the interface crate is exactly the mistake layering prevents, whether or not it
  ships.
- **The forbidden closure counts normal and build dependencies only.** The requirement is about
  what the engine resolves when it is built, and dev-dependencies are not resolved for a normal
  build.

### A limitation worth knowing

`cargo xtask layers` reads `cargo metadata --all-features`. That resolve graph **unions
platform-conditional dependencies** rather than resolving them per target, so once
`vietcell-ui` carries a toolkit and `vietcell-web` carries browser-only dependencies, it may
show an edge that does not exist for a given target. It is the fast approximation, run on every
change.

The authoritative per-target confirmation is building the engine and everything below it alone
and inspecting the resolved graph with `cargo tree`, which is what the integration check in this
change does. Treat a disagreement between the two as the `cargo tree` result being right.

## Unsafe code is forbidden

`[workspace.lints.rust] unsafe_code = "forbid"` in the workspace manifest. **VietCell declares
no module exempt from this rule**, and there is no path to one:

- An `unsafe` block or an `unsafe` function body fails to compile.
- `forbid` rather than `deny` is the point: adding `#[allow(unsafe_code)]` is itself a compile
  error (`E0453: allow(unsafe_code) incompatible with previous forbid`), so a local exemption
  cannot be written at all.
- Lowering `forbid` to `deny` in the manifest would compile and would make every local exemption
  work again, so `cargo xtask lints` fails on that edit.

## Non-test code does not panic

Non-test code must not panic on any input — malformed files, hostile formulas, values at the
grid bounds. A fallible operation returns an error the caller can report instead of aborting.

Four clippy lints are **denied**, not warned, in `[workspace.lints.clippy]`: `unwrap_used`,
`expect_used`, `panic`, `indexing_slicing`.

Tests are exempt, through `clippy.toml` rather than through attributes:

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
```

The distinction matters. These keys *scope* the lints to non-test code, which is what the
requirement asks for. An `allow` or `expect` attribute, by contrast, silences the lint where it
fired — so **every such attribute naming a guarded lint is a violation**, and `cargo xtask
lints` fails on it, naming the file, the line and the attribute. A lint is a thing to fix, not a
thing to turn off.

`panic = "unwind"` is kept on the release profile. The never-crash guard wraps command execution
in `catch_unwind` and restores the document, selection and history from a pre-run snapshot;
aborting on panic would turn a recoverable command failure into a lost document.

### Nothing partial is reported as success

A command's outcome is one of `Done`, `DoneWithWarnings`, `Partial`, `Unsupported` or `Failed`.
`Partial` and `Unsupported` are distinct variants precisely so neither can be rendered as
success — in the interface, on the command line, or in an agent result. The same discipline
applies to the checks themselves: `cargo xtask ci` reports a check as passed, failed or
**skipped**, never collapsing a skip into a pass, and `--no-skips` turns a skip into a failure
where a sign-off demands that nothing was passed over.

## Clean room and provenance

VietCell targets Microsoft Excel's observable behaviour. The boundary is strict:

**Permitted sources.** Public documentation, published interchange specifications
(ECMA-376 / ISO-IEC 29500), and observation of the product as a user. A requirement describing
another product's behaviour records which public document or observation it came from.

**Not permitted.** Decompilation; reading another product's installation; copying code, assets
or interface wording. An agent that writes VietCell code does not operate the target product or
read its install; an agent that observes the product writes a behaviour specification only.

**Naming.** A user-visible feature is never named with another company's trademarked product or
feature name. Features are described in VietCell's own words.

**GridCraft** is readable under MIT-OR-Apache with attribution, and is used as a reference for
engineering approach. Code is not copied from it.

### What the provenance check enforces

`cargo xtask assets` is the mechanical half, and it cannot see intent — it checks what is
recordable:

- Every file under `assets/` has a row in [`ATTRIBUTION.md`](../ATTRIBUTION.md) naming where it
  came from. A row with a blank origin records nothing and fails.
- Every third-party dependency has a row with its licence. A direct dependency must also say
  why it is here; a transitive one arrives as a consequence and only needs listing.
- A row for a file or crate that no longer exists fails, so the record cannot drift into
  fiction.
- A recorded licence that no longer matches what the crate declares fails, so a relicence cannot
  pass unnoticed.
- Every licence must be satisfiable from the `permitted-shipping` or `permitted-development` list in
  [`licences.toml`](../licences.toml).

Licence expressions are **evaluated as SPDX defines them**, not compared as strings. `OR` lets
the project choose one side, `AND` requires both, `AND` binds tighter than `OR`, and
`WITH <exception>` is part of the identifier because a different exception is a different
licence. The dependency tree already contains a case string matching gets wrong: `unicode-ident`
declares `(MIT OR Apache-2.0) AND Unicode-3.0`, which passes only because `Unicode-3.0` is
permitted as well, while `memchr`'s `Unlicense OR MIT` passes on MIT alone.

The clean-room rules about copying and naming are **not mechanically checked**. They are a
review obligation, recorded per change.

## Running the checks

One command runs everything, locally and in CI:

```
cargo xtask ci              # fmt, clippy, test, layers, assets, lints
cargo xtask ci --no-skips   # as above, but a check that did not run is a failure
```

The individual checks, when you want one:

| Command | What it enforces |
|---|---|
| `cargo xtask layers` | the layer graph and the forbidden-dependency rule |
| `cargo xtask assets` | asset and dependency provenance, and permitted licences |
| `cargo xtask lints` | that no guarded lint is silenced instead of fixed |

CI runs `cargo xtask ci --no-skips` on an Ubuntu and a Windows runner. Two platforms because the
checks walk directories and normalise path separators, while the project is developed on Windows
and CI would otherwise only ever run on Linux.

The compiler is pinned in `rust-toolchain.toml`. Formatting, workflow validation and CI policy
tests run before the native matrix; a separate wasm check verifies the byte codecs. `ci-gate`
requires all of these jobs to succeed, including both native platforms. Windows preview packaging
runs separately after successful CI on the current main revision. See [CI/CD](ci-cd.md) for cache
retention, artifacts and the small-PR integration process.

## Reachability

Every command the registry holds must be reachable from a surface, or carry a recorded reason it
is not. A command the interface cannot reach is not a smaller feature: it is a feature a person
cannot use, while the registry, the command line and the agent all report it as present.

The command line and the agent interface reach the whole registry by construction, because they
take an identifier. Only the interface needs a binding, so only the interface can be short of
one, and `interface` is the only surface a record names today.

`cargo xtask reachability` compares three things that can each be right while the others are
wrong:

- the registry, read by opening a session, because a session registers its own history and
  document-lifecycle commands on top of the workbook ones;
- the binding table at `crates/ui/src/commands/bindings.rs`, read from its source so that a label
  written inline can be told from one that went through the translation system;
- the recorded absences at `reachability.toml`, each naming a command, a surface and a reason.

It reports four statuses: **reachable and demonstrated**, **bound but undemonstrated**,
**absent by design**, and **absent pending a named change**. An absence without `until` is a
design decision; an absence with `until` names the OpenSpec change that owes the interface path.
The report lists these pending paths by owner instead of counting them as settled decisions.
The check reads `openspec/changes` and its archive to reject an unknown or archived owner.
Archive names with a `YYYY-MM-DD-` prefix are matched to the original change name. A demonstration is a test named `reaches_<command>`
in `crates/ui/tests/it/reachability.rs`, found by that convention so there is no second table to
keep in step with the first; it activates the control a person would use and asserts the document
changed through the session rather than on screen.

The check fails on: a command with no path and no record, naming the command and the surface; a
command both bound and recorded absent, which means one of the two is stale; a record for a
command the registry no longer holds; a record with an empty reason; a pending absence naming
an unknown or archived change; a label written inline
instead of as a translation key; a path reachable only by typing an identifier, which a person
who does not know the identifier cannot find; and a binding with no demonstration. A documented
keyboard shortcut does count as a path, and its kind is reported.

The toolbar is built from the table rather than written alongside it, so removing an entry
removes the control. A demonstration finds its control by the control's translated name, so
renaming a control fails its test rather than silently unbinding the command.

## Interface dependency policy

The runnable shell uses published egui, eframe and egui_kittest, pinned at 0.37.0
in the workspace manifest. The table extras of the same family are intended but not
declared yet: a crate declared before anything uses it fails `cargo clippy -D
warnings` as an unused dependency, so they arrive with the task that first draws a
table. Toolkit dependencies are confined to layer 6 and above. eframe enables accesskit (assistive technology), clipboard, wgpu (one
surface backend across desktop and web), x11 and wayland. The development-only
harness enables wgpu and snapshot. Default fonts are disabled: the interface embeds
its own Vietnamese font. Dependency optimisation belongs in the repository profile.

The reference project GridCraft (https://github.com/storytold/gridcraft, MIT OR
Apache-2.0) informed the initial published-crate choices. At the operator's request, its icon
renderer, ribbon widgets and ribbon layout are now reused under MIT in
`crates/ui/src/gridcraft`, adapted to VietCell commands, translations, tokens and fonts.
`ATTRIBUTION.md` and `third_party/gridcraft` retain the source revision and full licence. Its internal craft-*
libraries are not reused, including craft-ui, craft-theme, craft-window, craft-host,
craft-behavior, craft-keymap, craft-update, craft-print and craft-web-api. More such
internal libraries exist in the current reference; none are accepted implicitly.

`licences.toml` separates shipping and development lists. Normal and build edges
from product workspace crates form the conservative shipping closure. Repository
xtask and dev-dependencies form the development closure. A dependency present in
both uses the shipping policy. MPL-2.0 is accepted only for development tools;
modifications to those tools remain subject to their terms. `assets` reports a
changed closure instead of automatically updating the record. After reviewing a
change, run `python tools/update-attribution.py --write` to regenerate the table;
new direct dependencies require an explicit `--reason NAME=TEXT`.

The evaluator deliberately accepts legacy slash-OR syntax between recognised
licence identifiers, such as `MIT/Apache-2.0`. It leaves custom identifiers containing
a slash intact. SPDX AND/OR precedence and exception handling remain the same.
