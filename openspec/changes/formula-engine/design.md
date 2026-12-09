# Design

## Context

See `proposal.md` — Why. The vocabulary (`Value`, addresses, errors) comes from
`foundation-core-and-command-model`; the cells, names and tables being referenced come from
`workbook-model-and-editing`; the argument separator and decimal separator at entry come from
`locale-and-number-formats`.

The hard constraint is the no-panic, no-stack-overflow rule meeting a recursive language. A
formula is a tree, parsing and evaluating trees is naturally recursive, and a user can paste a
formula with ten thousand nested parentheses. Every structural decision below is shaped by that.

## Goals / Non-Goals

**Goals:**

- A parser and printer that round-trip, with the locale confined to a dialect parameter.
- An evaluator whose coercion and error behaviour is the value model's, not a second
  implementation of it.
- Recalculation proportional to what changed, with range dependencies costing one edge.
- Bounded everything: depth, array size, edge count — each with a named error, each documented.

**Non-Goals:**

- The function catalogue. `function-library` owns which functions exist and what each computes;
  this change owns how a call is parsed, how arguments are shaped, and how results are handled.
- Parallel recalculation. Specified single-threaded; parallelism is a later change that must
  produce identical values.
- Compiling formulas to bytecode. The tree interpreter is the baseline; a compiler is an
  optimization to consider only with benchmark evidence.

## Decisions

### Two crates: syntax at layer 1, evaluation at layer 2

`crates/formula` (L1) holds the tokenizer, parser, syntax tree, printer and the reference
transform. It knows nothing about workbooks — it is pure syntax, so it can be tested
exhaustively and fuzzed without building a document. `crates/calc` (L2) holds the evaluator and
the dependency graph, and depends on `model`.

This split is why reference adjustment can be specified as a pure tree-to-tree transform:
`workbook-model-and-editing`'s structural rewrite pass calls it per formula without any
evaluation machinery present.

### Explicit-stack recursion everywhere a user controls the depth

The parser is Pratt-style (precedence climbing) over an explicit operand/operator stack rather
than recursive descent; the printer walks the tree with an explicit worklist; the evaluator keeps
its own frame stack. Depth limits are then a check against a counter, not a hope about the native
stack.

*Alternative considered:* recursive descent with a depth counter and a large thread stack.
Rejected — "large enough" is unprovable, and the spec requires that a maximally nested tree
*print* without overflowing, which a recursive printer cannot promise.

### Parsing takes a `Dialect`; the tree holds no locale

`parse(text, &Dialect)` and `print(&Ast, &Dialect, Notation)`. A `Dialect` supplies the argument
separator, the array row and column separators, and the decimal separator. The interchange
dialect is a constant; a locale dialect is derived from the active locale.

This is the whole of the locale story for formulas, and it is why the spec's "one formula, two
surfaces, no drift" scenario is testable: the formula bar and the file writer differ only in which
dialect they pass.

The ambiguous-comma case under vi-VN is detected in the parser: when the dialect's decimal
separator is a comma, a bare comma at argument position is a hard error with a position, never a
guess. Guessing would silently change a user's numbers, which is the worst failure a spreadsheet
can have.

### References keep their anchoring in the tree; adjustment is a tree transform

A `Ref` node stores row and column with anchor flags, exactly as `CellAddr` does, plus optional
sheet qualification. Adjustment (`adjust(ast, &Transform) -> Ast`) rewrites nodes and replaces an
out-of-bounds result with a `RefError` node. The transform describes copy offsets, moves, and
structural insert/delete as data.

Keeping anchoring *in the tree* rather than resolving at evaluation is what makes copy, fill and
structural edits one mechanism instead of three.

### Structured references resolve by table identity, not coordinates

A structured reference node stores the table's identity and the column's label, never a range.
Resolution happens at evaluation against the table's current extent. That is why the spec can
promise a structured reference survives a table move with its *text unchanged* — there is nothing
positional to rewrite.

### The dependency graph has cell nodes and range nodes

Edges run from a formula cell to either a cell node or a *range node*. A write to a cell marks
dirty: its own cell node's dependents, plus every range node whose rectangle contains it. Range
nodes are indexed per sheet by a structure that answers "which ranges contain this cell" without
scanning them all.

