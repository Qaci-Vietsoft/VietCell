# Proposal

## Why

Four things a user reaches for on the first day are missing from the specification, and one of them
is load-bearing. **Merged cells** appear in almost every real Vietnamese form, report header and
class roster, and the cell-format record specified so far has no merge field — so the model cannot
represent a file most users will open. Merging is also not a formatting flag: it changes what a
reference means, what sorting does, what a selection covers and how a sheet paginates, which is why
it needs specifying rather than adding.

The other three are smaller but visible: a **hyperlink** is how a workbook points at a document or a
sheet; an **equation** is how a teacher writes a formula into a lesson sheet; a **checkbox** is how a
checklist works, and it is the one Google feature Vietnamese users ask for by name.

## What Changes

- Introduce **merged cells**: merging and unmerging ranges, which cell holds the value, what a
  reference into a merged area resolves to, and the declared behaviour of selection, navigation,
  sorting, filtering, structural edits, pagination and file round-trip over a merged area.
- Introduce **rich cell content**: a hyperlink on a cell or an object with an explicit
  open-confirmation rule, inserting a character the keyboard cannot reach, and a decorative text
  object.
- Introduce **cell controls**: a declared set of in-cell controls, starting with a checkbox bound to
  the cell's logical value, keyboard operable and readable by assistive technology.
- Introduce **equation layout**: mathematical notation laid out from a source language into the
  drawing primitives, so an equation prints and exports like everything else.

## Capabilities

### New Capabilities
- `model/merged-cells`: the merge model and the declared behaviour of every operation that meets a
  merged area.
- `model/rich-cell-content`: hyperlinks with their open-confirmation rule, character insertion, and
  decorative text objects.
- `model/cell-controls`: in-cell controls bound to cell values, their declared set, and their
  keyboard and accessibility obligations.
- `render/equation-layout`: laying out mathematical notation into drawing primitives, bounded and
  deterministic.

### Modified Capabilities
<!-- None. Merge is new state on a sheet rather than a change to `model/styles-and-formatting`'s
     format record, and every operation's behaviour over a merged area is stated here rather than
     by amending that operation's requirement. -->

## Impact

- Merged cells touch more existing capabilities than any other addition in the project: references,
  sorting, filtering, structural edits, selection, pagination and the package writer all need a
  declared behaviour over a merged area. This change states those behaviours; it does not change the
  requirements those capabilities already have.
- A hyperlink is the second place a workbook can point outward, after the assistant. It therefore
  inherits the same posture: nothing is opened without the user, and the target is shown first.
- Equation layout is the second consumer of `render/drawing-primitives` after charts, which tests
  whether that vocabulary is really general.
- Depends on `workbook-model-and-editing`, `formula-engine`, `charts-and-visual-objects` and
  `file-formats-print-and-export`.

## Out of scope

- An equation *editor* interface — the palette, the live preview, the error marking. The layout and
  the model are here; the editing surface is an interface change built on them.
- Form controls beyond the declared set: option buttons, spinners, list boxes, scroll bars. The
  capability declares a set and refuses what is outside it, so adding one later is additive.
- Centre-across-selection as a separate feature. It is a formatting alternative to merging and is
  named here as deliberately absent so the two are not confused.
- Rich text *within* a cell — different fonts or colours on different runs of one cell's text. That
  is a cell-storage and rendering change of its own size, and the interchange formats express it in
  a way that needs its own specification.
- Converting an equation to or from any particular external notation beyond the one source language
  this change names.
