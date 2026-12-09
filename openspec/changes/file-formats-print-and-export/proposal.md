# Proposal

## Why

A spreadsheet that cannot open the file a colleague sent is not a spreadsheet. File exchange is
the single gate on whether anyone can use VietCell at work: the files already exist, they were
written by other applications, and they must come back out intact enough that the colleague can
open the reply. For Vietnamese users there is a second gate — a decade of CSV exports written in
legacy Vietnamese encodings that render as mojibake in tools that assume UTF-8, and A4 paper
rather than Letter.

## What Changes

- Introduce **spreadsheet package read and write**: the open packaged XML format, read in both its
  transitional and strict forms, written in one of them, with every part VietCell models
  preserved and a warning for anything it cannot.
- Introduce **delimited text import and export**: comma- and tab-separated files with encoding
  detection covering UTF-8 with and without a byte-order mark and the legacy Vietnamese encodings,
  a column-typing step, and export that round-trips through other tools.
- Introduce **import of other spreadsheet formats**: the binary package format, the open document
  format, and the older binary format, as data imports that report what they could not carry.
- Introduce **file detection and recovery**: identifying a file by content rather than extension,
  surviving a corrupt or truncated file with a clear report, and recovering unsaved work after a
  crash.
- Introduce **print layout**: page setup with A4 as the Vietnamese default, margins, orientation,
  scaling, print areas, repeated title rows, page order, headers and footers with fields, and
  page breaks.
- Introduce **PDF export**: a PDF writer that embeds the fonts needed to render Vietnamese text
  correctly, with the same pagination the print path produces.

## Capabilities

### New Capabilities
- `io/spreadsheet-package`: reading and writing the open packaged XML spreadsheet format,
  including fidelity obligations, unknown-part preservation and warning reporting.
- `io/delimited-text`: delimited text import and export, encoding detection including legacy
  Vietnamese encodings, and column typing.
- `io/foreign-format-import`: importing the binary package format, the open document format and
  the older binary format as data, with honest reporting of what was not carried.
- `io/file-detection-and-recovery`: content-based format detection, corrupt-file handling, and
  recovery of unsaved work.
- `io/print-layout`: page setup, scaling, print areas, titles, page order, headers and footers,
  and page breaks — including the Vietnamese paper and date defaults.
- `io/pdf-export`: PDF output with embedded fonts and pagination matching the print path.

### Modified Capabilities
<!-- None. This change serializes the model and the print settings as they are already specified. -->

## Impact

- Creates `crates/io` (layer 2) and `crates/pdf` (layer 0), and adds the file commands to
  `crates/engine`.
- File fidelity is the product's most externally visible property; the round-trip corpus this
  change establishes becomes a gate every later change must keep passing.
- Reading untrusted files is the product's largest attack surface: every parser here is hostile-
  input territory and the no-panic rule is load-bearing.
- Depends on `workbook-model-and-editing` for everything being serialized, on `formula-engine`
  for formula text in both directions, and on `locale-and-number-formats` for format codes and
  encodings.

## Out of scope

- Reading a password-protected or encrypted file. Named here as deliberately unsupported at first,
  reported honestly on open, and owned by a later change.
- External data connections, query folding and refreshable web or database sources — a later
  change. This change reads files that are handed to it.
- Macro code inside a file. VietCell reads and preserves it as opaque content without executing
  it; a macro language is `automation-cli-mcp-and-sandbox`'s.
- PivotTable caches beyond preserving them on round trip — `pivot-tables-and-analysis`.
- Chart and drawing serialization detail — `charts-and-visual-objects` owns the chart model; this
  change owns writing it into the package.
- The print preview and page-layout interface — `ui-shell-and-accessibility`.
