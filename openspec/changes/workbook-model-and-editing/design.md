# Design

## Context

See `proposal.md` — Why. `foundation-core-and-command-model` supplies `Value`, addresses, the
command registry and the history model; `locale-and-number-formats` supplies display and
collation. This change supplies the thing they operate on.

One constraint dominates: `engine/session-and-history` already promises that a snapshot is taken
per command and that history is bounded by *retained content*. That promise is only keepable if
snapshots share storage. So the cell store's copy-on-write granularity is not an optimization
here — it is the mechanism that makes an already-specified requirement true.

## Goals / Non-Goals

**Goals:**

- A cell store where a snapshot is a pointer bump, an edit copies a bounded region, and an empty
  million-row sheet costs nothing.
- Style storage where a million identically-formatted cells cost one record.
- Editing operations specified as commands with a single implementation, so the interface cannot
  drift from the headless path.

**Non-Goals:**

- Interpreting formulas. A cell stores a formula's text and its cached result; parsing and
  evaluating belong to `formula-engine`.
- Deciding the on-disk layout. The file formats read this model; they do not dictate it.
- Multi-user editing or operational transforms. Out of scope for the product's first stage.

## Decisions

### Cell storage: row bands behind reference-counted pointers

A sheet is a sparse sorted directory of band-index to `Arc<Band>` behind a shared root. A band
holds 64 consecutive rows as a sorted sparse map from `(row_in_band, col)` to `Cell`. Sorted
vectors implement both maps so data/directory growth can use fallible reservations. A snapshot
clones one root handle and copies no directory entries or cells. Editing a shared root copies
only directory handles and the touched band, using fallible text/data copies; a subsequent edit
to that exclusive band copies nothing. Used bounds are cached lazily and invalidated by clears,
avoiding a full-sheet scan for every cell in a cleared region. Cache state is not document data.

Band size 64 is a trade: smaller bands copy less per edit but cost more map entries and more
pointer chasing when scanning; larger bands make a one-cell edit after a snapshot copy more. 64
rows is the documented granularity the spec requires us to state, and it is a number to re-measure
once there are benchmarks, not a load-bearing invariant.

*Alternative considered:* a flat `BTreeMap<(row, col), Cell>` per sheet with a persistent
(structurally-shared) map for snapshots. Clean, and snapshots are genuinely O(1). Rejected for
now because every scan of a visible window pays log-factor lookups per cell, and the grid scans
thousands of cells per frame; bands give a contiguous inner structure.

*Alternative considered:* column-oriented storage. Better for whole-column operations and for
compression, worse for the row-oriented operations that dominate (insert row, sort rows, read a
visible rectangle). Rejected.

### Row and column attributes are run-length, not per-index

Heights, widths, hidden flags and outline levels are stored as sorted runs over index ranges with
a default outside them. Applying a format or a width to a whole column is then one run, which is
what makes the spec's "whole-column format costs one record" and "default size costs no storage"
requirements true rather than aspirational.

### Styles: intern a complete format record, never a diff

`StyleId` indexes a workbook-level table of complete `CellFormat` records, deduplicated by hash.
A cell holds a `StyleId`. Applying bold to a cell computes the new complete format, interns it,
and stores the id — so the table grows with the number of *distinct* appearances, not with edits.

