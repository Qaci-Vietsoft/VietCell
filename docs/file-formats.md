# File exchange milestone

File access lives in engine commands; `vietcell-io` accepts and returns byte buffers only.
`file.open` detects ZIP packages, binary XLS workbooks and delimited text by content. A differing
extension is a translated warning; extension-free files open without a mismatch warning. Text
classification inspects at most 64 KiB; package and compound-directory inspection has separate
container limits. Both UI preview and headless open use the same detection, including CSV named
`.xlsx` and XLSX named `.csv`. Compound directory names identify encrypted packages; cell text
containing `EncryptedPackage` does not. Corrupt files leave the open session untouched.
`file.formats` lists reads, saves and exports separately in the interface and CLI.

XLS (BIFF8) import uses the same pinned `craft-xls` reader as GridCraft. Values, formulas,
cell formats, defined names, sheet visibility, calculation mode, date epoch and classic notes
are mapped to VietCell data. Layout, merges, rules, drawings and print settings not represented
in the file model are reported as omitted per sheet. XLSB uses the pinned `craft-xlsx` streaming
reader for values, formulas, array ranges, names, visibility and date epoch. XLSB formatting and
objects remain omitted and reported. Neither binary format can be written: save the imported
workbook as XLSX. Password-protected XLS is refused before the reader tries any password; BIFF5
is unsupported. Reader repairs or unsupported records produce an additional warning.

Format warnings expose a stable kind, location and translation key. Rendering translates the
message while retaining cell references and workbook names exactly.

File opens OpenDocument spreadsheets by checking the ZIP mimetype. Each table becomes a
sheet. Text, numbers, dates, durations, percentages, booleans and cached formula values
are imported. The importer reports conversion loss, including sheet visibility, formatting
and embedded objects. It renames incompatible tab names with a warning. Save opens an XLSX
destination picker. Export active sheet as ODS writes text, numbers and booleans in ODF 1.3.
Dates export as serial numbers, formula cells export their saved results and errors export as
text. Other sheets, links and styles are omitted. Export leaves the workbook's save state intact.

XLSX exchanges classic notes (text, author, visibility and relative box geometry), cell values,
cached formulas, web/email hyperlinks, basic font/fill/alignment/borders and number-format
codes, sheet names and visibility, and 1900/1904 date systems. It also retains row/column sizes
and hidden state, default dimensions, page setup, print areas and titles, header/footer sections
and manual breaks, data validation rules, frozen panes, zoom, gridline and heading visibility,
and row/column outlines. This is a partial importer: theme identity, tables, charts and other
workbook objects remain incomplete. Imported formula results initially display their saved caches. F9 refreshes
them; edits refresh them in automatic mode. Manual mode retains caches until F9 and is
preserved in XLSX. Defined names retain formula text, workbook/local scope, comments and
hidden flags. Dynamic-array anchors and extents are exchanged with their cached
children. See [formula support](formulas.md) for calculation limits and unsupported metadata.

Data validation is written as the format's own `<dataValidations>`: list (inline items or a
same-sheet range), whole number, decimal, date and time (bounds as serial numbers), text
length and custom formula rules, with their error style, error title and message, input
message and drop-down setting. A custom formula is typed under the session's entry
conventions (`;` and decimal comma in vi-VN); it is saved in the interchange spelling (`,` and
decimal point) and shown in the session's conventions again on open. Text that parses under
neither convention is saved as typed. A list item containing a comma, or a list longer than 255 characters, cannot be stored
inline: that rule is left out and the save result reports it by sheet and range. Titles longer
than 32 characters and messages longer than 255 are shortened, with a loss warning. On open,
a rule VietCell cannot model (a rule type without a VietCell form, such as `none`, an operator
other than between, equal or the inclusive comparisons, a bound that is not a number, a list
taken from another sheet) is skipped with a warning naming the sheet and range; the rest of
the file loads. A rule with its error alert turned off opens as an information-style rule.

The sheet view keeps frozen rows and columns, zoom (10–400%), gridlines and row/column
headings. A split view is modelled as frozen panes, so a file's split pane opens frozen at its
first scrolled cell. Outlines are stored as the format's per-line levels (at most 7) with the
collapsed marker on the summary line and the summary-below/right setting; opening rebuilds
the groups from the runs of lines at each level. Groups that touch or partly overlap cannot be
told apart in that form and are joined, nested groups that share a summary line keep one
collapsed state, groups deeper than 7 levels are saved at level 7, and
outlines covering more than 100,000 lines are not saved; each is reported on save. An outline
level that cannot be read is ignored with a warning naming the sheet and line.

