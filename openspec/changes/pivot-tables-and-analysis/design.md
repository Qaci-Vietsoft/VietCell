# Design

## Context

See `proposal.md` — Why. Ranges and tables come from `workbook-model-and-editing`; the formulas
what-if analysis manipulates and the recalculation it triggers come from `formula-engine`; the
aggregation and statistical functions come from `function-library`; charts over pivot output come
from `charts-and-visual-objects`.

Two things distinguish this change from the ones before it. It is the first place VietCell holds a
*derived* dataset — a cache that is neither the user's input nor a computed cell — which raises
staleness as a first-class concern. And it is the first place VietCell runs a numerical method
whose answer may be wrong in a way the user cannot see, which makes convergence reporting a
design problem rather than a nicety.

## Goals / Non-Goals

**Goals:**

- A pivot cache cheap enough to rebuild and small enough to save, with staleness always visible.
- Aggregation computed from records, never from displayed values, so a grand total of averages is
  correct.
- A numerical layer whose outcome type cannot express "optimal" when it only found "feasible".
- Data tools that report what they skipped, because skipping silently is how data gets quietly
  corrupted.

**Non-Goals:**

- External data sources and a query-folding transformation layer. A file's connection is reported
  as unsupported, never silently reconstructed.
- A multidimensional model with inter-table relationships and its own expression language.
  Declared absent.
- Beating a dedicated solver. The optimizer handles the problem classes it declares and refuses the
  rest by name.

## Decisions

### The pivot cache is a columnar snapshot with interned distinct values

A cache holds, per field, the distinct values once (interned) plus a per-record index into them.
That makes grouping and filtering integer work rather than string work, keeps the cache small
enough to serialize, and makes the distinct-item list — needed by slicers and filter lists — free.

*Alternative considered:* recompute from the live range on every change, no cache. Rejected on two
counts: the published file formats carry a cache, so round-tripping one we did not build requires
modelling it anyway; and a pivot report that reflows while a user edits the source is hostile.

*Consequence the spec makes explicit:* the report is stale until refreshed, and staleness is
reported everywhere. Hiding it would be worse than the staleness.

### Aggregation runs over record indices, so subtotals are never sums of subtotals

A result cell's value comes from applying the aggregation to the set of record indices that fall in
its row-item and column-item intersection. Subtotals and grand totals apply the same aggregation
to the larger index set. There is no code path that adds up displayed cells — which is why the
average grand total is correct, and why the spec asserts it as a scenario rather than hoping.

### Value display variants are a second pass over the aggregated grid

Percentage-of-total, running total, rank and difference are computed from the aggregated results
grid, not from the records. Keeping them a separate pass means a new variant does not touch
aggregation, and the zero-base case has one place to report the division error.

### Grouping is a derived field over the cache

Grouping a date or numeric field creates a derived field whose values are band labels, computed
from the cache's distinct values. Ungroupable values map to a reported "other" band rather than
being dropped — the honest-reporting rule applied to a place where dropping would be invisible.

Date grouping uses `chrono` through the core serial module; band labels format through the locale,
which is how Vietnamese month names appear without a branch here.

### Calculated fields evaluate against aggregated values, and the basis is documented

`formula-engine`'s evaluator is reused with the aggregated cell values bound as the field names.
The basis matters and is easy to get wrong: a ratio field must divide the aggregates, not aggregate
the ratios. The spec states it; the implementation binds aggregates, and a test asserts the
difference on data where the two answers differ.

### Slicers are objects whose selection lives on the shared cache

A slicer's selected-item set is stored against the cache's field, not against one pivot table.
That is what makes one slicer filter several pivot tables without a synchronization mechanism:
they all read the same filter state. Connections are a list on the slicer, and disconnecting
removes the pivot table from it rather than copying filter state around.

### Pivot output is a managed range that refuses to overwrite

The pivot table owns an output rectangle. A refresh that would grow over foreign content fails and
reports the conflict, leaving the previous output. Overwriting a user's data to make a refresh
succeed is exactly the kind of silent damage the project forbids.

