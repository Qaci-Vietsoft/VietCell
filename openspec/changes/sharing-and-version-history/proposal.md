# Proposal

## Why

Undo dies when the file closes. Every spreadsheet user has lost a morning's work to a change they
cannot name and cannot reverse the next day, and "keep a copy before you edit" is the workaround
people are expected to remember. A workbook that records its own versions removes that whole class
of loss.

The second gap is sharing. A Vietnamese team passes one workbook around — a budget where each
department fills its own block — and the only tools specified so far are whole-sheet protection and
a file copy. Protecting a sheet but opening specific ranges for specific editing is how a shared form
actually works, and sending a workbook with a stated read-only intent is how a report actually
circulates.

This change takes the file-level half of sharing. It deliberately stops short of several people
typing in one workbook at once.

## What Changes

- Introduce **version history**: a workbook keeps dated versions of itself, the user can name one,
  compare what changed between two, restore one as a new document, and the retention is bounded and
  documented.
- Introduce **editable ranges within a protected sheet**: a protected sheet can declare ranges that
  remain editable, optionally gated by a per-range passphrase, with the honest statement that this
  prevents accidents rather than providing security.
- Introduce **file-level sharing**: sending a copy with a stated intent, opening a workbook
  read-only or recommending read-only, and a mention in a comment that names a person as text
  without contacting anyone.

## Capabilities

### New Capabilities
- `io/version-history`: how versions are recorded, named, compared, restored and retained.
- `model/range-permissions`: editable ranges inside a protected sheet, their gating, and their
  honest framing.
- `io/file-sharing`: sending a copy, read-only intent, and mentions as text.

### Modified Capabilities
<!-- None. `model/workbook-structure` already states that protection prevents accidents rather than
     providing security; editable ranges are new state inside that frame, not a change to it. -->

## Impact

- Adds a version store to `crates/engine`'s file layer and a sharing module beside it; adds editable
  ranges to `crates/model`.
- Version history is the first content VietCell keeps **outside** the workbook file, which raises
  where it lives, how large it may grow, and what happens when the user moves the file — all of
  which this change must answer rather than discover.
- Editable ranges are the first per-range permission, so the write choke point gains one more check.
- Depends on `workbook-model-and-editing` for protection and the write path,
  `file-formats-print-and-export` for atomic save and the recovery location, and
  `ui-shell-and-accessibility` for the surfaces.

## Out of scope

- Several people editing one workbook at the same time: presence, live cursors, conflict
  resolution, operational transforms. That is a separate change at least as large as the interface
  change, and nothing here should be read as a step toward it being present.
- A server, an account system, or any hosted storage. Sharing here means handing someone a file.
- Encryption and password-protected files. `io/spreadsheet-package` identifies and refuses those
  today; a per-range passphrase in this change is an accident guard, not encryption, and the spec
  says so.
- Notifying a mentioned person. A mention is text that names someone; VietCell sends nothing.
- Per-user filter views, which `formula-auditing-and-view-modes` covers as local state.
