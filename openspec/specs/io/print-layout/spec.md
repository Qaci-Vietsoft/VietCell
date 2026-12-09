# io/print-layout Specification

## Purpose

Decides how a sheet becomes pages — paper, margins, scaling, what repeats at the top of each page
— so a printed or exported report looks the way a Vietnamese office expects, on A4.

## Requirements

### Requirement: Page setup is stored per sheet with Vietnamese defaults

Each sheet SHALL store its paper size, orientation, margins, centring, scaling, print quality and
first page number. A new workbook SHALL default to A4 paper when the active locale is vi-VN, and
the default SHALL come from the locale rather than being hard-coded.

#### Scenario: A4 is the default under vi-VN

- **WHEN** a new workbook is created with the data locale set to vi-VN
- **THEN** its sheets default to A4 paper

#### Scenario: Paper size list includes the sizes in use

- **WHEN** the paper size list is shown
- **THEN** it includes the ISO A series and the North American sizes, each with its dimensions

#### Scenario: Settings are per sheet

- **WHEN** one sheet is set to landscape and another is left portrait
- **THEN** each prints in its own orientation

### Requirement: Scaling fits content by percentage or by page count

Scaling SHALL support a percentage and a fit-to-pages mode specifying a maximum width and height
in pages, with either dimension left unconstrained. The effective scale SHALL be reported so the
user knows what was applied.

#### Scenario: Fit to one page wide

- **WHEN** fit-to-pages is set to one page wide with height unconstrained
- **THEN** the content is scaled so no page break falls inside a column, and the effective
  percentage is reported

#### Scenario: Scaling below the legible limit is reported

- **WHEN** fitting would require a scale below the documented minimum
- **THEN** the minimum is applied and the result reports that the content will not fit

#### Scenario: Percentage scaling is exact

- **WHEN** a percentage is set
- **THEN** pagination reflects exactly that percentage

### Requirement: The printed area is defined by a print area or the used range

A sheet SHALL support one or more print areas; with none set, the used range SHALL be printed.
Hidden rows and columns SHALL NOT print. An empty print area SHALL produce a clear result rather
than a blank page.

#### Scenario: Print area limits the output

- **WHEN** a print area is set to a subset of the sheet
- **THEN** only that range paginates

#### Scenario: Multiple areas print as separate page groups

- **WHEN** two non-adjacent print areas are set
- **THEN** each paginates separately, in a documented order

#### Scenario: Nothing to print is reported

- **WHEN** the print area is empty
- **THEN** the command reports that there is nothing to print rather than emitting a blank page

### Requirement: Title rows and columns repeat on every page

A sheet SHALL support rows to repeat at the top and columns to repeat at the left of every page.
Repeated titles SHALL NOT be counted twice when they fall inside the printed range.

#### Scenario: Header row repeats

- **WHEN** a header row is set to repeat and the content spans three pages
- **THEN** that row appears at the top of all three

#### Scenario: Title inside the range is not duplicated

- **WHEN** the repeating row is itself inside the print area
- **THEN** it appears once as content on its own page and once as a title on the others

### Requirement: Page order and page breaks are controllable

A sheet SHALL support down-then-over and over-then-down page order, manual page breaks on rows
and columns, and the removal of all manual breaks. Automatic breaks SHALL be recomputed when
scaling, paper or content changes.

#### Scenario: Page order changes the sequence

- **WHEN** a wide and tall sheet is printed in each order
- **THEN** the page sequence differs as documented

#### Scenario: Manual break forces a new page

- **WHEN** a manual row break is inserted
- **THEN** pagination starts a new page at that row

#### Scenario: Breaks are recomputed after a scale change

- **WHEN** scaling changes
- **THEN** automatic breaks are recomputed and manual breaks are preserved

### Requirement: Headers and footers support fields and translated presets

Headers and footers SHALL have left, centre and right sections, support fields for page number,
page count, date, time, file name, sheet name and path, and offer preset combinations. Field
values SHALL format through the active locale; preset names SHALL be translated.

#### Scenario: Date field uses locale format

- **WHEN** a footer contains the date field and the data locale is vi-VN
- **THEN** the printed date is in day-month-year order

#### Scenario: Page numbering respects the first page number

- **WHEN** the first page number is set to 5
- **THEN** the page-number field begins at 5 and the page-count field reflects the total printed
  pages

#### Scenario: Preset names are translated

- **WHEN** the header presets are listed with the interface language set to Vietnamese
- **THEN** their names are Vietnamese

#### Scenario: Long Vietnamese header text does not overlap

- **WHEN** a header's three sections together exceed the page width with Vietnamese text
- **THEN** the sections are elided or wrapped as documented rather than overlapping

### Requirement: Printed extras are optional and explicit

Printing SHALL offer gridlines, row and column headings, black-and-white, draft quality, and the
placement of comments and cell errors — printed as displayed, at the end, or not at all — each
stored per sheet.

#### Scenario: Gridlines are off by default

- **WHEN** a new sheet is printed without changing settings
- **THEN** gridlines do not print

#### Scenario: Errors can print as blank

- **WHEN** cell errors are set to print as blank
- **THEN** erroring cells appear empty in the output and their values are unchanged

#### Scenario: Comments can print at the end

- **WHEN** comments are set to print at the end of the sheet
- **THEN** they appear after the content with their cell references

### Requirement: Pagination is deterministic, headless and reportable

Pagination SHALL be computed by the engine with no interface involvement, SHALL be identical for
the same inputs, and SHALL be reportable: a command SHALL return the page count and each page's
cell range, so a caller can check layout without rendering.

#### Scenario: Page count is available headless

- **WHEN** an automation client asks for a sheet's pagination
- **THEN** it receives the page count and each page's range

#### Scenario: Pagination is reproducible

- **WHEN** the same sheet is paginated twice with identical settings
- **THEN** the results are identical

#### Scenario: Pagination accounts for the rendered text

- **WHEN** a sheet contains Vietnamese text whose tone marks increase line height
- **THEN** row heights used for pagination reflect the rendered height, so no line is clipped