### The numerical layer's outcome is an enum, not a value plus a flag

```
SolveOutcome {
  Optimal { objective, vars },
  Feasible { objective, vars, why_not_proven },
  Infeasible { violated },
  LimitReached { kind, best_so_far },
  OutOfScope { reason },
}
```

A caller cannot read a solution without seeing which case it is. This is the design answer to "an
optimizer that did not converge must not look like one that did" — the type makes the distinction
unavoidable rather than depending on a caller checking a boolean.

Goal seeking uses the same shape with a simpler variant set, and restores the input cell on a
non-converged automation call unless the caller asked to keep the closest value.

### Methods are declared, scoped, and refuse what they cannot do

The optimizer declares its problem classes (linear with continuous variables; linear with integer
restrictions via branch and bound; smooth nonlinear via a local method). A model outside them
returns `OutOfScope` naming why. A local method's result is `Feasible`, never `Optimal`, because
local optimality is not what the word means to a user.

Stopping criteria and tolerances are constants documented in `docs/what-if.md`, with a test
comparing the document to the constants — the same pattern used for every other documented limit
in the project.

### Constraint satisfaction is verified after the search, independently

Whatever the method reports, the returned solution is re-checked against every constraint using
the workbook's own recalculation. A violation beyond tolerance turns the outcome into a reported
failure. The search and the verification are separate code paths on purpose: a bug in the search
should not be able to certify itself.

### Data tools share one "report what you skipped" result shape

Every data tool returns counts plus a list of skipped or partial locations with reasons, mapped
onto the command outcome's warning and partial variants. Text-to-columns and the delimited-text
importer share the same preview and column-typing code, so a leading zero behaves identically
whether data arrives from a file or from a split.

### Pattern fill infers, reports, and leaves gaps

Inference produces a transformation plus the set of rows it applies to. Rows outside that set are
left empty and named. The alternative — extending a guess to rows it does not fit — produces data
that looks filled and is wrong, which is unrecoverable once the user saves.

Transformations operate on characters, not bytes, so Vietnamese text is not cut mid-character.

## Risks / Trade-offs

- **A cache that can be stale will be stale when someone takes a decision from it.** → Staleness is
  reported in the interface, in the command line and in automation results, and a drill from a stale
  cache says so.
- **Preserving a cache from a file we did not write is a fidelity minefield.** → Keep the cache
  model close to what the format expresses, retain unmodelled cache content opaquely as
  `file-formats-print-and-export` does for other parts, and report what is not understood.
- **Branch and bound can be slow enough to look hung.** → Time and iteration limits are documented
  and enforced, the search is cooperatively interruptible like recalculation, and `LimitReached`
  carries the best solution found.
- **An independent constraint re-check doubles some work.** → Worth it: it is the only thing
  standing between a search bug and a confidently-wrong answer.
- **Calculated fields invite users to expect formula semantics that do not hold over
  aggregates.** → Document the basis, and make the interface's field editor state it where the
  formula is written.
- **Pattern fill is inherently a guess.** → Report the rows it filled and the rows it did not;
  never extend beyond the inferred set; keep it one undo step.
- **Pivot tables interact with every structural edit.** → Source, output and cache ranges join the
  structural coverage test, so a new structural operation that forgets them fails.

## Migration Plan

No migration. Order: the cache and aggregation land first with their correctness tests (the
average-grand-total case among them); display variants, grouping and calculated fields next;
slicers and timelines after, since they depend on cache filter state; what-if and the optimizer
last, as they are independent of the pivot work and are the riskiest numerically.

## Open Questions

- Whether to support a nonlinear method beyond a local one. Deferrable: the spec requires the
  method's scope to be declared and out-of-scope models refused, which holds for any method set.
- Whether pivot caches should be shareable between pivot tables built on the same range.
  Deferrable: slicer filter state already lives on the cache, and sharing is an optimization that
  changes no requirement.
