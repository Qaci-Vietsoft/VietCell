# Design

## Context

See `proposal.md` — Why. The dependency graph and the parse tree come from `formula-engine`; the
page settings the page views draw come from `file-formats-print-and-export`; the shell, grid and
accessibility obligations from `ui-shell-and-accessibility`.

The interesting constraint is that all three capabilities are **read-only observers of state that
already exists**. Nothing here computes a new answer; everything surfaces an answer the engine
already has. That makes the design question "what query does the engine need to expose?" rather
than "what should this feature compute?" — and it is why every requirement here asserts that the
feature changes nothing.

## Goals / Non-Goals

**Goals:**

- Auditing that reads the real dependency graph and the real parse tree, so it cannot disagree with
  what the engine actually does.
- Observers that are provably side-effect free: no cell, no setting, no undo step, nothing saved.
- Page views that draw from the same pagination the printer uses.
- An inspection report that is honest about the limit of its own guarantee.

**Non-Goals:**

- A drawn dependency graph of boxes and arrows. The queries here would support one; the drawing is a
  later addition.
- Any change to recalculation.
- Shared views. The personal filter view is local; anything other people see needs identity.
- Automatic removal of personal data. Reporting and explicit removal only.

## Decisions

### Auditing queries the graph; it does not re-derive anything

`crates/calc`'s dependency graph gains read queries: `precedents(cell)`, `dependents(cell)`,
bounded. Tracing calls them. The alternative — re-parsing formulas to work out what they read —
would produce a second implementation that can disagree with the engine, and the disagreement would
appear exactly when the user is debugging, which is the worst possible moment.

A test asserts the trace equals the graph's own edges. That is the whole correctness argument.

*Consequence:* the graph must be queryable in the dependents direction as well as the precedents
direction. `formula-engine` already maintains dependents for dirty propagation, so this is exposure,
not new structure — but the range-node indirection means a dependent through a range node must be
reported as the formula, not as the node, which is the one piece of translation this layer does.

### Step evaluation reuses the evaluator on a copy, with no commit

Stepping walks the parse tree, evaluating sub-expressions through the ordinary evaluator against the
current document, and discards everything. It never writes, and it never triggers a recalculation —
so a volatile function stepped during a walk may produce a value that differs from what the cell
will show next recalculation. The spec requires saying so, because silently showing a different
number than the cell holds is exactly the confusion the feature is meant to remove.

### The formula check is a set of named heuristics, each with its own reason

Inconsistent-with-neighbours, range-omits-adjacent-numbers, reference-to-empty, number-stored-as-
text, result-is-error. Each is a separate rule producing a finding with a kind and a translated
reason, rather than one scorer producing "suspicious".

Heuristics produce false positives, so a per-cell dismissal is stored in the workbook. Without it
the check becomes noise and users stop running it — the same failure mode the spell check's "not in
dictionary" wording guards against.

The check never edits. Several products offer to fix findings; offering that here would need a
preview-and-apply flow, and the honest version of it is the assistant's cleanup suggestions, which
already has one.

### Marks are overlays in session state, never document state

Trace arrows, check findings and the watch list live in per-window session state and are drawn as
grid overlays in the documented order. None is saved. A trace that dirtied the document, or survived
into the file, would make an investigation a modification — which users correctly refuse to do on a
colleague's workbook.

The watch list is session state for the same reason, and because one person's watch list is not a
property of the file.

### Accessibility is designed in, because arrows are the hard case

A dependency trace drawn as arrows is invisible to a screen reader. So the trace result is a *list*
first and a drawing second: the list is what automation receives and what assistive technology
reports, and the arrows are a rendering of it. That ordering is why the spec requires the list form
rather than treating it as an export.

### View modes draw from `paginate`, not from their own geometry

The page and break modes call the same `paginate` the printer and the PDF writer call, and draw its
reported page rectangles. A mode that computed its own page boundaries would drift from the print
output, which is the defect this feature exists to prevent.

Dragging a break runs the registered page-break command — so it is undoable and scriptable like any
other change, and the mode adds no second path to the model. A drag that needs a scale change asks,
with the resulting scale stated, because silently rescaling a report to honour a drag is a surprise
a user discovers at the printer.

### Named views store a chosen subset, and say which

A view captures display state the user selects, not everything. Capturing everything would make
restoring a view a blunt instrument that resets print settings someone else tuned. The view records
which categories it holds, so restoring is predictable.

### The personal filter view is local state over a shared sheet

Criteria live in user preferences keyed by workbook and sheet; the sheet's own filter state is
untouched and is what gets saved. Sorting in a personal view reorders the *display*, not the stored
rows — which is the only way a personal sort can exist without rewriting a file other people share.

This is deliberately the thin version of the feature: it needs no identity service, no
synchronization and no server, and it delivers the thing users actually want, which is to filter a
shared sheet without disturbing a colleague.

### Inspection reports what we model, and says so

The report counts by traversing the model, lists hidden and easily-missed content, and names
identifying detail and retained unmodelled parts. The last point is the honest one: VietCell
preserves package parts it does not model, so it cannot certify that a file carries nothing else.
The report states that limit rather than implying a clean bill of health — the same posture the
protection feature takes about not being security.

Removal is explicit, selective, undoable and reported, and never happens on save or export. A tool
that strips authorship automatically destroys attribution someone may need.

## Risks / Trade-offs

- **The formula check will produce false positives.** → Per-rule reasons, per-cell dismissal stored
  in the workbook, and no offer to auto-fix.
- **Exposing dependents queries could invite expensive scans.** → Bounded results with the limit
  reported, and the range-node translation done once in the query layer rather than per caller.
- **Step evaluation can show a value the cell will not hold.** → Only for volatile functions, and
  the step says so.
- **Trace arrows are inaccessible by nature.** → The list is the primary artefact; the drawing
  renders it.
- **Page modes could drift from print output.** → They consume `paginate`; a test compares the mode's
  drawn page rectangles against the pagination report.
- **Named views can reset settings a colleague tuned.** → A view captures only the categories chosen
  and records which.
- **Inspection could be mistaken for a privacy guarantee.** → The report states what it covers and
  that it is not a certification.

## Migration Plan

No migration. Order: the graph queries and the trace list land first, since they are the highest
value and the other auditing surfaces reuse the same read-only posture; then show-formulas and the
watch list; then the formula check with its rules and dismissal; then view modes, which depend only
on `paginate`; inspection last, as it depends on the broadest set of model traversals.

## Open Questions

- Whether the formula check should run continuously in the background or only on request.
  Deferrable: the spec requires it to be scoped, interruptible and non-editing, which holds either
  way.
- Which display categories a named view captures by default. Deferrable: the spec requires the
  captured set to be chosen and recorded.
