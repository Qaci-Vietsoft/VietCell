# Design

## Context

See `proposal.md` — Why. `formula-engine` already specifies how a call is parsed and how operands
are shaped; this change decides how hundreds of function bodies are declared, how the engine feeds
them, and how the project reports where the library stands.

The dominating constraint is scale. There are on the order of five hundred functions. Any rule
that each function body has to *remember* — coerce this argument, ignore text in that range, lift
over arrays — will be forgotten in some of them, and the resulting defect is a silently wrong
number. So the design's job is to move every shared rule out of the bodies and into the registry
and the calling machinery.

## Goals / Non-Goals

**Goals:**

- A declaration format where arity, argument shapes, volatility and help are data, so the engine
  can enforce them uniformly and the interface can render them without a second catalogue.
- Function bodies that receive already-validated, already-shaped arguments and cannot perform
  input or output.
- A coverage report that cannot flatter us: present, working and incomplete counted separately,
  against a cited list.
- Tests that catch the edge cases, not the happy path.

**Non-Goals:**

- Specifying each function's semantics here. That is per-function implementation work under the
  coverage obligation, sourced from public documentation.
- User-defined functions in a scripting language. Formula-level lambdas are
  `formula-engine`'s; a macro language is `automation-cli-mcp-and-sandbox`'s.
- Matching another product's floating-point results bit for bit. We match documented behaviour
  within a stated tolerance; chasing identical last bits is unachievable and not useful.

## Decisions

### A declarative `FnSpec` plus a plain function pointer

```
FnSpec {
  name: &'static str,
  category: Category,
  args: &'static [ArgSpec],      // kind, shape, required/optional/repeating, help key
  ret: RetShape,
  volatile: bool,
  completeness: Completeness,    // Working | Incomplete(&'static str)
  desc_key: &'static str,
  run: fn(&Args) -> Value,
}
```

Registration happens through a declarative macro that makes a missing description or a help entry
whose argument does not exist a compile error. The registry is a sorted static table, so
enumeration is cheap and deterministic — which the "category listing is stable" requirement needs.

*Alternative considered:* a trait per function with methods for metadata. Rejected — five hundred
trait impls is five hundred places to forget a method, and the metadata stops being data the
interface can walk.

### The engine validates and shapes arguments; bodies get an infallible `Args`

Arity check, shape coercion, range-versus-direct treatment and error propagation all happen in the
caller, before `run`. `Args` exposes typed accessors that cannot fail, because anything that could
fail already did. A body that wants to coerce is a code smell the review can see, and a
`clippy`-style lint on the functions crate forbids calling the coercion API from a body.

This is the single most important decision here: it is what makes "text in a range is ignored but
coerces when direct" true for every function rather than for the ones whose author remembered.

### Omitted is a distinct argument state, not a blank

`ArgValue` has `Omitted` alongside `Blank`. The parser already distinguishes an empty position
between separators from an absent trailing argument; the registry carries the documented default
for trailing omission. Collapsing these three into one is the classic source of off-by-one
disagreement in lookup and financial functions.

### Array lifting is driven by the declared shapes, in the caller

If every argument is declared scalar and any actual argument is an array or multi-cell reference,
the caller broadcasts and loops, calling `run` per element. A function declaring a range or array
argument is never lifted. The body therefore never contains a loop over cells "just in case".

Per-element error preservation happens in the caller's loop too, so no body needs to check.

### Purity is enforced by the crate's dependency graph, not by review

`crates/functions` is layer 1: it cannot depend on the model, the engine, or anything with
filesystem or network access, because the layer check forbids it. So "no function performs input or
output" is enforced by the architecture, not by a test that hopes to notice. The clock and the
random source are passed in through the evaluation context for the functions that declare
volatility — there is no ambient access to either.

*This is why the layer graph exists.* It converts a discipline into a compile failure.

### Completeness is in the type, and the caller renders the refusal

`Completeness::Incomplete(reason_key)` on the spec, plus the convention that a body returning
`Value::Error(Unsupported)` carries the case. The caller turns either into the command outcome's
`Unsupported` variant, which `engine/command-registry` already requires every surface to render
distinctly from success. A function marked `Working` whose body can return the unsupported error
fails a test — the two must agree.

Functions that would need network or external data are simply not registered; the coverage report
reads a separate `DELIBERATELY_ABSENT` table so the absence is reported rather than invisible.

### The coverage report is generated from the registry and a cited snapshot

`xtask functions-report` compares the registry against a committed snapshot of a published
function list, with the list's URL and retrieval date in the snapshot's header, and writes a
committed Markdown document. The check fails when the document is stale, so the published number
cannot drift from the code. A snapshot older than the documented refresh interval makes the report
say "stale", which is honest reporting rather than a silent lie.

*Note on sourcing:* the list is taken from the vendor's public documentation page. That is the
clean-room-permitted route and it is what makes the number checkable by anyone.

### Accuracy is asserted as tolerance against independent references

Test expectations for numeric functions come from references computed outside VietCell, cited in
the test file. Assertions are against a documented tolerance. A test that asserts a float exactly
equals what our implementation currently returns is a lock on today's bug, and a lint flags exact
float equality in the functions crate's tests.

### Help lives in the translation catalogue, keyed by English

Description and argument help are translation keys, so `localization/translation-system`'s
coverage report covers them and a missing Vietnamese string falls back to readable English rather
than an identifier. Search indexes the active language's text *and* English, which is what lets a
Vietnamese word find an English-named function.

Search is diacritic-insensitive — the one place the project deliberately departs from the
diacritic-sensitive default, because a user typing a search term should not have to produce tone
marks. It is stated in the spec so it reads as a decision, not an inconsistency.

### Recently-used is user preference state, never workbook state

Stored in the user's preferences file. Putting it in the workbook would leak one person's habits
into a shared file and make a saved workbook differ for no semantic reason — the spec asserts both.

## Risks / Trade-offs

- **Five hundred functions is the project's largest body of work and the easiest to rush.** → The
  coverage report's three-way split makes rushing visible; `Incomplete` is a legitimate state to
  ship, and lying about it fails a test.
- **Centralized argument handling means a bug there is a bug everywhere.** → Test the calling
  machinery itself exhaustively against the argument-rule matrix, independently of any particular
  function.
- **A tolerance-based assertion can hide a real regression.** → Set each tolerance from the
  function's documented accuracy, not from what passes; review a widened tolerance as a behaviour
  change.
- **The published list we compare against can change under us.** → It is a committed snapshot with
  a date; refreshing it is a visible change with a visible diff.
- **Diacritic-insensitive search may surprise a user expecting exact matching.** → It applies to
  *function search only*, never to data lookup, and the spec says so in both places.
- **Per-element lifting in the caller could be slow for large ranges.** → Benchmark the lifted
  path; if a hot function needs a vectorized body it can declare an array argument and handle the
  shape itself, which is an explicit, reviewable exception rather than the default.

## Migration Plan

No migration. Order: the registry, the argument-handling machinery and its rule-matrix tests land
before any function body, so no function is written against unfinished calling conventions. The
coverage report lands next, so the first batch of functions is measured from the start.

## Open Questions

- Whether to expose a stable identifier per function for automation in addition to the name.
  Deferrable: the name is the interchange contract and suffices; an identifier would be additive.
- The documented length of the recently-used list. Deferrable: the spec requires a documented
  bound, not a particular number.
