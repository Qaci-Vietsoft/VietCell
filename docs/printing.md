# Print layout

Page setup belongs to each sheet and is changed with `page.setup` or the Page Layout ribbon.
The `default_paper` convention supplies A4 for vi-VN and Letter for en-US when a workbook or
sheet is created. The paper picker shows dimensions from the shared paper table. Orientation,
six margins in inches, percentage scale, fit width/height, first page number, centring, gridlines,
headings and header/footer sections are stored independently per sheet and support undo.
The paper table includes A0–A10 and North American sizes. XLSX uses standard paper identifiers
where available and explicit point dimensions for the other named sizes. Explicit dimensions
take precedence on import, as defined by [SpreadsheetML page setup](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.spreadsheet.pagesetup?view=openxml-3.0.1).
A-series dimensions follow [ISO 216:2007](https://www.iso.org/standard/36631.html).
Custom dimensions outside the named table are currently refused with an unsupported-size reason.

`page.printArea` uses the current selection, with `mode=clear` to remove it. The setup dialog
accepts multiple A1 ranges separated by semicolons; they print in that order as separate groups.
With no explicit area the stored used range applies. Empty areas produce no page. Hidden rows
and columns are excluded. Repeating title rows and columns precede each body band once;
page ranges in the command result describe the body and repeating titles are separate geometry.

`print.preview` returns the page count, body ranges and effective scale without writing a file.
The interface renders page cards from that same layout. Print scaling is 10 to 400 percent.
Fit-to-pages treats a zero dimension as unconstrained, applies a minimum of **10 percent** and
warns when that minimum cannot satisfy the requested count. A row or column is never split.
Manual breaks start at the numbered row or column and are retained when scale changes.
Down-then-over visits vertical bands first; over-then-down visits horizontal bands first.

Vietnamese text uses the same shaped font metrics as PDF and the grid. Unset row heights grow
to fit wrapped lines and tone marks; the grid keeps this as derived geometry and does not write
row metadata. Explicit row heights remain explicit. The grid uses stored dimensions and sparse
prefix sums to skip hidden runs, keeps measured geometry across selection changes, and refreshes
it after content, formatting, locale or history changes. Automatic grid sizing covers up to
100,000 stored cells and reports when it must use stored heights for the remainder.
Current layout limits are 64 areas,
100,000 stored print cells, 2,000,000 axis lines and 1,000 pages. Per-cell text comes from the
locale number formatter; changing printed error presentation leaves stored values unchanged.

Header/footer fields are `&P` page number, `&N` page count, `&D` date, `&T` time, `&F` file name,
`&A` sheet and `&Z` directory; `&&` is a literal ampersand. Each of the three sections receives
one third of the printable width and elides with an ellipsis. Fields are case-insensitive.
Date/time fields require an explicit timestamp to keep output reproducible: export and print
accept ISO `2026-12-31T19:30:00` or the data locale's date order followed by 24-hour time, such as
`31/12/2026 19:30` for vi-VN. Vietnamese output is day-first with 24-hour time; en-US output is
month-first with AM/PM. The interface validates the date before exporting. Preview keeps the
same explicit input on export and draws the shared header/footer sections and axis headings.
Header/footer text is limited to 249 characters across all three sections, before section markers.

The setup dialog offers translated presets for no header/footer, page numbers, sheet and date,
file and sheet, and custom sections. Selecting a preset fills the six editable sections;
individual edits can override them. `page.setup preset=date` applies the same pattern headlessly.

The desktop and CLI applications install the same pinned craft-print backend used by GridCraft.
`print.printers` lists system queues (`*` marks the default); `print.submit` takes a printer name
(blank uses the default), 1–999 copies and driver-default/off/long-edge/short-edge duplex.
It submits the same PDF bytes as export. Receipt means spooler acceptance; physical output is
not confirmed. The engine sees only a plain-data service trait. Native APIs stay in the binaries.
Unconfigured services and spooler failures are non-success outcomes. Test printers validate
parameters and PDF equality without sending a job to a physical printer.

Notes default to not printing. End placement appends pages in cell-address order, includes the
cell reference and author, repeats the reference on continuation pages and wraps Vietnamese
using PDF metrics. End-note text uses 9-point type independently of cell scaling. The page count
and page fields include these pages. Only notes inside the print areas and on visible axes print.
Displayed placement prints visible note boxes at their stored relative positions and reports
clipping; selecting end placement includes the complete text. Preview uses the same note geometry.
Limits are 10,000 printed notes (including repeated boxes), 4 MiB of note text and the shared
1,000-page cap. A note line too tall for a page is refused with an explanation.

Full page-preview rendering parity is still under implementation.
Unsupported printed content is refused rather
than silently omitted. See [PDF output](pdf-export.md) and the acceptance checklist for remaining
work. This milestone does not complete the Print MVP row.