*Alternative considered:* expand a range dependency into per-cell edges. Rejected outright — a
whole-column aggregate would be a million edges, and the spec requires one.

*Alternative considered:* skip range nodes and re-scan all range dependencies on every write.
Rejected — a sheet with many aggregates would make every keystroke O(aggregates).

The containment index starts as a per-sheet interval structure over rows with a column filter.
That choice is revisitable behind the `mark_dirty(cell)` interface; it is not in the spec.

### Dirty marking is a breadth-first sweep; evaluation is an explicit-stack topological walk

Marking propagates transitively through dependents, deduplicating with a visited set. Evaluation
then walks the dirty set in dependency order using an iterative depth-first post-order with an
on-stack marker set — which is also how cycles are detected: encountering an on-stack node *is*
the cycle, and the stack contents *are* its members, which the spec requires to be reported.

### Iterative calculation is a bounded fixed-point loop over the cycle's members

When the setting is on, the detected cycle's member set is evaluated repeatedly until the maximum
absolute change falls below the threshold or the iteration count is reached. The outcome reports
*which* limit stopped it, because "stopped at the iteration cap" and "converged" are different
answers and presenting them identically would be the kind of false success the project forbids.

### Interruptibility is a cooperative check, not a thread

Recalculation checks an interruption flag between cells. On interruption, computed values stay and
the remaining dirty cells stay dirty — a consistent state the spec names. No threads, no
cancellation tokens across a panic boundary, and it works in the WebAssembly build where threads
may not.

### Arrays are a shape plus a flat vector; spills are a model-level overlay

An array operand is `{ rows, cols, values: Vec<Value> }`. Lifting is a shape-broadcast over two
operands with per-element error preservation. A *spill* is different from an array: it is the
anchor's array result projected onto cells, recorded in the model as a spill range owned by the
anchor. Non-anchor cells are not storage — they are a view, which is why typing into one is
refused rather than merging.

The anchor-reference notation resolves through the spill record, so it tracks resizing with no
formula rewrite.

### Implicit intersection is a property of the call site, not a global mode

The parser marks the small set of documented contexts; the evaluator consults that mark. Outside
them, a multi-cell reference in a scalar position lifts. Making this a node property rather than a
mode is what keeps the two behaviours from leaking into each other.

### Volatility is declared in the function spec and checked

A function declares volatility; a test asserts no function reads the clock or the random source
without declaring it. Inferring volatility is impossible; the check turns the declaration into
something enforced rather than remembered.

## Risks / Trade-offs

- **The range-containment index is the one genuinely novel data structure here.** → Keep it behind
  `mark_dirty(cell)`, benchmark the aggregate-heavy case, and start with the simplest structure
  that meets the one-edge requirement; replace it with evidence, not taste.
- **A tree interpreter may be too slow for large models.** → Establish the recalculation benchmark
  in this change so a future compiler has a baseline. Do not pre-emptively compile.
- **Explicit-stack code is harder to read than recursion.** → Confine it to the four walkers
  (parse, print, adjust, evaluate), each with a comment explaining why it is not recursive, and
  test each at the depth limit.
- **Bounded limits will reject a formula some real file contains.** → Set limits from the
  published format limits where they exist, record each limit's source, and make every limit
  error name the limit so a report is actionable.
- **Implicit intersection is a compatibility wart with a long tail.** → Enumerate the contexts
  from the published documentation, list them in `docs/formulas.md`, and treat an unlisted context
  as a bug report to resolve against the documentation rather than by guessing.
- **Spills interact with every structural edit.** → The spill record is a range in the model, so it
  is visited by the structural rewrite pass's coverage test; a new structural operation that
  forgets spills fails that test.

## Migration Plan

No migration. Order: `crates/formula` with its fuzz corpus lands before `crates/calc`; the
dependency graph lands before dynamic arrays, because a spill's extent is itself a dependency.

## Open Questions

- Whether to adopt a bytecode compiler for hot formulas. Deferrable: it changes no requirement and
  needs the benchmark this change creates.
- The exact depth, array-size and edge limits. Deferrable: the spec requires documented, enforced,
  named limits, not particular numbers; they come from the published format limits plus
  measurement.
