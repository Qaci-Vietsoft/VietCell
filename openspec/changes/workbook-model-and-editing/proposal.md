# Proposal

## Why

`foundation-core-and-command-model` gave VietCell a vocabulary for one cell and a way to run a
command, but there is nowhere to put cells. A workbook of sheets, a cell store that stays small
when a sheet is mostly empty, styles that do not cost a copy per cell, and the editing operations
every user expects — copy, paste, fill, sort, filter, find — are the substrate every remaining
change builds on. The storage shape is also the single biggest determinant of whether VietCell
can open a real file: a naive per-cell allocation makes a million-row sheet impossible, and
retrofitting that is a rewrite.

## What Changes

- Introduce the **workbook structure**: sheets with names, order, visibility and tab colour;
  adding, renaming, moving, copying and deleting sheets; sheet and workbook protection; and the
  grid-level attributes of rows and columns (height, width, hidden, grouped, frozen panes).
- Introduce the **cell store**: sparse, copy-on-write storage that keeps memory proportional to
  used cells, supports the full grid, and makes a snapshot for undo cheap.
- Introduce **styles and formatting**: interned cell formats (font, fill, borders, alignment,
  number format, protection), named cell styles, and the precedence between a cell's own format,
  its row and column defaults, and a table style.
- Introduce **defined names and structured tables**: workbook- and sheet-scoped names, name
  validity rules, tables with a header row and a totals row, auto-expansion when data is typed
  adjacent, and table styles with banding.
- Introduce **conditional formatting and data validation**: rule kinds, rule priority and
  stop-if-true, the visual rule kinds (data bars, colour scales, icon sets), validation rule
  kinds, and translated input and error messages.
- Introduce **annotations**: notes attached to a cell and threaded comments with authors and
  replies.
- Introduce **editing operations**: clipboard with paste special, fill and series, insert and
  delete of cells, rows and columns with reference adjustment, sort, autofilter, and find and
  replace — each as a registered command, each available headless.

## Capabilities

### New Capabilities
- `model/workbook-structure`: sheets, their order and visibility, sheet operations, protection,
  and row and column attributes including frozen panes and outline grouping.
- `model/cell-storage`: how cells are stored and snapshotted — sparseness, memory behaviour at
  scale, and the cost guarantees undo depends on.
- `model/styles-and-formatting`: the cell format model, style interning, named styles, and
  format precedence.
- `model/defined-names-and-tables`: defined names with scope and validity, and structured tables
  with headers, totals, auto-expansion and styles.
- `model/conditional-formatting-and-validation`: conditional formatting rules and their
  evaluation order, the visual rule kinds, and data validation rules with their messages.
- `model/annotations`: notes and threaded comments on cells.
- `engine/editing-operations`: clipboard and paste special, fill and series, structural insert
  and delete, sort, filter, and find and replace.

### Modified Capabilities
<!-- None. This change adds capabilities beneath and beside the foundation ones without
     changing their requirements. -->

## Impact

- Creates `crates/model` (layer 2) and adds the editing command modules to `crates/engine`.
- The cell store's snapshot cost is what makes `engine/session-and-history`'s undo budget
  achievable; a change to the store's copy-on-write granularity after this lands is **BREAKING**
  for history's memory behaviour.
- Structural insert and delete require reference adjustment, which `formula-engine` provides;
  this change specifies what must be adjusted and `formula-engine` specifies how.

## Out of scope

- Formula storage and evaluation in a cell — `formula-engine`. This change stores a formula as
  the cell's content and does not interpret it.
- Structured reference syntax in formulas (`Table[Column]`) — `formula-engine` parses it; this
  change owns the table it refers to.
- Charts, images, shapes and sparklines — `charts-and-visual-objects`.
- PivotTables, subtotal and outline-by-formula — `pivot-tables-and-analysis`.
- Reading and writing any file — `file-formats-print-and-export`.
- The grid, the ribbon and the dialogs through which a user reaches these commands —
  `ui-shell-and-accessibility`.
