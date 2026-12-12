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

Damaged-file recovery, periodic recovery records, locked-file read-only mode and case-collision
confirmation remain under implementation. This page does not claim those mechanisms exist.
