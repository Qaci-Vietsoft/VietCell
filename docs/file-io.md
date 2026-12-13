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

Damaged-file recovery, periodic recovery records and case-collision confirmation remain under
implementation. This page does not claim those mechanisms exist.
