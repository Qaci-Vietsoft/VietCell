# Cell storage

The grid is sparse. A `SheetCells` holds a shared root containing a sorted directory of
64-row bands; each band holds sorted `(row-offset, column)` cells. The directory and band maps
are vectors with binary search and fallible growth. An untouched million-row sheet stores no
per-row record. One value at `XFD1048576` allocates one band and one cell.

| Constant | Value |
|---|---|
| `BAND_ROWS` | 64 |

Snapshot is an O(1) `Arc` handle clone: no cell text or directory entry is copied. On the first
edit after a snapshot, the band directory's handles are copied and only the touched band's cell
data is forked. Other bands keep the same addresses. A second edit to that exclusive band does
not copy it again. A dense band can contain 64 × 16,384 cells; this is the documented copy
granularity, not a claim that a one-cell edit always copies a small number of bytes.

`WriteStats` reports copied bands/cells, and tests independently check actual shared band/root
identities and old values. Dropping snapshots releases sharing. History integration supplies
an adapter for content and retained-size estimates without making the model depend on engine.

A cell holds a value or formula source/cached result, a style id and optional annotation,
validation, hyperlink, rich-text and checkbox attributes. The store does not parse formulas or
claim to supply their evaluator. A styled empty cell is blank for value purposes but remains
stored. Clear-contents retains style/attributes; clear-all removes the cell and empty bands.

Used bounds include styled/attributed cells and shrink after removal. A clear invalidates a
lazy cache; the next query scans stored cells once and caches the result. Cache population is
excluded from logical equality. Iteration is deterministic row-major; serialization consumers
can therefore produce stable output. The fixture-emission test verifies this ordering, not an
XLSX writer (file formats are a later change).

## Measured baseline

Measured on 10 December 2026 with `cargo bench -p vietcell-model --bench cells`, optimized
Rust 1.100, Windows x64, 22 available logical CPUs. The test workbook is 1,000 × 1,000 numeric
cells. This is the largest size verified by this benchmark, not a promised maximum for files or
the GUI. The local baseline records:

| Operation | Observed baseline |
|---|---|
| Populate 1,000,000 numeric cells | 159 ms |
| Stored bands | 16 |
| Estimated cell-content storage | 136,000,000 bytes |
| Snapshot, mean of 100,000 repetitions | 12 ns; no copied cell bytes |
| One-cell edit after snapshot, mean of 20 | 3,223 ?s; one copied band |
| Bulk write 6,400 cells in one band | 2,739 ?s; one copied band |
| Scan a 41 × 41 visible window, mean of 100 | 544 µs; 1,681 cells |

Timing is machine/run dependent. Run the benchmark again when changing the representation;
the copied-band and shared-data assertions are correctness gates, not timing thresholds.

## Allocation limits and failures

The default content quota is 5,000,000 stored cells and 1 GiB of estimated cell records plus
owned text/formula bytes. It can be reduced for a constrained-memory operation. It is separate
from history retention and is not a process/RSS/GPU-memory cap. Vector capacity, directory and
allocator overhead can make actual process memory larger than this estimate.

Quota overflow, arithmetic-sized reservations and fallible data/text reservation failures
return `StorageError::OutOfMemory` naming the operation. A failed batch restores the original
root, so no partial edit, used-range growth or dirty document survives. An engine test executes
such a constrained write through the real registry, then successfully edits and undoes again.
The default quotas are safety ceilings; they are not measured supported-file-size claims.

Small standard-library metadata allocations and operating-system termination under global
memory exhaustion cannot be recovered by this mechanism. In particular, the quota is not a
promise that the OS will keep an arbitrarily large or overcommitted process alive.
