# Design

## Context

See `proposal.md` — Why. The registry contract, argument handling and coverage reporting come from
`function-library`; text services and locale data from `locale-and-number-formats`; date serials
from `foundation-core-and-command-model`.

This is the first change whose behaviour is not derived from a published specification or another
product. There is no ECMA document for how Vietnamese reads 105 out loud, and no file-format
requirement that pins it. That changes the correctness problem: for every other capability, "right"
means "matches the documented interchange behaviour"; here "right" means "matches what a Vietnamese
reader would write", which has to be pinned to cited sources or it drifts into our own opinion.

## Goals / Non-Goals

**Goals:**

- Three functions that are exactly right for the cases they claim, and that refuse clearly outside
  them.
- Reference data cited from Vietnamese sources, never from our own output.
- A spell check that is genuinely useful on Vietnamese and never rewrites a user's text uninvited.
- No new concepts in the function layer: these are ordinary registered functions.

**Non-Goals:**

- Generating or rewriting Vietnamese prose. Anything probabilistic belongs in `ai-assistant`, where
  it can be presented as a suggestion; a worksheet function that is sometimes wrong is worse than
  no function.
- Diacritic restoration (turning `nguyen` into `Nguyễn`). It is a guess, and a guess in a name is
  an error with someone's identity.
- Administrative data that changes by decree.

## Decisions

### A declared prefix rather than Vietnamese-looking function names

Extension functions take a documented prefix (`VN.` style, settled in implementation) rather than
plain names like `DOCSO`. Two reasons. A plain name could collide with a future published function
name, which would silently change what an existing workbook computes. And the prefix makes it
visible in the formula bar that this formula will not recalculate in Excel — which the save warning
also states, but the name says it at the moment of writing.

*Alternative considered:* localized function names in Vietnamese. Rejected on the same grounds the
project rejects translating function names at all: the name is part of the file, and a file whose
formulas are in Vietnamese cannot be read by a colleague's Excel.

### Portability is handled by the cached value, not by emulation

A saved formula keeps its last computed value in the file, which is what the package format already
does for every formula. In another application the cell shows that number; it just does not
recalculate. The save result says so per cell. This is the honest behaviour and it needs no new
mechanism — but it must be *stated*, because a user who does not know will send an invoice whose
total silently stops updating.

### Number to words is a rule table, not a lookup

Vietnamese number reading is regular enough to compute and irregular enough to get wrong: `mươi`
contracts, `một` becomes `mốt` in the units place after a ten, `năm` becomes `lăm` after a ten, and
a zero in the tens place needs `linh`/`lẻ`. The implementation is a digit-group walker with an
explicit irregular-form table, each entry carrying a comment naming the rule it encodes.

The decimal case is a real decision, not an oversight: an invoice amount in đồng has no fractional
part, so the documented default rounds to the whole unit and says so, with an option to read the
fraction. Silently dropping it would be the worst of the three.

*Sourcing:* expected readings come from a cited Vietnamese reference (a standard reference on
reading numbers, recorded in the test file), not from what our code produces. This is the pattern
`calc/function-coverage` already requires for numeric functions, applied to a linguistic function.

### Name parsing reports confidence instead of pretending

The first-token-is-family, last-token-is-given convention covers the large majority of Vietnamese
names and fails on compound family names (`Nguyễn Phúc`), on names written given-name-first by
someone used to Western forms, and on single-token names. The function therefore returns the split
*plus* a confidence signal, and the documentation states the convention.

This is deliberately weaker than it could be. A heuristic that consults a family-name list would be
more accurate and would also be wrong in a new way — it would mis-split an unusual but real family
name with confidence. For data about people's identities, a reported uncertainty the user can
correct is better than a confident error.

Round-trip exactness (split then recompose equals the input) is asserted because the function will
be used to rebuild rosters, and a lost diacritic or changed case is a corrupted name.

### Lunar conversion computes, with a fixed reckoning timezone

The Vietnamese lunar calendar is determined by new moons and solar terms, reckoned at Vietnam's
offset. A lookup table would be smaller and would stop working past its last year. So: compute new
moon and solar longitude, then derive the month numbering and leap month — the standard approach —
with the offset as a constant, not read from the machine.

The timezone constant is the subtle part. Vietnam's historical offset has not always been what it
is now, and a lunar date near midnight can land on a different day under a different offset. The
documented valid range is therefore bounded to the period the implementation is sourced and tested
for, and a date outside it is refused rather than extrapolated.

*Sourcing:* a cited published table covering several decades including leap-month years, as the
test expectation. Without that, the algorithm checks only against itself.

### Spell check is a separate layer-1 crate with an explicit dictionary

`crates/spell` holds the matcher and loads a word list asset. It is layer 1 — no model, no
interface, no filesystem — so it is testable from a word list and a string, and the engine owns
loading the asset.

Marks are *not* model state. They live in session state, computed on demand for a scope, which is
why checking adds no undo step and a saved workbook carries none. Storing them would make a
spell-check run dirty the document, which users correctly find offensive.

### Suggestion ranking puts diacritic distance first

For Vietnamese, the overwhelmingly common typo is a wrong or missing tone mark, not a wrong letter.
So ranking compares the diacritic-stripped forms first and ranks a candidate that differs only in
diacritics above one that differs by a letter edit. This reuses the diacritic-folding already
specified in `localization/text-services` rather than adding a second notion of "similar".

### Honest coverage, stated twice

The dictionary will not contain every proper noun, place name, loanword or technical term. So the
documentation states what it covers, and the interface presents a flag as "not in the dictionary",
not as "misspelled". Over-claiming here trains users to ignore the marks, which destroys the
feature.

### Nothing here is probabilistic

Every function in this change is deterministic and pure, enforced by the existing purity harness.
The lunar function takes its date from an argument, not from the clock, so it is not volatile. That
keeps all four features inside the correctness regime the rest of the project already has, and
leaves the probabilistic work to a change that is designed to be hedged.

## Risks / Trade-offs

- **The number-to-words irregular table is our own linguistic judgement.** → Cite a Vietnamese
  reference for the expectations, keep each irregular rule commented with what it encodes, and
  treat a disagreement as a failing test with a source rather than an argument.
- **Name parsing will mis-split real names.** → Report confidence, document the convention, make the
  parts individually editable, and never let the function rewrite the original cell.
- **The lunar algorithm is the most error-prone code in the change.** → Bound the valid range to
  what is sourced and tested, fix the reckoning offset as a documented constant, and test against a
  published multi-decade table including leap months.
- **A dictionary asset has a licence and a size.** → Record provenance in the same change, state
  coverage, and fail the provenance check without it.
- **Extension functions break portability in a way users will not expect.** → The prefix makes it
  visible while writing, and the save result names the affected cells.
- **Spell check could become a nag.** → Off by default, scoped, interruptible, and presented as
  "not in dictionary" rather than "wrong".

## Migration Plan

No migration. Order: the function registry contract must exist first (`function-library`), then the
three functions land independently of one another — number to words first, as it is the most
asked-for and the least algorithmically risky; the lunar conversion last, with its reference table.
`crates/spell` and the dictionary land independently of all three.

## Open Questions

- The exact prefix string for extension functions. Deferrable: the spec requires a documented
  prefix that cannot collide, not a particular spelling.
- Whether the number-to-words default rounds or reads the fraction. Deferrable in form but not in
  substance: the spec requires the behaviour to be documented and not silent, so either default
  satisfies it once written down.
