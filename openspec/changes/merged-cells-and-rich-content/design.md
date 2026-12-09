# Design

## Context

See `proposal.md` — Why. The cell store, styles and editing operations come from
`workbook-model-and-editing`; reference resolution from `formula-engine`; the primitive vocabulary
and the rasterizer from `charts-and-visual-objects`; pagination and the package writer from
`file-formats-print-and-export`.

Three of the four additions are self-contained. The fourth, merged cells, is not: it is the only
addition in the project that changes what an existing, already-specified operation means. A sort
over a merged range, a sum over a merged area, a page break at a merged header — each needs an
answer, and the answer has to be *declared* rather than emergent, because every emergent answer here
is a silently wrong number.

## Goals / Non-Goals

**Goals:**

- A merge model where every operation that meets a merged area has a stated behaviour, including
  "refused with a reason".
- Hyperlinks that cannot open anything the user has not seen.
- A checkbox that is the cell's value, not a second copy of it.
- Equations that are text, laid out into the existing primitives, so they print and export like
  charts.

**Non-Goals:**

- An equation editing interface. Layout and model here; the palette and live preview are an
  interface change.
- Rich text runs inside a cell. Different fonts on different words of one cell is a storage and
  rendering change of its own size.
- Form controls beyond the declared set.
- Centre-across-selection, named as deliberately absent so users are not left guessing.

## Decisions

### Merge is a sheet-level rectangle set, not a per-cell flag

`sheet.merges: Vec<RangeAddr>` with a non-overlap invariant, plus an index for "which merge contains
this cell". A per-cell flag would need four bits of state per cell to encode position within the
area, would duplicate the rectangle, and could drift into an inconsistent half-merge.

The non-overlap invariant is what makes every later rule statable: a cell is in at most one merged
area, so "the value" is unambiguous.

### Top-left holds the value, and losing content is confirmed, never silent

The top-left cell keeps its content; other cells' content is discarded on merge. Because that is
destructive, it warns with the cell list and needs confirmation — and an automation call must say
explicitly that discarding is intended, or it fails. Undo restores everything.

This follows the project's existing posture on destructive operations (the overwrite rules in
text-to-columns and paste), applied to the one operation users perform most casually.

### A reference into a covered cell reads the top-left value

This is the decision with the widest blast radius, and the alternative is worse. If a covered cell
read blank, `=SUM(A1:D1)` over a merged header would silently change meaning depending on where the
merge starts, and a user auditing the formula would see a reference that looks fine and returns
nothing.

Reading the top-left value means a range covering a merged area must count it **once** — so
aggregation consults the merge index and skips covered cells. The blank-count case is a genuine
judgement call, so the spec requires it to be documented rather than left to discovery.

### Sorting a non-uniform merged range is refused, not attempted

If each row's merges have identical shape, a row-wise sort can move them with their rows. If they do
not, there is no correct answer — any reshuffle either breaks merges or moves values between areas.
So: uniform shapes sort; anything else fails with a reason.

Refusing is the right call because the alternative failure is invisible. A scrambled merged table
looks plausible and the user discovers it weeks later.

### Merged areas join the structural coverage test

The structural rewrite pass already has a coverage test asserting every range-holding subsystem is
visited. Merges go in it, so a future structural operation that forgets them fails a build rather
than producing half-merges.

### Pagination treats a merged area as an unbreakable block

The break moves before it. An area larger than a page needs a documented split rule, reported when
it happens — because silently splitting a merged header across pages is the classic printed-report
defect.

### A hyperlink is a side table keyed by cell, with the target never implied by the text

`sheet.hyperlinks: Map<CellAddr, Hyperlink { target, display }>`. Keeping it out of the cell means
editing text does not disturb the link and removing the link does not disturb text — both of which
users expect and most implementations get wrong one way or the other.

