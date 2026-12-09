# Tasks

## 1. Drawing primitives and the rasterizer

- [ ] 1.1 Create `crates/chart` (`vietcell-chart`, layer 3) with the closed `Primitive` enum —
  filled and stroked paths, lines, rectangles, ellipses, text runs, image placements, clips — in
  `src/prim.rs`; verify the layer check reports no toolkit, windowing or graphics-surface
  dependency.
- [ ] 1.2 Add the exhaustive-match test in `crates/chart/tests/exhaustive.rs` asserting no
  consumer uses a wildcard arm over `Primitive`; verify a fixture consumer with a catch-all fails
  the test.
- [ ] 1.3 Implement device-independent units with a documented hairline minimum in
  `crates/chart/src/units.rs`; verify one primitive list drawn at one and two times scale produces
  correct output at both, and that a hairline stroke in a print-scale render is the documented
  physical minimum.
- [ ] 1.4 Implement the `TextRun` primitive carrying string, font request, size, colour,
  alignment, baseline, measured extent and full untruncated text in
  `crates/chart/src/prim/text.rs`; verify an elided run retains its complete string, a Vietnamese
  run with stacked tone marks carries an explicit baseline and extent, and a chart's title, axis
  labels, series names and data labels are all recoverable by traversing its runs.
- [ ] 1.5 Implement resolved-colour styles in `crates/chart/src/prim/style.rs` taking the
  resolved theme as a layout input; verify the PDF writer needs no theme access, and that laying
  out one definition under the light and dark themes yields lists differing only in colour values.
- [ ] 1.6 Implement nestable clipping with a documented depth in
  `crates/chart/src/prim/clip.rs`; verify clipped series content does not escape the plot area in
  any consumer, and that nesting beyond the depth is reported as an error by the producer.
- [ ] 1.7 Implement the deterministic rasterizer with explicit font inputs in
  `crates/chart/src/raster.rs`; verify two rasterizations of one list are byte-identical, output
  does not depend on installed fonts, and Vietnamese tone marks fall fully within the drawn
  bounds.
- [ ] 1.8 Implement the rasterizer limits and degenerate-geometry handling in
  `crates/chart/src/raster/limits.rs`; verify an over-limit image size fails naming the limit with
  no allocation, and that zero-length lines, empty paths, infinities and not-a-number coordinates
  neither panic nor hang.
- [ ] 1.9 Add the consumer-agreement corpus and test in `crates/chart/tests/consumer_agreement.rs`
  comparing rasterizer output against the PDF writer over shared primitive lists; verify the two
  agree within the documented tolerance.
- [ ] 1.10 Document the primitive vocabulary, the units, the text-run contract and the limits in
  `docs/drawing-primitives.md`; verify the documented limits match the constants with a test.

## 2. Visual object model

- [ ] 2.1 Implement the object record with the three anchoring modes in
  `crates/model/src/object.rs`; verify a move-and-size object widens with its column, a move-only
  object shifts without resizing, and a fixed object ignores an insertion above it.
- [ ] 2.2 Add object anchors and ranges to the structural rewrite pass; verify an insertion shifts
  an anchored object by the row height, deleting every spanned row deletes the object with a
  report and a working undo, and the structural coverage test lists object anchors among the
  visited subsystems.
- [ ] 2.3 Implement geometry, rotation and z-order with minimum-size constraints in
  `crates/model/src/object/geom.rs`; verify reordering changes which object draws on top, a
  resize to zero or negative width fails naming the minimum, and rotation leaves the anchor
  unchanged.
- [ ] 2.4 Implement grouping and ungrouping with bounded nesting in
  `crates/model/src/object/group.rs`; verify a group moves as one preserving relative positions,
  ungrouping a moved and resized group restores consistent member geometry, and exceeding the
  nesting depth fails naming the limit.
- [ ] 2.5 Implement image objects storing source bytes unchanged with display size and crop in
  `crates/model/src/object/image.rs`; verify a scaled image's stored bytes are byte-identical to
  the source after a save, a reset crop shows the full image, and an unsupported format is reported
  as unsupported rather than drawn as broken.
- [ ] 2.6 Implement shapes and text boxes with fill, outline and wrapped text in
  `crates/model/src/object/shape.rs`; verify Vietnamese text wraps on word boundaries with tone
  marks intact, overflow is indicated to the user and reported in automation results, and an
  unsupported shape type is named rather than substituted.
