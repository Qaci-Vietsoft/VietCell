# Session history

Each document owns independent content, selection, saved state and history. Selection is session
state: changing it neither dirties the document nor creates history. An undoable content change
stores its before/after content and selection as one step. Undo restores the before state; redo
restores the after state. A new edit clears redo. Disabled empty undo/redo do not change content.

Model documents implement `Content` via `Clone + PartialEq + RetainedSize + Debug + Send + Sync`.
Snapshots share strong `Arc` handles; mutation forks a shared handle before exposing mutable
content to a registered command. A model's clone must be an independent snapshot: shared mutable
interior state that bypasses this contract is forbidden. Equality decides modified state against
the saved snapshot, so undoing back to saved content clears the modified indication.

## Retention

| Constant | Value |
|---|---|
| `DEFAULT_HISTORY_STEPS` | 1000 |
| `DEFAULT_HISTORY_BYTES` | 268435456 |

The defaults are 1,000 steps and 256 MiB of estimated retained content per document. Callers can
choose other budgets when constructing a session. Oldest undo entries are trimmed first; the
newest step always remains undoable, even when that step alone exceeds either budget or a limit
is zero. Redo moves the same retained entries rather than allocating a second history.

The estimate includes each step's before/after content estimates and selection data. Shared
content may be counted more than once: this is a conservative **retention policy**, not measured
process memory, a hard cap on allocations or an estimate of GPU/OS memory. A model supplies its
estimate without acquiring a UI dependency. Temporary open-group snapshots are not charged as
completed history steps; long-running actions need their own operation limits.

## Groups

Groups can span explicit begin/end calls or use `Session::grouped`. Nested groups combine into
one outer step. While a group is open on a document, undo and redo are disabled there. Committing
the outer group creates one step; rollback restores its content/selection without creating a
step. A failed grouped action restores its checkpoint, including pre-existing redo. Stopping an
abandoned action rolls back open groups and makes prior history usable again.

Groups, saved snapshots and document lifetimes are independent across documents. Closing an
unmodified document or explicitly discarding a modified one releases its history; cancellation
keeps it. Saving/closing while a group is open is refused until the group is finished or rolled
back. UI preferences such as theme and language do not belong to workbook content or history.

An escaped command or enablement panic is caught at the dispatch boundary. Outside a group,
content, selection, history and recording are restored to the pre-command checkpoint. Inside
nested groups, the outermost group on the target document is rolled back and closed, with no
new undo step and with pre-group history retained. Other documents retain their pre-command
state. A panic in the `grouped` caller closure restores its transaction checkpoint too. The
failure explanation is translated and identifies the canonical command; the session remains
usable. This guard supplements the denied panic lints and is not permission to panic in code.
