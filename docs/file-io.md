# File operations

File reads use bounded byte codecs. Command results distinguish corrupt input, unsupported
formats and unsupported encryption; the CLI uses separate exit statuses for those failures.
An unsuccessful open leaves the current document, selection and undo history available.
Damaged ZIP parsing includes the observed archive byte position; truncated XML includes the
package part and its UTF-8 byte position. The position is diagnostic context, not a recovery offer.

Saving XLSX checks the destination before serialization, validates the resulting package through
the reader, and writes a sibling temporary file opened exclusively. It syncs and rereads that
file before replacing the destination with a same-directory rename. PDF export uses the same
byte transaction after checking its destination before pagination. Temporary names include the
process and a counter; an existing temporary path is never truncated. On Unix, directory sync
after the rename is best effort. Filesystem/hardware guarantees still govern power-loss durability.

A failure before commit keeps the old destination and removes the temporary file. The document
is marked saved and its path changes only after the replacement succeeds. The test suite injects
an interruption between staged-file verification and commit, then checks the old bytes, cleanup
and a subsequent successful replacement. Read-only and missing-directory command tests also
check unchanged document values, selection, history and saved state.

Opening an already-open canonical path activates its existing document without reading or
replacing its contents. This preserves unsaved edits, selection, history and document count,
including CSV and other imports with no XLSX save path. Relative aliases and symbolic links
resolve through the filesystem. A successful Save As updates the document's source identity.

Before a new open, the engine checks write permissions and probes an exclusive OS lock without
waiting or changing bytes, using [`File::try_lock`](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock).
An inaccessible write handle or busy lock produces a failure without a document; the interface
offers a read-only copy or cancellation. Automation must supply `readOnly=true` explicitly.
The probe is released immediately; advisory locks depend on other applications participating,
and a lock that also denies reading can prevent even a read-only import.

A read-only copy retains its canonical source separately from its unset save path. It can be
edited in memory, but Save and data exports refuse that source even after the OS lock is released
or the original file is removed. Save As to another path creates a normal editable document.
Read-only CSV keeps the usual encoding and column-type preview before opening. Tests exercise
actual native locking/sharing, source aliases, explicit opt-in, UI cancellation and Save As.

Paths retain Vietnamese characters and spaces and use native filesystem APIs; no 260-character
application limit is imposed. Invalid names, missing parents, access denial and filesystem name
limits receive localized reasons with the path. NUL is rejected before filesystem access, and
control characters in diagnostics are escaped while ordinary Windows separators stay readable.
Error paths show at most 1,024 source characters; this display bound does not restrict usable paths.

Save checks a resolved existing target against the actual parent-directory spelling. A name
differing only in letter case requires `allowCaseOverwrite=true` before serialization or file
replacement. The UI shows the existing path with Cancel and an explicit replacement action,
combined with conversion confirmation when both apply. The successful outcome reports the
replacement. Case-sensitive filesystems can create a separate name without this confirmation.
Tests use the actual filesystem behavior and preserve previous bytes, content and history on
refusal or cancellation. A nested Vietnamese directory with spaces saves and reopens unchanged.

The desktop records committed changes to a separate recovery copy every 60 seconds
(`INTERVAL_SECONDS = 60`). Losing window focus or exiting also records pending changes.
The timer runs in the application logic callback, including when painting is suspended.
An unfinished cell-editor draft is not committed by recovery. Unchanged documents are not
serialized again unless retention needs refreshing before expiry in a long-running session.
File > Record recovery copy forces a checkpoint before the interval is due.
Capturing does not recalculate, change the save path, clear the modified flag or add undo history.
An open undo group must be finished or rolled back before capture or restore.

Recovery data lives in the current user's application-data directory:

- Windows: `%LOCALAPPDATA%/VietCell/recovery`.
- macOS: `$HOME/Library/Application Support/VietCell/recovery`.
- Linux: `$XDG_DATA_HOME/VietCell/recovery`, falling back to `$HOME/.local/share/VietCell/recovery`.

`VIETCELL_RECOVERY_DIR` can select an absolute directory for a portable installation or an isolated
CLI session. Missing/unusable application data and relative overrides produce a translated error;
the application never falls back to writing beside the source workbook. New recovery directories
and snapshot files use private Unix modes (0700 and 0600); Windows uses inherited user-directory ACLs.

At startup, or through File > Recover unsaved work, the desktop lists inactive copies with their
last-record times (explicitly UTC). Other running instances hold an OS lease and their copies are
excluded. Restore opens a new modified workbook with no save path; the original path is only
informational and is never opened, replaced or deleted by recovery. After validation, a same-directory
rename transfers the checkpoint to the restoring instance without copying its bytes or needing
a spare storage slot. Restoring an invalid copy
or failing to claim it leaves already-open workbooks, selections and undo history unchanged.

Copies expire seven days after recording (`RETENTION_SECONDS = 604800`). Keep all for later or
Escape extends retention by seven days from that choice; the offer remains available on the next
startup. Expired inactive copies are pruned when listing or recording. Unreadable records are
retained with a warning, and cannot hide other readable offers. Saving a document successfully
clears its associated recovery copy. A cleanup failure is reported after the successful save.

Each versioned internal `.vcr` snapshot retains supported current model content, formulas and cached
values without XLSX conversion: sheets, styles/theme, names, notes, links, print settings, cell
attributes, row/column settings, date system, manual-calculation state and selection. It does not
restore undo history or transient editor state. Bounds are 64 MiB of estimated model content,
128 MiB of serialized workbook data, 2,000,000 cells, 256 sheets, 65,536 styles, 1,024 selection
areas, 128 records and 512 MiB of record storage per directory. Metadata scanning is bounded at
4,096 directory entries. Bounds and malformed records report errors instead of replacing a good
copy. Records use the same verified atomic replacement as normal saves.

The generic CLI exposes `file.recoveryRecord [force=true]`, `file.recoveryList`,
`file.recoveryRestore id=<id>` and `file.recoveryDefer id=<id>`. List returns JSON data in the normal
command outcome's `text` field, including IDs and epoch-second recording/expiry timestamps. A CLI
script must explicitly record its changes; the desktop timer does not run in a headless process.
Tests cover an actual process exiting without destructors, startup/keyboard restoration, retention,
active-instance exclusion, failed-restore rollback, normal-save cleanup and actual CLI invocations.
An agreement test keeps the documented interval and retention constants synchronized.

Partial salvage of damaged external files remains under implementation; a recovery snapshot is
not a damaged-file salvage mechanism.