- [ ] 2.7 Implement alternative text with the accessibility report in
  `crates/model/src/object/alt.rs` and `crates/engine/src/cmd/accessibility_check.rs`; verify
  focused objects announce their alternative text, objects lacking it are listed with sheet and
  position, and an author's Vietnamese text is announced unchanged under an English interface.
- [ ] 2.8 Implement the object commands with headless listing in
  `crates/engine/src/cmd/object.rs`; verify automation listing reports kind, anchor, geometry,
  z-order and alternative text, and that inserting an image from bytes at a named anchor works with
  no interface.
- [ ] 2.9 Implement object count and image size limits in
  `crates/model/src/object/limits.rs`; verify exceeding the object count fails naming the limit,
  and that an oversized image in a file is reported as a skipped object with the rest of the file
  opening.

## 3. Chart definition

- [ ] 3.1 Implement the chart record with series bound to ranges or literal arrays in
  `crates/model/src/chart.rs`; verify a changed series value is reflected on the next render, a
  cell-bound Vietnamese series name updates the legend, and a deleted series range marks the
  series broken with a report rather than drawing nothing.
- [ ] 3.2 Implement the declared chart type catalogue with translated names in
  `crates/model/src/chart/types.rs`; verify the catalogue enumerates every supported type and
  variant, an unsupported type in a file is reported with its location and not substituted, and a
  combination chart draws each series with its own type.
- [ ] 3.3 Implement axis settings including explicit bounds, logarithmic scale, reversal, crossing
  point, tick and label placement, and number format in `crates/model/src/chart/axis.rs`; verify
  automatic bounds are identical across two layouts, an explicit maximum clips visibly, vi-VN
  currency axis labels use dot grouping and the đồng symbol, and non-positive data on a
  logarithmic axis is reported as unplottable.
- [ ] 3.4 Implement titles, legends, data labels and gridlines with cell binding in
  `crates/model/src/chart/decor.rs`; verify a cell-bound Vietnamese title updates, labels set to
  value and percentage show both formatted, a bottom legend grows the plot area, and long
  Vietnamese category labels never draw overlapping.
- [ ] 3.5 Implement blank, error and hidden-data handling with documented defaults in
  `crates/model/src/chart/data_rules.rs`; verify gaps break a line, zero-treatment drops it to
  zero, an error value is omitted and reported rather than plotted as zero, and hiding rows removes
  those points when the setting says so.
- [ ] 3.6 Implement error bars, trendlines with equation and fit statistic, and secondary axes in
  `crates/model/src/chart/analysis.rs`, documenting each method; verify a linear trendline reports
  its equation and statistic by the documented method, a secondary-axis series scales independently
  with both axes drawn, and an unfittable trendline is reported as not fitted.
- [ ] 3.7 Implement theme-token chart colours with the accessible default sequence in
  `crates/model/src/chart/colors.rs`; verify a theme change restyles default colours, an explicit
  override survives it, and adjacent default colours differ in lightness as well as hue.
- [ ] 3.8 Implement the no-colour-alone defaults and the contrast test in
  `crates/model/src/chart/a11y.rs` and `crates/chart/tests/contrast.rs`; verify a three-series
  line chart varies marker shape or line pattern by default, chart text meets text contrast against
  its background in both themes, and a pie chart with more than two slices is distinguishable
  without colour.
- [ ] 3.9 Implement the chart definition commands with headless listing in
  `crates/engine/src/cmd/chart.rs`; verify an automation client can create a column chart with a
  title and legend position, and that reading a chart reports its type, series with bound ranges,
  axis settings and label configuration.

## 4. Chart layout

- [ ] 4.1 Implement `layout(&ChartDef, &ResolvedData, Rect, &dyn TextMetrics) -> LayoutResult` in
  `crates/chart/src/layout.rs` as a pure function; verify layout succeeds in a command-line
  process with no display, and that identical inputs give identical primitive lists.
- [ ] 4.2 Define the `TextMetrics` trait and a deterministic test implementation in
  `crates/chart/src/metrics.rs`; verify Vietnamese labels with tone marks reserve their measured
  extent, and that two different implementations both yield layouts with no overlapping text
  rectangles.
- [ ] 4.3 Implement space allocation in the documented order with the plot-area rectangle reported
  in `crates/chart/src/layout/space.rs`; verify a right-hand legend narrows the reported plot area
  by its measured width plus the gap, the result carries the plot rectangle and the axis mapping,
  and an undersized rectangle drops elements in the documented order with a report and a respected
  minimum plot area.
