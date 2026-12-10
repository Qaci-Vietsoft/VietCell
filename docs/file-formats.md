# File exchange milestone

File access lives in engine commands; `vietcell-io` accepts and returns byte buffers only.
`file.open` detects ZIP packages and delimited text by content. A differing extension is a
translated warning. OLE encryption is distinguished from unsupported legacy XLS; corrupt
packages fail without opening a document. XLS and XLSB codecs remain pending.

File opens OpenDocument spreadsheets by checking the ZIP mimetype. Each table becomes a
sheet. Text, numbers, dates, durations, percentages, booleans and cached formula values
are imported. The importer reports conversion loss, including sheet visibility, formatting
and embedded objects. It renames incompatible tab names with a warning. Save opens an XLSX
destination picker. Export active sheet as ODS writes text, numbers and booleans in ODF 1.3.
Dates export as serial numbers, formula cells export their saved results and errors export as
text. Other sheets, links and styles are omitted. Export leaves the workbook's save state intact.

XLSX exchanges cell values, cached formulas, web/email hyperlinks, basic font/fill/alignment/borders and number-format
codes, sheet names and visibility, and 1900/1904 date systems. This is a partial importer:
dimensions, panes, theme identity, tables, charts and other workbook objects are not
modelled yet. Imported formula results initially display their saved caches. F9 refreshes
them; edits refresh them in automatic mode. Manual mode retains caches until F9 and is
preserved in XLSX. Defined names retain formula text, workbook/local scope, comments and
hidden flags. Dynamic-array anchors and extents are exchanged with their cached
children. See [formula support](formulas.md) for calculation limits and unsupported metadata.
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

CSV/TSV import supports UTF-8, UTF-16LE/BE and Windows-1258, separator detection and CLI
overrides. Comma decimals and day-first dates use Vietnamese entry conventions. An `allText`
override preserves identifiers as text. Fields beginning with `=` or `@` remain inert text.
The GUI previews ten rows and sixteen columns, re-decodes after encoding/separator changes, and allows individual columns to be preserved as text. Leading-zero integers and digit sequences longer than fifteen digits are preserved as text automatically. TCVN3/VNI decoding, confidence scores and additional per-column date-order choices remain pending.
Export writes the active sheet's raw values as UTF-8 with BOM and CRLF: semicolon for CSV,
tab for TSV. Quotes, separators and line breaks are escaped by the CSV codec. Formatting,
formulas and other sheets are omitted and reported; formatted date/currency strings and
alternate export encodings are not offered yet. Export does not mark the workbook saved.

Current enforced bounds:

| Bound | Value |
|---|---|
| Input file | 128 MiB |
| ZIP entries | 10,000 |
| ZIP uncompressed bytes | 512 MiB |
| One ZIP part | 64 MiB |
| ZIP compression ratio | 500 |
| XML nesting | 128 |
| XLSX dense import rectangle | 2,000,000 cells per sheet |
| Imported stored cells | 2,000,000 per workbook |
| CSV field length | 32,767 characters |
| CSV physical line | 4 MiB |
| Delimited export rectangle | 2,000,000 fields |
| One Home range operation | 100,000 cells |

XML document types are refused and no external entity resolver is installed. Package contents
are inspected in memory and never extracted to filesystem paths. Hostile-input tests exercise
entities, deep nesting, corrupt ZIP content and enormous sparse rectangles. A broader fuzz
corpus and a browser-target build remain outstanding acceptance work.

The File template gallery creates original Vietnamese gradebook and class-list workbooks, with styled headers and identifier/phone/date column formats.

Insert supports http/https/mailto cell links and removal, preserving Vietnamese display text and links through undo, sheet copy and XLSX exchange. Attaching a link without display-text replacement preserves numeric, boolean, error and formula cell types. Replacing a formula with a new display caption is explicitly refused.
