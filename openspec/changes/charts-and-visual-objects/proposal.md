# Proposal

## Why

A report is numbers plus a picture of the numbers. Charts are how a spreadsheet's output gets
read by people who will never look at the cells, and they are also the part of a file most likely
to be lost in translation between applications — a workbook that opens with its charts missing
reads as broken even when every value is right. Drawing them ourselves, without a plotting
toolkit, is what lets the same chart appear in the window, in a print job, in a PDF and in a
headless render.

## What Changes

- Introduce the **visual object model**: charts, images, shapes, text boxes and sparklines as
  objects anchored to a sheet, with position, size, rotation, z-order, grouping and anchoring
  behaviour when rows and columns change.
- Introduce the **chart definition**: chart types and their variants, series bound to ranges,
  categories, axes with scale and tick behaviour, legends, titles, data labels, gridlines, error
  bars, trendlines, secondary axes, and the handling of blanks, errors and hidden data.
- Introduce **toolkit-free chart layout**: turning a chart definition and its data into drawing
  primitives — lines, filled paths, text runs, clips — laid out into a given rectangle, with a
  rasterizer for surfaces that need pixels.
- Introduce **sparklines**: miniature charts drawn inside a cell, grouped so a column of them
  shares a scale.
- Define **accessibility and theming obligations** for visual output: a chart's information must
  not depend on colour alone, its text must meet contrast, and its colours must come from theme
  tokens so every theme applies.

## Capabilities

### New Capabilities
- `model/visual-objects`: objects on a sheet — anchoring, geometry, z-order, grouping, and
  behaviour under structural edits — plus images, shapes and text boxes.
- `model/chart-definition`: what a chart *is* — types, series, categories, axes, legends, labels
  and the data-handling rules — independent of how it is drawn.
- `render/chart-layout`: laying out a chart definition into drawing primitives within a
  rectangle, deterministically and without a toolkit.
- `render/drawing-primitives`: the primitive vocabulary every renderer consumes, its text
  measurement contract, and the rasterizer.
- `render/sparklines`: in-cell miniature charts and shared scaling across a group.

### Modified Capabilities
<!-- None. Visual objects are new model content; no existing requirement changes. -->

## Impact

- Creates `crates/chart` (layer 3) and extends `crates/model` with the visual object model.
- The drawing-primitive vocabulary becomes the contract between chart layout and every consumer —
  the window, the PDF writer, the rasterizer — so changing it after those exist is **BREAKING**.
- Chart serialization is written into the package by `file-formats-print-and-export`, which
  depends on this model being settled.
- Depends on `workbook-model-and-editing` for the ranges series read and for structural-edit
  anchoring, and on `locale-and-number-formats` for axis and label formatting.

## Out of scope

- The chart editing interface — selecting a chart, dragging a handle, the chart task pane, the
  recommended-chart gallery. `ui-shell-and-accessibility` builds those on this change's commands.
- Serializing charts into and out of files — `file-formats-print-and-export`, which reads this
  model.
- PivotCharts — `pivot-tables-and-analysis` supplies the data source; the chart itself is this
  change's.
- Three-dimensional chart types, map charts and any chart requiring an external data or geography
  service. Named as deliberately absent and reported as unsupported rather than drawn
  approximately.
- Photo editing of images. Images are placed, scaled, cropped and preserved, not retouched.