**The display text cannot be trusted to describe the target**, which is the whole security story
here: a cell reading "báo cáo nội bộ" can point anywhere. So activation shows the *resolved* target,
and confirmation is required unless the user trusted that host for the session. Nothing is contacted
on open, on recalculation, or by automation — automation receives the target as data only.

The permitted-scheme list is a closed set checked on entry and on read. A file's unsupported target
is marked unsupported rather than stored as openable, so a malicious file cannot smuggle in a scheme
the platform would act on.

### A cell control is a cell property with no state of its own

`Cell.control: Option<ControlKind>`. The cell's value *is* the checkbox state. Toggling calls the
same `write_cells` choke point, so validation, protection and undo apply with no new code — and a
formula reading the cell sees the truth, which is the entire point of putting a control in a
spreadsheet rather than on top of one.

A value that is not logical renders as a value, with the mismatch reported. Rendering a checkbox
over text would be a lie about what the cell contains.

### Equations are source text plus layout, never a picture

Store the notation; derive the drawing. A rasterized equation cannot be edited, searched, scaled or
read aloud, and it bloats the file. The source language is one documented language, so the parser is
one parser.

Layout emits the existing primitives — glyph runs, rules, filled paths — which makes equations the
second consumer of that vocabulary after charts. That is deliberate: if the primitive set cannot
express an equation, it was not general enough, and better to find out here than after three more
consumers.

Text measurement is injected, exactly as chart layout does it, for the same reason: estimating glyph
extents is how mathematical layout ends up with a radical that does not cover its argument.

### Unsupported constructs are marked, not approximated

A construct outside the declared set draws an explicit marker and is reported with its position in
the source. Approximating it with a similar construct would render a *different equation* — which in
a lesson sheet is worse than an obvious gap.

### An equation's accessible reading comes from its structure

Author alternative text wins; otherwise a reading is derived from the parsed constructs. This reuses
the pattern `ui/accessibility` already set for charts, and it is why storing source text rather than
a picture matters for more than file size.

## Risks / Trade-offs

- **Merged cells interact with nearly everything, so a missed interaction is a wrong number.** →
  Declare the behaviour per operation in the spec, put merges in the structural coverage test, and
  make the aggregation path consult the merge index in one place rather than per function.
- **Reading the top-left value from a covered cell will surprise someone.** → It is the lesser
  surprise, and it is documented; the blank-count rule is documented explicitly because it is the
  case where intuitions differ.
- **Refusing to sort a non-uniform merged range will frustrate users with messy sheets.** → The
  message explains why, and uniform merges do sort. A scrambled table is unrecoverable; a refusal is
  a nuisance.
- **Hyperlinks are an outward-pointing surface in a file from an unknown sender.** → Closed scheme
  set, resolved target shown, confirmation required, nothing contacted automatically, automation
  never opens.
- **A checkbox invites the rest of the form-control family.** → The set is declared and anything else
  is reported unsupported rather than substituted, so growth is additive and visible.
- **Equation layout is a deep problem with a long tail of constructs.** → Declare the supported set,
  mark the rest with its position, and keep layout bounded with named limits and a hostile corpus.
- **Equations as the second primitive consumer may reveal gaps in the vocabulary.** → That is a
  reason to do it, not to avoid it; a needed primitive is added through the closed-enum process,
  which breaks every consumer's compile until handled.

## Migration Plan

No migration. Order: merged cells first and alone, with the per-operation behaviours and the
coverage-test entry, because everything else in the project has to be correct over them; then
hyperlinks; then cell controls, which reuse the write choke point; then equation layout, which is
independent of the other three and gated on the primitive vocabulary existing.

## Open Questions

- The blank-count rule over a merged area. Deferrable in form only: the spec requires it documented
  and tested, so either choice is satisfiable once written.
- The documented split rule for a merged area larger than a page. Deferrable: the spec requires a
  rule and a report, not a particular rule.
- Which source language for equations. Deferrable: the spec requires one documented language, and
  the layout interface does not depend on which.