- [ ] 4.4 Implement the deterministic nice-number bounds and tick selection, including the
  all-equal-values rule, in `crates/chart/src/layout/scale.rs`; verify repeated tick computation
  chooses the same values, a position computed by layout agrees with the exposed mapping, and a
  single-valued series scales by the documented rule rather than a zero range.
- [ ] 4.5 Implement the label-overlap cascade with the applied strategy reported in
  `crates/chart/src/layout/labels.rs`; verify long Vietnamese categories rotate or stagger with
  the strategy reported, too many categories are labelled at a reported interval, and an elided
  label's primitive carries its full text.
- [ ] 4.6 Implement unplottable-point reporting in `crates/chart/src/layout/unplottable.rs`;
  verify error points are named in the result and absent from the drawing, and that a non-positive
  value on a logarithmic axis is reported with nothing drawn at zero.
- [ ] 4.7 Implement per-type-family layout in `crates/chart/src/layout/types/`, one module per
  family with its own tests; verify each supported type produces primitives passing the shared
  invariant checks (no overlapping text, content within the plot clip, series distinguishable
  without colour).
- [ ] 4.8 Implement the layout limits in `crates/chart/src/layout/limits.rs`; verify a degenerate
  rectangle returns an error rather than panicking or dividing by zero, pathological data produces
  a layout or a named limit without panicking, and the primitive count limit is reported.
- [ ] 4.9 Implement the headless render commands in
  `crates/engine/src/cmd/render.rs` with fonts supplied explicitly; verify an automation client
  receives image bytes and warnings, and that two renders at the same size with the same fonts are
  identical.
- [ ] 4.10 Document chart layout, the space order, the scale algorithm, the label cascade and the
  limits in `docs/chart-layout.md`; verify the documented limits match the constants with a test.

## 5. Sparklines

- [ ] 5.1 Implement the sparkline group record as a cell decoration in
  `crates/model/src/sparkline.rs`; verify a cell keeps its number and remains typeable with a
  sparkline present, and that clearing contents leaves the sparkline requiring its own command to
  remove.
- [ ] 5.2 Implement the line, column and win-loss kinds with togglable markers in
  `crates/chart/src/sparkline/kinds.rs`; verify win-loss draws every positive identically upward
  and every negative identically downward, high and low markers land on the extremes, and marker
  colours follow the theme when not overridden.
- [ ] 5.3 Implement group and individual axis scaling with the mode reported in
  `crates/chart/src/sparkline/scale.rs`; verify group scaling makes a small row visibly flatter
  than a large one, individual scaling fills each cell, and an automation read reports the mode and
  the computed bounds.
- [ ] 5.4 Implement empty and error handling in
  `crates/chart/src/sparkline/data_rules.rs`; verify gaps break the line, errors are omitted and
  reported, and an all-empty range draws nothing and reports the empty range rather than a flat
  line.
- [ ] 5.5 Add sparkline anchors and data ranges to the structural rewrite pass; verify an insertion
  adjusts both, a fully deleted data range leaves a reported broken sparkline still present, and
  the structural coverage test lists sparklines among the visited subsystems.
- [ ] 5.6 Implement the sparkline accessibility obligations in
  `crates/chart/src/sparkline/a11y.rs`; verify high, low and negative markers are distinguishable
  by position and shape, and that drawn elements meet glyph contrast against the cell background in
  both themes.
- [ ] 5.7 Implement the sparkline commands with headless listing in
  `crates/engine/src/cmd/sparkline.rs`; verify creating a group over a column yields group scaling
  and a report, and that listing reports each group's kind, cells, ranges, markers and scaling.
- [ ] 5.8 Implement the sparkline point limit and degenerate-data handling in
  `crates/chart/src/sparkline/limits.rs`; verify an oversized range is subsampled with the
  subsampling reported, a single point draws without dividing by zero, and infinities and
  not-a-number values are reported as unplottable while the rest draws.

## 6. Integration checks

- [ ] 6.1 Add an integration test in `crates/chart/tests/it/main.rs` building a Vietnamese
  dashboard from commands — a table with Vietnamese headers, a column chart, a line chart with
  three series, a pie chart, a sparkline column — then rendering it headlessly and paginating it;
  verify every invariant check passes and the render is reproducible.
- [ ] 6.2 Verify the unsupported path end to end: a file containing an unsupported chart type, an
  unsupported shape type and an oversized image opens with each reported by location and none
  substituted or silently dropped, in the interface, the command line and the agent interface
  alike.
- [ ] 6.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  contrast test, the consumer-agreement corpus and the exhaustive-match test all ran, and that the
  layer check reports `crates/chart` toolkit-free.
