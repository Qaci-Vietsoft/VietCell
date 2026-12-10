# Design

## Context

Greenfield: the repository holds OpenSpec artifacts and nothing else. See `proposal.md` — Why for
motivation, and the six spec deltas for the behaviour this design has to satisfy.

Three constraints shape every decision below. First, the engine must stay toolkit-free so the
same code serves the desktop app, a WebAssembly build, the command line and the agent interface;
that forces the dependency direction, not just the folder names. Second, `unsafe` is forbidden
and non-test code must not panic, which removes several conventional Rust answers (arena
allocators with raw pointers, `unwrap` on invariants). Third, the clean-room rule means the
*shape* of the product is derived from public documentation and from GridCraft (MIT OR
Apache-2.0, readable, attributable), never from Microsoft's binaries.

## Goals / Non-Goals

**Goals:**

- A workspace whose dependency direction is mechanically checked, so the engine cannot acquire a
  UI dependency by accident.
- One execution entry point with a dynamic, enumerable registry, so the command line and the
  agent interface get every feature for free rather than by re-implementation.
- Value, address and error types cheap enough to put in a hot evaluation loop, and stable enough
  that changing them later is a breaking change nobody needs to make.
- A history model that is correct under grouping, failure and panics before any feature uses it.

**Non-Goals:**

- Choosing the cell storage layout, the style interning scheme or the dependency graph
  representation. Those belong to `workbook-model-and-editing` and `formula-engine`; this design
  only fixes the types they exchange.
- Choosing the GUI toolkit. The point of the layering is that this change does not decide it.
- Multi-threaded recalculation. The session is single-threaded here; parallelism is a later
  change that must not alter observable results.

## Decisions

### Layer numbers, not just a dependency list

Each crate gets an integer layer in one checked-in manifest, and an `xtask layers` check walks
every manifest and fails on a same-layer or upward edge, an unassigned crate, or a transitive
path from a sub-UI crate to a crate on the forbidden list (GUI toolkit, windowing,
graphics-surface, native dialogs).

Planned assignment: L0 `vietcell-core` (addresses, values, errors, serials), `vietcell-i18n`
(translation lookup), `vietcell-numfmt`, `vietcell-pdf`; L1 `vietcell-formula`,
`vietcell-functions`, `vietcell-spell`, `vietcell-python`; L2 `vietcell-model`,
`vietcell-calc`, `vietcell-io`; L3 `vietcell-chart`; L5 `vietcell-engine`, `vietcell-assist`;
L6 `vietcell-ui`, `vietcell-agent`; L7 `apps/*`; L8 `xtask`. Gaps in the numbering are
deliberate so a layer can be inserted without renumbering.

A crate named here need not exist yet: each change creates its crates when its turn comes, so
the manifest is the whole intended architecture and the check tolerates an entry with no crate.
A workspace crate missing from the manifest is the error the check exists to catch.

*Alternative considered:* rely on `cargo-deny`'s ban list alone. Rejected — it catches forbidden
crates but not the direction of our own edges, which is the error that actually happens.

*Alternative considered:* one big crate with modules and a lint. Rejected — module boundaries do
not stop a dependency, and the WebAssembly build needs to drop the UI crate entirely.

### Commands in a run-time registry keyed by string id

Commands register into a map from `&'static str` id to a `CommandSpec { id, label_key, menu,
shortcut, params, enabled, undoable, recordable, run }`. `Session::execute(id, params)` looks the
id up, checks `enabled`, validates `params` against the declared schema, then calls `run`.

*Alternative considered:* an enum of commands with a `match`. Rejected — the registry has to be
enumerable at run time for the command line and the agent interface to list and describe
commands, and an enum makes every new command a breaking change to a public type.

*Alternative considered:* a trait object per command. Equivalent in power; a plain struct of
function pointers and data keeps the spec declarative and inspectable, and keeps the registry
trivially testable without constructing objects.

### Parameters as a small self-describing value type, validated at the boundary

Parameters arrive as a map of name to a `Param` value (number, text, logical, address, range,
list). Each command declares a schema; `execute` validates against it and returns a parameter
error naming the offender before `run` sees anything. `run` therefore reads typed accessors that
cannot fail.

*Alternative considered:* serde-deserialize into a per-command struct. Tempting and type-safe,
but the schema then lives in Rust types that the registry cannot enumerate for the discovery
requirement, and it drags a serialization format into L5.

### Dialogs are requested by results, never opened by the engine

`run` returns `CommandOutcome` carrying one of: `Done`, `DoneWithWarnings(Vec<Warning>)`,
`Partial { done, not_done }`, `Unsupported(reason_key)`, `Failed(error)`, plus an optional
`UiRequest::Dialog(spec)`. The engine never blocks on input, which is what makes the same command
usable from the agent interface. The interface decides whether to honour a dialog request.

This is also how the "never present partial behaviour as success" rule becomes mechanical rather
than cultural: `Unsupported` and `Partial` are distinct variants that the command line, the agent
interface and the GUI all have to render, so there is no code path that quietly succeeds.

### The never-crash guard uses `catch_unwind` around `run`

`execute` snapshots the document, selection and history handles, calls `run` inside
`std::panic::catch_unwind`, and on a caught panic restores all three and returns `Failed`. This
requires the release profile to keep `panic = "unwind"`.

