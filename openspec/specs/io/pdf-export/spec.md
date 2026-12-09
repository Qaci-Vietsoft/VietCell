# io/pdf-export Specification

## Purpose

Writes the paginated sheet to a PDF that anyone can open and that renders Vietnamese text
correctly on a machine that has never seen the fonts, so a report can be sent rather than
printed.

## Requirements

### Requirement: PDF output uses the same pagination as printing

PDF export SHALL use the print path's pagination, so the page count, page ranges, titles, headers
and footers match what printing produces for the same settings.

#### Scenario: Page ranges match

- **WHEN** a sheet is paginated and then exported to PDF with the same settings
- **THEN** the PDF's page count equals the reported page count and each page covers the reported
  range

#### Scenario: Headers and footers appear as in print

- **WHEN** headers and footers with fields are configured
- **THEN** the PDF shows them with the same field values printing would use

### Requirement: Fonts needed to render the text are embedded

The PDF SHALL embed the glyphs required by the text it contains, so Vietnamese characters with
stacked tone marks render correctly on a viewer with no matching font installed. A character for
which no glyph is available SHALL be reported with its cell rather than silently omitted.

#### Scenario: Vietnamese renders on a bare viewer

- **WHEN** a PDF containing Vietnamese text with tone marks is opened on a system without those
  fonts
- **THEN** the text renders correctly with every mark in place

#### Scenario: Text is extractable and searchable

- **WHEN** text is copied or searched in the exported PDF
- **THEN** the Vietnamese text comes back as the same characters the cells hold

#### Scenario: Missing glyph is reported, not dropped

- **WHEN** a character has no glyph in any available font
- **THEN** the export result names the cell and the character, and the outcome is not a plain
  success

#### Scenario: Only needed glyphs are embedded

- **WHEN** a document uses a small subset of a large font
- **THEN** the embedded font is subset, and the file size reflects the subset

### Requirement: Visual content is drawn as vectors where it is vector

Cell borders, fills, charts, sparklines and shapes SHALL be written as vector drawing operations
rather than rasterized, so the output scales. Images SHALL be embedded in a documented set of
formats without re-encoding when the format is already supported.

#### Scenario: A chart stays sharp when magnified

- **WHEN** a PDF containing a chart is magnified
- **THEN** the chart's lines and text remain sharp

#### Scenario: An embedded image is not re-encoded

- **WHEN** a sheet contains an image in a supported format
- **THEN** the PDF embeds it without re-encoding, which a byte comparison demonstrates

#### Scenario: Conditional formatting visuals are drawn

- **WHEN** a range with data bars and icon sets is exported
- **THEN** the bars and icons appear in the output

### Requirement: Export is deterministic and reproducible

Exporting the same workbook with the same settings SHALL produce byte-identical output. Any
inherently varying content, such as a timestamp, SHALL be either omitted or taken from an explicit
input.

#### Scenario: Two exports are identical

- **WHEN** an unchanged workbook is exported twice with the same settings
- **THEN** the two files are byte-identical

#### Scenario: Timestamps come from an input

- **WHEN** a creation timestamp would be written
- **THEN** it is taken from an explicit parameter or omitted, so determinism holds

### Requirement: Export is available headless and reports its outcome

PDF export SHALL be a registered command available from the command line and the agent interface,
writing to a caller-supplied destination, and SHALL report the page count, the file size and any
warnings.

#### Scenario: Export from the command line

- **WHEN** a user exports a workbook to PDF from the command line
- **THEN** the file is written and the page count and warnings are reported

#### Scenario: Export in the browser build

- **WHEN** the browser build exports to PDF
- **THEN** the bytes are produced the same way and handed to the user, with no filesystem
  dependency in the writer

#### Scenario: Unwritable destination is reported first

- **WHEN** the destination cannot be written
- **THEN** the command fails early saying so, before rendering

### Requirement: The PDF writer is bounded and never panics

The writer SHALL impose documented limits on page count, embedded image size and total output
size, SHALL report an error naming the limit when exceeded, and SHALL never panic on any workbook
it is given, including one with pathological content.

#### Scenario: Oversized export is refused with a named limit

- **WHEN** an export would exceed the documented page count limit
- **THEN** it fails naming the limit rather than producing a partial file

#### Scenario: Pathological content does not panic

- **WHEN** the hostile workbook corpus is exported — enormous row heights, thousands of shapes,
  deeply clipped content, text with dense combining marks
- **THEN** each export succeeds or returns an error, and none panics

#### Scenario: A failed export leaves no partial file

- **WHEN** an export fails partway
- **THEN** no partial file remains at the destination
