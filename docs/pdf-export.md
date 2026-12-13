# PDF output

`file.exportPdf path=...pdf` uses the shared print pagination and reports page count, ranges,
effective scale and byte size. The destination is checked before layout, bytes are rendered
in memory, and an atomic sibling-file write replaces the target only after verification. A failed
render leaves an existing destination intact and removes temporary files. Export keeps the
workbook's modified/save state.

`vietcell-pdf` is layer 0 and accepts page primitives, not paths or toolkit objects. It uses the
same pinned craft-pdf classic object writer as GridCraft. Glyph shaping, the vector outline pen
and Type3 subset serialization adapt GridCraft's MIT implementation to VietCell's bundled
Be Vietnam Pro regular and semibold faces, with synthetic italic shear. The font licences and
upstream source hashes are retained in `ATTRIBUTION.md` and `third_party/`.

Only used glyph outlines are embedded; no installed fonts or host font directories are read.
ToUnicode maps and ActualText retain Vietnamese text and combining sequences for copying and
search. Missing glyphs fail with the character and, for cell text, its address. No fallback silently
replaces a missing character. Hayro renders a Vietnamese subset in an unconditional Rust test;
independent local pypdf extraction has also matched the source tone marks. Repeated exports
of unchanged inputs have identical bytes. Creation timestamps are omitted.

Borders and solid fills are vector operations. Font sizes after print scaling range from 0.1 to
1,636 points. Limits are 1,000 pages, 100,000 operations and 16 MiB input per page, 50 MiB total
document input, 50 MiB page streams, 16,384 subset glyphs, 32 MiB outline data, 256 KiB per glyph
outline, 128 KiB per text run and 100 MiB final output. Oversized or non-finite geometry is refused.

The named budgets below are checked against the exporter constants in the test suite.

| Budget | Value |
| --- | ---: |
| MAX_PAGES | 1000 |
| MAX_OUTPUT_BYTES | 104857600 |
| MAX_TEXT_BYTES | 131072 |
| MAX_OUTLINE_BYTES | 262144 |
| MAX_SUBSET_BYTES | 33554432 |
| MAX_SUBSET_GLYPHS | 16384 |
| MAX_PAGE_OPERATIONS | 100000 |

This writer is still being integrated. Charts, images, conditional visuals, rotated text, patterned
fills are not yet covered. Printed notes share the engine's page geometry, including end pages
and visible boxes. The engine refuses currently unsupported cell visuals.
Native submission uses the adapter described in [printing](printing.md).
Browser download UI remains outstanding;
the byte writer has no platform dependencies. Check `file-formats-print-and-export/tasks.md`
for the acceptance state rather than inferring full fidelity from PDF source presence.
