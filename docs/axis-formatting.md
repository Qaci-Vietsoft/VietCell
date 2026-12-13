# Row and column formatting

Home > Format rows / Format columns collects ranges, size, reset and visibility before running
`row.format` or `column.format`. Both commands are also available through the generic CLI.
Blank ranges use every current selection area; explicit comma-separated cell, row (`2:5`) or
column (`B:D`) ranges can target disjoint areas. Overlap is merged, and the whole edit is one
undo step. Cell contents and selected addresses remain unchanged.

Sizes are pixels at 96 dpi and follow the spreadsheet's numeric locale: `31,5` under vi-VN,
`31.5` under en-US. Empty retains current sizes. Zero records a manual hide while preserving
the previous positive size. A positive size with Keep current visibility retains the hidden
state; use Visible to show it. Explicit show clears a legacy stored zero size so the line can
draw at its default. Reset removes custom sizes; rows resume automatic content sizing and
columns use the sheet default. Reset alone preserves visibility. Size plus reset, zero plus
Visible, and a request with no changes are refused before mutation.

Column widths normalize to whole pixels, matching the [OOXML runtime pixel conversion](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.spreadsheet.column?view=openxml-3.0.1).
Fractional column input rounds before applying and returns a translated warning with the requested
and applied size; `120,5` becomes 121 pixels. The dialog states this before confirmation. Native
layout and a subsequent XLSX reopen therefore agree. Row heights retain their fractional pixels.

Limits: `MAX_FORMATTED_LINES = 100000`, `MIN_LINE_SIZE = 1`, `MAX_ROW_HEIGHT = 546`,
`MAX_COLUMN_SIZE = 1785`. A positive size must meet the minimum and its axis maximum; NaN,
infinity, negative sizes and invalid numeric grouping are refused. There are at most 1,024
range areas and 32,767 range-text characters. Whole-axis requests exceeding the line limit
fail before constructing per-line metadata. A documentation agreement test checks these limits.

This milestone supplies exact size, reset and manual visibility controls. Pointer resizing,
column content fitting and row/column insertion/deletion remain separate outstanding work.

The actual CLI integration test writes XLSX and reopens it through the engine; it verifies
fractional row heights, hidden rows, rounded columns and both minimum/maximum column widths.

The column formatting maximum also keeps the encoded width within the [255-character XLSX field limit](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/727f4736-6cba-40e3-b4d3-ce319885780e) under the codec's digit-width conversion. CLI save/reopen coverage includes 1-pixel and 1,785-pixel columns and a 546-pixel row.