The transaction boundary is explicit. Without an open undo group, recovery restores the
pre-command checkpoint. Inside one or more nested groups, recovery first restores that
checkpoint, then rolls back and closes the outermost group on the targeted document. The
history predating the group is retained and no undo step is created for the failed group.
The session remains usable; failure identifies the canonical command even through an alias.
The guard surrounds dispatch, including enablement and command execution, so a predicate
defect is contained too. A panic in the `grouped` caller closure restores its outer checkpoint.

*Trade-off accepted:* `panic = "abort"` would produce slightly smaller, faster binaries. The
guard is worth more: a spreadsheet that loses a document to one bad formula is unusable, and we
cannot prove the absence of panics in dependencies.

*Note:* the guard is a backstop, not a licence. The no-panic rule still applies to our code, and
clippy lints for panicking constructs stay denied.

### Values: a five-variant enum with inline text

`Value { Blank, Number(f64), Text(CompactString), Logical(bool), Error(CellError) }`. `CellError`
is a C-like enum, not a string, so matching is exhaustive and the interchange text is produced by
one function. Dates are `Number` plus a format — there is no `Date` variant, which removes a
whole class of "date arithmetic" special cases.

*Alternative considered:* a decimal type for money. Rejected for the engine: the file formats and
every documented function semantic are specified on binary doubles, so a decimal engine would
disagree with the files it must round-trip. Money presentation is a number-format problem, and
the spec requires we not show digits the stored value lacks.

*Open point deliberately deferred:* whether `Text` interns. Interning is a storage decision for
`workbook-model-and-editing`; `Value` only has to be cheap to clone.

### Addresses are packed integers with anchor flags

`CellAddr { row: u32, col: u32, row_abs: bool, col_abs: bool }` with the grid bounds checked at
construction, so no later code can hold an out-of-range address. A1 and R1C1 are *printers and
parsers over the same type*, not two types; R1C1 needs a base cell passed in, which keeps the
address itself context-free.

Anchoring is part of equality because the spec requires `A1` and `$A$1` to be distinct addresses
denoting the same cell — reference adjustment during copy and fill depends on it.

### Calendar arithmetic from `chrono`, never hand-rolled

Serial-to-date conversion goes through `chrono::NaiveDate`, with the 1900 system implemented as
an offset plus one explicit interchange shim for serial 60. That shim is the only place the
non-existent 1900-02-29 exists; it is a documented compatibility rule with its own test, and the
1904 path cannot reach it.

### Translation: compile-time-extracted keys, run-time catalogues

A `t!("English source text")` macro both looks the string up at run time and marks it for
extraction; an `xtask i18n` pass walks the source, builds the catalogue of keys, and reports
per-language coverage. Named placeholders (`{count}`, `{sheet}`) let a translation reorder them.
Lookup misses fall back to the key, which *is* the English text — so the fallback requirement is
satisfied by construction rather than by a placeholder string.

*Alternative considered:* Fluent (ICU-style, `.ftl` files). More capable for plurals and gender,
and worth revisiting, but it needs an identifier per string, which means a missing translation
falls back to an identifier rather than to readable English. For a two-language first release the
English-as-key trade is better; the macro hides the lookup, so moving to Fluent later touches one
crate.

*Note on Vietnamese:* Vietnamese has no grammatical plural agreement, so the plural machinery
that usually forces an ICU-style solution is not load-bearing for our two launch languages.
English plurals are handled with explicit variant keys.

### Where GridCraft is used, and how it is recorded

GridCraft is read as a reference for the shape of the layer graph, the command-registry pattern
and the undo-group semantics. Those are ideas, and ideas need no attribution. If any GridCraft
*code* is reused verbatim, the same change adds its file, licence and origin to
`ATTRIBUTION.md`, which `xtask assets` checks. This design reuses no code.

## Risks / Trade-offs

- **The registry's string ids become a public API people script against.** → Treat an id change
  as breaking; add a deprecation alias table in the registry before ever renaming one, and cover
  the alias path with a test.
- **`catch_unwind` needs the restored state to be genuinely independent of the panicking run.** →
  Restore from a snapshot taken before `run`, not by replaying inverse operations, and test it
  with a command that panics deliberately mid-edit.
- **English-as-key makes every English wording fix a translation break.** → The coverage report
  must list newly-missing keys so a wording change is visibly a translation task, and wording
  churn in shipped strings needs a reason.
- **A self-describing parameter type is weaker typing than serde structs.** → Validate once at
  the boundary and give `run` infallible accessors, so the weakness is confined to one layer and
  covered by schema tests.
- **Layer numbers with gaps invite argument about where a new crate goes.** → The manifest is
  checked in and reviewed; a layer change is its own change, not a side effect of a feature.
- **The 1900 serial-60 shim is a deliberate wrong answer.** → Confine it to one function, name it
  for what it is, test both systems, and document it in the spec so no future contributor
  "fixes" it.

## Migration Plan

No migration: nothing exists yet. Deployment order matters, though — the layer check and the
`unsafe`/panic lint configuration land in the first task, before any crate has content, so no
change ever has to retrofit them. Rollback is deletion.

## Open Questions

- Whether the agent interface should expose the raw parameter schemas or a narrowed subset.
  Deferrable: `automation-cli-mcp-and-sandbox` owns it, and either answer reads the same registry.
- The exact step count and memory figures for the history budget. Deferrable: the spec requires
  documented values and the trimming behaviour, not specific numbers; they are tunable once there
  is a workload to measure.