*Alternative considered:* store a chain of attribute overrides per cell. Rejected — resolution
then costs a walk per cell per frame, and equality (needed for "the same format constructed two
ways is one record") becomes order-dependent.

*Consequence:* the style table can accumulate records no cell references any more. A compaction
pass runs on save and on explicit request, not on every edit, so an edit never pays for it.

### Format resolution is a pure function over five levels

`resolve(cell, table_style, col_default, row_default, workbook_default) -> CellFormat`, with
conditional formatting applied *after* as a separate overlay that never writes back. This is what
makes the spec's "conditional formatting does not alter the stored format" requirement structural
rather than a discipline.

The resolution function also returns provenance per attribute, which is how the "precedence is
reported" scenario is satisfied — the interface's format inspector and the automation answer read
the same provenance.

### Tables and names are workbook-level records that ranges point at, not cell flags

A table is a record with a range; a cell does not know it is in a table. Membership is a range
query. This keeps a one-cell edit from touching table state, and it makes auto-expansion a
decision made by the *edit command* (which can offer and undo it together) rather than a side
effect buried in the store.

Auto-expansion being one undo step with the typed value — a spec requirement — is implemented by
the entry command opening an undo group around both. That is exactly what
`engine/session-and-history`'s group mechanism exists for.

### Structural edits adjust references through one rewrite pass

Insert and delete compute a *reference transform* (an offset map over ranges) and hand it to one
workbook-wide rewrite that walks every formula, conditional range, validation range, table range,
name definition and annotation anchor. One pass, one undo step, one place where "what must be
adjusted" is enumerated.

*Alternative considered:* each subsystem watches for structural events and adjusts itself.
Rejected — it guarantees that the next subsystem added forgets to subscribe, and the bug surfaces
as silently wrong formulas.

The transform's *semantics* for formulas (relative versus absolute, off-grid becomes an error)
live in `formula-engine`; this change owns the enumeration of what gets visited.

### Clipboard is session state with a complete payload

The clipboard holds a structured payload — values, formulas, formats, validation, conditional
rules, annotations, sizes — plus a cut marker and the source range. It lives in the session, so
the spec's "clipboard persists between automation calls" scenario works, and so a cut that is
never pasted leaves the source alone.

Interoperating with the operating-system clipboard (receiving HTML or delimited text from another
application) is a boundary concern owned by `ui-shell-and-accessibility` and
`file-formats-print-and-export`; the payload shape here is what they convert to and from.

### Validation is enforced in one choke point

Every write path — typed entry, paste, fill, automation — goes through `write_cells`, which
consults validation before storing. The explicit bypass is a parameter on that function, and the
command outcome records that it was used. There is no second write path to forget.

### Protection is honoured in the same choke point, and named honestly

`write_cells` also checks sheet protection and the cell's locked flag. The spec requires VietCell
to tell the user protection is not security; that wording lives in the translation catalogue next
to the protection commands, so it cannot be dropped by a later interface change without the
string check noticing.

## Risks / Trade-offs

- **Band size is a guess until measured.** → Document 64 rows as the stated granularity, add
  benchmarks for one-cell-edit-after-snapshot and visible-window scan, and treat a change to it as
  its own change with before-and-after numbers.
- **The style table grows with distinct formats and never shrinks during a session.** → Compact on
  save and on request; add a test that a workbook saved after heavy formatting churn has a style
  table proportional to its distinct appearances.
- **The workbook-wide rewrite pass on every structural edit is O(formulas).** → Acceptable: a row
  insert is a user-scale action, not a loop. If a script inserts rows in a loop it should use a
  range operation; measure it and say so rather than caching a half-correct incremental index.
- **A complete clipboard payload can be large.** → Bound it by the copied range's stored cells,
  and drop the payload when a document closes; never serialize it into history.
- **Auto-expanding tables surprise people.** → The spec requires an offered control to decline,
  and the decline must be as easy as the undo; verify it is reachable by keyboard.
- **Protection may still be read as security by users.** → The interface states what it does in
  plain words; the save path must not imply the file is protected. Encryption, where it exists, is
  `file-formats-print-and-export`'s and is described separately.

## Migration Plan

No migration. Order within the change: the cell store and its snapshot benchmark land before the
editing commands, so no command is written against a store whose cost model is still open.

## Open Questions

- Whether comment threads need author identity beyond a name for a later collaboration feature.
  Deferrable: the spec requires no personal data, and adding identity later is additive.
- Whether the style table should compact in the background during idle time. Deferrable: it
  changes no requirement; save-time compaction satisfies the spec.
