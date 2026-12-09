# Proposal

## Why

Most real spreadsheet work is not entering numbers; it is summarizing them. A sales list becomes a
report by grouping, aggregating and cross-tabulating it, and the tool that does that is the pivot
table. Alongside it sits the smaller family of analysis operations people reach for constantly —
removing duplicates, splitting a column of text, subtotalling an outline, solving for an input
that produces a target. Without these, VietCell can hold a dataset but cannot answer a question
about it, and a user goes back to the tool that can.

## What Changes

- Introduce **pivot tables**: a cached source, fields assigned to rows, columns, values and
  filters, aggregation functions, subtotals and grand totals, sorting and manual ordering, value
  display as a share or a difference, grouping of dates and numbers into bands, calculated fields
  and items, layout forms, refresh behaviour, and drilling to the source rows.
- Introduce **pivot filtering surfaces**: slicers and timelines as objects that filter one or
  several pivot tables, and the report filter area.
- Introduce **what-if analysis**: solving for an input that makes a formula reach a target,
  one- and two-variable data tables, named scenarios with a summary report, and a constrained
  optimizer with its sensitivity report.
- Introduce **data tools**: splitting text into columns, removing duplicates, consolidating
  ranges, outlining with subtotals, flash-style pattern fill, and converting a range to and from a
  table.
- Define, for all of the above, the **honest-reporting obligation**: an optimizer that did not
  converge, a consolidation that dropped a label, a grouping that could not parse a date — each
  reported, never presented as a clean result.

## Capabilities

### New Capabilities
- `analysis/pivot-tables`: the pivot cache, field layout, aggregation, subtotals, grouping,
  calculated fields, layout forms, refresh and drill-through.
- `analysis/pivot-filter-surfaces`: slicers and timelines as shared filtering objects, and the
  report filter area.
- `analysis/what-if`: goal seeking, data tables, scenarios, and the constrained optimizer with its
  reports.
- `analysis/data-tools`: text to columns, duplicate removal, consolidation, outline subtotals,
  pattern fill, and range-to-table conversion.

### Modified Capabilities
<!-- None. These capabilities build on the model, the formula engine and the function library as
     already specified. -->

## Impact

- Adds the pivot and analysis modules to `crates/engine`, and the pivot cache to `crates/model`.
- The pivot cache is serialized by `file-formats-print-and-export`, which must preserve a cache it
  did not build, so the cache's shape is **BREAKING** to change once files exist.
- The optimizer is the first numerical-method code in the product; its convergence reporting sets
  the pattern every later numerical feature follows.
- Depends on `workbook-model-and-editing` for ranges and tables, `formula-engine` for the formulas
  what-if analysis manipulates, `function-library` for the aggregation and statistical functions,
  and `charts-and-visual-objects` for charts built on pivot output.

## Out of scope

- External data sources — database connections, refreshable web queries, and a query-folding
  transformation layer. A pivot table here caches a range or a table inside the workbook. External
  sources are a later change, and VietCell SHALL report them as unsupported rather than opening a
  file's connection silently.
- A multidimensional data model with relationships between tables and its own expression
  language. Named as deliberately absent; a file using it is reported, not partially evaluated.
- The pivot field pane, the slicer styling gallery and the what-if dialogs —
  `ui-shell-and-accessibility` builds those on this change's commands.
- Statistical analysis tools beyond those the function library already provides, and any
  analysis requiring an external service.