The XLSX reader accepts Strict and Transitional workbook namespaces, including prefixed XML.
`ReadResult.form` reports the detected form and a translated notice reaches GUI and CLI results.
Detection follows the namespace of the relationship-resolved workbook root; an unused namespace
declaration cannot change the result. This is form detection, not full schema validation.
The writer emits Transitional form. These are the two forms described by
[ECMA-376](https://ecma-international.org/publications-and-standards/standards/ecma-376/) and
[Microsoft's Open XML overview](https://learn.microsoft.com/en-us/office/open-xml/about-the-open-xml-sdk).

The initial original corpus in `crates/io/tests/corpus/` covers both forms, Vietnamese cells and
defined names, cached formulas, styles and the 1904 epoch. Its manifest records provenance,
licensing, SHA-256 and expectations; CI refuses an unlisted file or checksum mismatch. The gate
checks deterministic read/write/read with resolved styles rather than process-local style ids.
This is a starting corpus; broader object and external-writer coverage remain outstanding.
The portable package mutation target and hostile corpus are described in
[`crates/io/fuzz/README.md`](../crates/io/fuzz/README.md). CI runs its bounded default campaign
and verifies each original seed's expected outcome, provenance and checksum. An extended local
10,000-case campaign is also recorded; this is smoke fuzzing rather than a coverage-guided campaign.
Advanced imported number-format codes remain stored for export; only the
supported format sections, separators, dates, times, percentages and literals are interpreted
using the session locale. Home accepts custom codes up to 255 characters. Font names are stored and exported;
the grid currently uses the bundled Be Vietnam Pro faces as its rendering fallback.

An unchanged imported XLSX saves its original bytes, preserving every package part. Saving
edits requires explicit conversion confirmation because unsupported content cannot yet be
written back alongside edits. GUI and CLI use the same rule (`allowConversion=true`), and
the completed conversion returns a loss warning. Keep a copy of an original external workbook.
This is not the per-part opaque retention required for the completed file-format change.

New/converted XLSX output uses fixed document dates and stable package order/settings. Tests
save twice and compare bytes, and use an independent reader to inspect values, errors,
formulas, date systems and styles. Engine save writes a new temporary sibling, syncs it,
re-reads and compares its bytes, then renames it over the destination. A failure before the
rename preserves the previous destination; temporary files are removed on error.

CSV/TSV import supports UTF-8, UTF-16LE/BE, Windows-1258, TCVN3 (ABC) and VNI Windows,
separator detection and CLI overrides. Automatic detection returns an overridable candidate
and estimated confidence from a bounded 64 KiB sample; the percentage is a heuristic, not a
statistical guarantee. BOMs are consumed once. Legacy choices decode their original bytes,
not UTF-8 text which already contains mojibake. Windows-1258 combining tone marks normalize
to NFC. Mapping sources, pinned hashes and licences live in `crates/io/src/text/tables/`.
Comma decimals and day-first dates use Vietnamese entry conventions; other sessions use their
active locale. An `allText` override
preserves identifiers as text. Fields beginning with `=` or `@` remain inert text.
Leading apostrophes are retained as CSV data, including before an equals sign; they are not
stripped as the cell editor's force-text marker, so opt-in parsing cannot promote such text.
`interpretFormulas` is an explicit engine-side opt-in for `=` fields in automatic columns.
The byte reader always decodes inert values; the engine then parses eligible formulas through
the existing bounded parser, without evaluation, address resolution or external actions. Valid
formulas have blank cached values on import; a separate recalculation can fill them. Invalid syntax stays exact
text with a located warning. Text overrides and explicit column types take precedence, the import
result states the opt-in, and more than 10,000 candidates fails without opening a document.
The GUI previews ten rows and a window of sixteen columns, re-decodes after encoding/separator changes,
and offers per-column text, number, ordered-date and skip choices. The first preview column
can be changed to reach any source column. Leading-zero integers and digit
sequences longer than fifteen digits are preserved as text automatically. Malformed sequences
become U+FFFD and warnings name their actual cells, including inside multiline quoted fields.
Literal U+FFFD text is not misreported as a decoding error. A virtualized warning list keeps
the import action reachable. The strict byte decoding API still rejects malformed input;
the import API returns replacements and warnings.
The byte API now accepts per-column text, number, ordered-date and skip choices plus caller-supplied
numeric/date conventions. Skipped columns keep their original positions and are left blank.
Invalid typed values and digit strings too long for exact numeric conversion remain text with
located warnings, capped at 10,000. Source row/column counts survive even if every column is
skipped. `file.open` and its read-only preview share `columnTypes` parsing and caller-supplied
locale conventions. The GUI uses the same choices and displays mismatch warnings before commit.
Type declarations are limited to 512 KiB, enough to name every supported source column.
Delimiter inference uses the pinned craft-csv scan with a local quote-coherence check over at most 65,536 characters
and twenty content records per candidate (comma, semicolon and tab). The user may override it.
Equal candidate scores prefer tab, then semicolon, to retain the Vietnamese decimal-comma default.
Quoted separators, doubled quotes and embedded newlines retain their text. Unterminated quotes,
unexpected text after a closing quote and embedded NUL are refused. Mixed CRLF/LF/CR record
endings are accepted with a warning at the first differing record; newlines inside quoted text
do not count as record endings. The hostile delimited cases run in ordinary IO tests, including
one million fields and malformed UTF-8. A local regression covers the pinned scanner selecting
semicolons inside a comma-delimited quoted field. The preview states the chosen separator and
warnings, rechecks overrides, and disables import when a chosen delimiter makes quoting invalid.
`file.exportCsv` and the export dialog write the active sheet's displayed values with number
formats and CRLF. Defaults are UTF-8 without BOM and the data locale's list separator: semicolon
for vi-VN, comma for en-US. TSV requires tabs. All six import encodings are available for export;
Unicode encodings also allow a BOM. Each result states the sheet, encoding, separator and BOM,
and reports only losses present in the model: formulas, cell formatting, other named sheets,
notes, link targets, annotations, array relationships, names and layout. Formula values use
existing caches without recalculation; hidden cells are included. Export preserves the workbook,
its path, saved state, selection and undo history. GUI and automation receive the same outcome.

The byte-only `text::write_with` and `write_values` APIs share these encoding options. New exports
quote every field to keep delimiter-like text unambiguous. Unrepresentable or NUL-containing
fields refuse the entire export with cell locations and leave existing destination bytes intact.
The dialog retains its options after failure so the user can select UTF-8 and retry. Legacy
output normalizes fields to NFC before quoting and reports changed cells; complete-field
round-trip checks reject ambiguous TCVN3 sequences. Unmarked UTF-16 has bounded heuristic
detection, including mostly CJK quoted output and surrogate pairs crossing the 64 KiB prefix.
Output is bounded to 128 MiB, two million fields, 32,767 characters per field, 4 MiB per physical
decoded line and 10,000 located issues. Fields are formatted lazily after rectangle validation.

Current enforced bounds:

| Bound | Value |
|---|---|
| Input file | 128 MiB |
| ZIP entries | 10,000 |
| ZIP uncompressed bytes | 512 MiB |
| One ZIP part | 64 MiB |
| ZIP compression ratio | 500 |
| XML nesting | 128 |
| XML attributes per element / attribute length | 128 / 32,767 decoded characters |
| XML entity expansion | 0; document types are refused |
| XLSX cell text / formula text | 32,767 / 8,192 characters |
| XLSX expanded imported text estimate | 64 MiB |
| XLSX formula range | 2,000,000 cells |
| Imported XLSX sheet/font names | 255 characters |
| XLS records / stored cells / text | 8,000,000 / 2,000,000 / 64 MiB |
| XLSB records / stored cells / text / formula text | 8,000,000 / 2,000,000 / 64 MiB / 16 MiB |
| XLSX dense import rectangle | 2,000,000 cells per sheet |
| Imported stored cells | 2,000,000 per workbook |
| CSV field length | 32,767 characters |
| CSV column-typing warnings | 10,000 |
| CSV physical line | 4 MiB |
| Undecodable input sequences | 10,000 |
| Delimited export rectangle | 2,000,000 fields |
| One Home range operation | 100,000 cells |

XML document types are refused and no external entity resolver is installed. Package contents
are inspected in memory and never extracted to filesystem paths. Hostile-input tests exercise
entities, deep nesting, corrupt ZIP content, malformed encodings, oversized CSV records and
enormous sparse rectangles. A broader fuzz corpus remains outstanding acceptance work.
Shared strings are budgeted by their reference counts before the dense reader runs. Shared
formula estimates reserve six times the source byte length per destination to cover address growth;
array formulas include their declared extent. Oversized expansion is refused before materializing
it. Declared worksheet dimensions do not cause dense allocation by themselves. The corpus checks
physical ZIP offsets and UTF-8 XML-part offsets for truncation, including Vietnamese text.

The following named budgets are checked against implementation constants in the test suite.

| Constant | Value |
| --- | ---: |
| MAX_FILE_BYTES | 134217728 |
| MAX_CELLS | 2000000 |
| MAX_ENTRIES | 10000 |
| MAX_UNCOMPRESSED | 536870912 |
| MAX_PART_BYTES | 67108864 |
| MAX_COMPRESSION_RATIO | 500 |
| MAX_XML_DEPTH | 128 |
| MAX_XML_ATTRIBUTES | 128 |
| MAX_ATTRIBUTE_CHARACTERS | 32767 |
| MAX_CELL_CHARACTERS | 32767 |
| MAX_FORMULA_CHARACTERS | 8192 |
| MAX_IMPORTED_TEXT_BYTES | 67108864 |

The File template gallery creates original Vietnamese gradebook and class-list workbooks, with styled headers and identifier/phone/date column formats.

Insert supports http/https/mailto cell links and removal, preserving Vietnamese display text and links through undo, sheet copy and XLSX exchange. Attaching a link without display-text replacement preserves numeric, boolean, error and formula cell types. Replacing a formula with a new display caption is explicitly refused.
