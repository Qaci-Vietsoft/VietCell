# render/chart-layout Specification

## Purpose

Turns a chart definition and its data into a list of drawing primitives laid out inside a given
rectangle, with no toolkit involved, so the window, the printer, the PDF writer and a headless
render all draw the same chart.

## Requirements

### Requirement: Layout is a pure function from definition, data and rectangle to primitives

Chart layout SHALL take the chart definition, the resolved data, a target rectangle and a text
measurement interface, and SHALL return a list of drawing primitives. It SHALL NOT depend on a
GUI toolkit, a window, a device context, or global state.

#### Scenario: Layout runs headless

- **WHEN** a chart is laid out in a command-line process with no display
- **THEN** it produces its primitives successfully

#### Scenario: The layout crate has no toolkit dependency

- **WHEN** the layer check inspects the chart crate
- **THEN** it reports no GUI, windowing or graphics-surface dependency

#### Scenario: Same inputs give identical output

- **WHEN** the same definition, data and rectangle are laid out twice
- **THEN** the two primitive lists are identical

### Requirement: Layout allocates space in a documented order

Layout SHALL assign space to chart elements in a documented order — title, axis titles, legend,
axis labels, then the plot area taking what remains — and SHALL report the resulting plot-area
rectangle so a caller can map data coordinates to the drawing.

#### Scenario: Plot area shrinks for a legend

- **WHEN** a legend is placed on the right
- **THEN** the reported plot area is narrower by the legend's measured width plus the documented
  gap

#### Scenario: Plot-area rectangle is reported

- **WHEN** a chart is laid out
- **THEN** the result includes the plot-area rectangle and the axis-to-pixel mapping

#### Scenario: Insufficient space degrades in a defined order

- **WHEN** the target rectangle is too small for every element
- **THEN** elements are dropped in the documented order, the result reports what was dropped, and
  the plot area is never reduced below its documented minimum

### Requirement: Text is measured through an injected interface, never assumed

Layout SHALL measure text through an interface the caller supplies, so measurement matches the
surface that will draw it. Layout SHALL NOT estimate text size from character counts.

#### Scenario: Vietnamese text is measured, not estimated

- **WHEN** a chart with Vietnamese labels carrying tone marks is laid out
- **THEN** the space reserved reflects the measured height and width, including the marks

#### Scenario: Measurement differences change layout, not correctness

- **WHEN** the same chart is laid out with two different measurement implementations
- **THEN** both produce valid layouts with no overlapping text, though the positions differ

### Requirement: Category and value scales map data to the plot area deterministically

Layout SHALL compute the category positions and the value scale, including automatic axis bounds
and tick selection, deterministically from the data and the axis settings, and SHALL expose the
mapping so data labels and interaction can use the same arithmetic.

#### Scenario: Tick selection is stable

- **WHEN** automatic ticks are computed for the same data twice
- **THEN** the same tick values are chosen

#### Scenario: Mapping is exposed and consistent

- **WHEN** a data point's position is computed by layout and independently through the exposed
  mapping
- **THEN** the two agree

#### Scenario: A single-value series still scales

- **WHEN** every value in a series is identical
- **THEN** the axis bounds are chosen by the documented rule rather than collapsing to a zero
  range

### Requirement: Labels avoid overlap by a documented strategy

Category and data labels SHALL be placed without overlapping, using the documented strategy —
rotation, staggering, skipping with a reported interval, or elision — and the result SHALL report
which strategy was applied.

#### Scenario: Long Vietnamese categories rotate

- **WHEN** category labels are long Vietnamese phrases that would overlap horizontally
- **THEN** they are rotated or staggered as documented and the result reports it

#### Scenario: Skipped labels are reported

- **WHEN** there are too many categories to label individually
- **THEN** labels are drawn at a reported interval rather than overlapping

#### Scenario: Elided text keeps its full value available

- **WHEN** a label is elided
- **THEN** the primitive carries the full text for assistive technology and tooltips

### Requirement: Unplottable data is reported, never fabricated

Points that cannot be plotted — errors, non-positive values on a logarithmic axis, missing
categories — SHALL be omitted and reported in the layout result. Layout SHALL NOT substitute
zero, interpolate a value, or drop them silently.

#### Scenario: Error points are reported

- **WHEN** a series contains error values
- **THEN** the layout result names the omitted points and they are absent from the drawing

#### Scenario: No silent substitution

- **WHEN** a non-positive value meets a logarithmic axis
- **THEN** the point is reported as unplottable and nothing is drawn at zero

### Requirement: Layout is bounded and never panics

Layout SHALL impose documented limits on series count, points per series and total primitives,
SHALL report an error naming the limit when exceeded, and SHALL never panic on any definition or
data, including degenerate rectangles and pathological data.

#### Scenario: Degenerate rectangle is refused cleanly

- **WHEN** layout is given a rectangle of zero or negative size
- **THEN** it returns an error rather than panicking or dividing by zero

#### Scenario: Pathological data is handled

- **WHEN** layout receives infinities, very large and very small magnitudes, and a million points
- **THEN** it produces a layout or reports a limit, and does not panic

#### Scenario: Primitive limit is reported

- **WHEN** a chart would exceed the documented primitive count
- **THEN** layout fails naming the limit rather than producing an unbounded list

### Requirement: A chart can be rendered headlessly to an image for testing and automation

A command SHALL render a chart or a sheet region to an image at a caller-specified size, through
the rasterizer, with no window, so visual behaviour is testable in continuous integration and
usable from automation.

#### Scenario: Headless image render

- **WHEN** an automation client renders a chart to an image at a given size
- **THEN** it receives the image bytes and the render reports its warnings

#### Scenario: Render is reproducible

- **WHEN** the same chart is rendered twice at the same size with the same fonts
- **THEN** the two images are identical
