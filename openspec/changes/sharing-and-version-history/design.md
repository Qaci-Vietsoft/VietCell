# Design

## Context

See `proposal.md` — Why. Protection and the single write choke point come from
`workbook-model-and-editing`; atomic save, the recovery location and the format writers from
`file-formats-print-and-export`; the sandbox write roots from `automation-cli-mcp-and-sandbox`.

The shaping constraint is what this change deliberately does *not* build. Real-time co-editing needs
identity, a transport, a conflict model and a server; none of those exists and none is proposed.
Everything here therefore has to be useful with only a filesystem and one machine — and has to say
plainly where that stops, because "share" is a word users will read as more than it is.

## Goals / Non-Goals

**Goals:**

- Durable history that survives the file closing, bounded so it cannot eat a disk.
- A shared form that works: protected sheet, named ranges open for editing, every write path
  honouring them.
- Honest framing everywhere: a passphrase that guards accidents is not encryption, a read-only
  recommendation is a request, a mention notifies nobody.

**Non-Goals:**

- Co-editing, presence, cursors, conflict resolution.
- Any server, account or hosted storage.
- Encryption. The package capability already refuses encrypted files; a range passphrase is not a
  step toward supporting them.
- Notifying a mentioned person.

## Decisions

### A version is a whole saved copy, not a diff chain

Each version is the file as saved, stored in a version store. Diffs are computed on demand when the
user compares two versions.

*Alternative considered:* store diffs and reconstruct. Smaller, and wrong for this purpose: a diff
chain means a single corrupt link loses everything after it, and reconstruction is exactly the
operation you need when things have gone wrong. Whole copies are recoverable independently, which is
the property a safety net needs.

The cost is space, which is why the bound is a documented count *and* total size, with the oldest
unnamed version discarded first, and the space occupied shown in the list.

### Recording never endangers the save

The version is written after the atomic save succeeds, and a failed recording reports itself without
failing the save. The save is the user's data; the version is insurance. Inverting that priority
would make a full disk lose the document rather than the backup.

The minimum-interval rule exists because people save compulsively; without it a morning produces
forty versions of the same state.

### The store's location is a stated trade-off, not an accident

Beside the workbook or in the per-user application data area — documented, and for automated
interfaces always inside a configured write root so the sandbox holds.

Either choice has a consequence the spec forces into the open: versions keyed by path lose their
connection when the file moves, and a file received from someone else has no history. Rather than
hide that, the interface states what it found. An empty version list that looks like "this file was
never edited" would be a lie.

### Comparison reports located differences, and detects renames

Cell-level differences with sheet and reference, plus structural differences. Rename detection
matters: without it, renaming a sheet reports every cell on it as changed, which buries the real
edit. The comparison is bounded and says when it truncated, because comparing two large versions is
otherwise a way to hang the application.

### Restore opens a document; it never writes over anything

Restoring produces a new in-memory document labelled with its origin. Saving it over the original is
an ordinary save with the ordinary confirmation — and records a new version, so the restore itself
is recoverable.

An in-place restore would be a destructive operation performed from a list of dates, which is
precisely the mistake the feature exists to protect against.

### Editable ranges are checked at the same choke point as protection

`write_cells` already consults sheet protection and the locked flag. It gains one more check: if the
sheet is protected and the cell is inside an editable range this session has unlocked, allow. One
place, so typed entry, paste, fill, sort, structural edits, scripts and the agent interface all get
it without each remembering.

The boundary test that already forbids writes outside the command layer covers this too — a path
that bypassed the range check would be a path that bypassed `write_cells`.

### A range passphrase gates the session, and is described as what it is

Giving the correct passphrase unlocks that range for the session. The passphrase is *not* presented
as protecting content: the interface says it guards against accidents, at the point where it is set
and at the point where it is requested, matching the wording protection already uses.

VietCell's own commands never return a passphrase, and the documentation states that whatever the
file format's own guarantees are, they are not ours to make. That is the honest position for a
feature whose interchange format stores it weakly.

### Sharing is file production plus honest reporting

"Send a copy" composes the existing format writers and the existing loss reporting, adding the
local-only items — versions, personal views, excluded ranges — to the list of what does not travel.
VietCell writes a file; it does not transmit. Saying so prevents the reasonable assumption that a
share button sends something.

Read-only is a session state that refuses document-changing commands with that reason, indicated
continuously rather than only on refusal. The stored recommendation is offered, not enforced, and
labelled as a request — because the format cannot enforce it and claiming otherwise would mislead.

### Concurrency is detected and reported, never resolved

The existing file-detection capability already reports a locked file and offers read-only. This change
adds reporting a file that changed on disk while open, with reload-or-keep and the consequence of
each stated — and an explicit refusal to merge. Attempting a merge without a conflict model produces
a workbook nobody can trust, and a workbook nobody can trust is worse than two files.

### A mention is text

Stored as text with an optional display name, findable by search, notifying nobody. A directory
lookup or a notification would mean identity and a network, which this change does not have — and
the interface says nobody is notified, at the moment of inserting, so the user does not assume
otherwise.

## Risks / Trade-offs

- **Whole-copy versions consume disk.** → Documented count and size bounds, oldest unnamed discarded
  first, space shown, clearing available and confirmed.
- **Versions keyed by path break when the file moves.** → The interface reports what it found rather
  than showing an empty list, and the behaviour is documented.
- **"Share" will be read as co-editing.** → The documentation and the interface state that
  simultaneous editing is unsupported, and the concurrency path refuses to merge rather than trying.
- **A range passphrase will be read as security.** → Stated as an accident guard where it is set and
  where it is requested, and the documentation disclaims the format's guarantees.
- **One more check in the write path adds a way to get protection wrong.** → It lives in
  `write_cells` with the existing checks and is covered by the same boundary test and the same
  partial-outcome reporting.
- **Version recording could slow saving.** → It happens after the save, inside a documented budget,
  and its failure is reported without failing the save.
- **Comparison on two large versions could hang.** → Bounded with truncation stated.

## Migration Plan

No migration. Order: editable ranges first, since they are a single check at an existing choke point
and unblock the shared-form use; then version recording and the list, then comparison, then restore;
file sharing and read-only last, as they compose existing writers and existing detection.

## Open Questions

- Whether the version store lives beside the workbook or in the application data area by default.
  Deferrable: the spec requires a documented location inside permitted roots and honest reporting
  when the link is lost, which holds either way.
- The retention count and size figures. Deferrable: the spec requires documented bounds and visible
  space, not particular numbers.
