# render/drawing-primitives Specification

## Purpose

The small vocabulary of drawing operations everything visual in VietCell is expressed in — lines,
paths, text runs, images, clips — so one chart layout can be drawn by the window, the PDF writer
and the rasterizer without any of them knowing about charts.

## Requirements

### Requirement: The primitive set is small, closed and toolkit-neutral

The vocabulary SHALL consist of a documented, closed set: filled and stroked paths, line
segments, rectangles, ellipses, text runs, image placements, and clip regions, each with
geometry, style and an optional identity. No primitive SHALL reference a toolkit type.

#### Scenario: Every visual feature is expressible

- **WHEN** the chart layout and the sparkline renderer are exercised over the full type catalogue
- **THEN** every output is expressed using only the declared primitives

#### Scenario: Adding a primitive is a visible change

- **WHEN** a new primitive kind is added
- **THEN** every consumer fails to compile until it handles the new kind, which a test confirms is
  exhaustive matching rather than a catch-all

#### Scenario: No toolkit types leak

- **WHEN** the layer check inspects the primitive crate
- **THEN** it reports no toolkit dependency

### Requirement: Coordinates are device-independent with explicit units

Primitive geometry SHALL use a documented device-independent unit, and a consumer SHALL apply its
own scale factor. A primitive SHALL NOT carry pixel assumptions, so the same list draws correctly
on a high-density display and in a print job.

#### Scenario: The same list draws at two scales

- **WHEN** one primitive list is drawn at one and at two times scale
- **THEN** both outputs are correct, the second simply larger

#### Scenario: Line widths scale with the output

- **WHEN** a hairline stroke is drawn in a print job
- **THEN** its width is the documented physical minimum rather than one pixel

### Requirement: A text run carries everything needed to draw and to read it

A text run SHALL carry its string, its font request, its size, its colour, its alignment, its
baseline position and its full untruncated text when the drawn form is elided. A consumer SHALL
be able to produce both the visual output and an accessible reading from it.

#### Scenario: Elided run keeps its full text

- **WHEN** a text run is elided for width
- **THEN** the primitive still carries the complete string

#### Scenario: Vietnamese baseline alignment is explicit

- **WHEN** a text run contains Vietnamese characters with stacked tone marks
- **THEN** its baseline position and measured extent are carried explicitly, so the marks are not
  clipped by the consumer

#### Scenario: Accessible reading is derivable

- **WHEN** a primitive list for a chart is traversed for its text runs
- **THEN** the chart's title, axis labels, series names and data labels are all recoverable as
  text

### Requirement: Styles are resolved values, not theme references

By the time a primitive is produced, its colours SHALL be resolved values rather than theme
tokens, so a consumer needs no theme. Layout SHALL take the resolved theme as an input.

#### Scenario: Consumers need no theme

- **WHEN** the PDF writer draws a primitive list
- **THEN** it needs no access to the theme to produce correct colours

#### Scenario: Both themes are producible from one definition

- **WHEN** a chart is laid out once with the light theme and once with the dark theme resolved
- **THEN** the two primitive lists differ only in colour values

### Requirement: The rasterizer produces deterministic images

A rasterizer SHALL draw a primitive list to an image buffer at a given size and scale, with
documented anti-aliasing, deterministically: the same list, size, scale and fonts SHALL produce
identical bytes.

#### Scenario: Rasterization is reproducible

- **WHEN** the same primitive list is rasterized twice
- **THEN** the two images are byte-identical

#### Scenario: Fonts are an explicit input

- **WHEN** rasterization is requested
- **THEN** the fonts used are supplied explicitly, so output does not depend on what is installed

#### Scenario: Vietnamese text rasterizes without clipping

- **WHEN** a primitive list containing Vietnamese text with tone marks is rasterized
- **THEN** every mark is fully within the drawn bounds

### Requirement: Clipping is explicit and nestable to a bounded depth

A clip primitive SHALL restrict subsequent drawing to its region until released, SHALL nest to a
documented depth, and SHALL be honoured identically by every consumer.

#### Scenario: Clipped content does not escape

- **WHEN** a series is drawn inside a plot-area clip and extends beyond it
- **THEN** the drawn result is confined to the clip in every consumer

#### Scenario: Nesting depth is bounded

- **WHEN** clips nest beyond the documented depth
- **THEN** the producer reports an error rather than emitting an unbounded nesting

### Requirement: Rendering is bounded and never panics

Rasterization SHALL impose documented limits on image dimensions and total primitives, SHALL
report an error naming the limit, and SHALL never panic on any primitive list, including
degenerate geometry and extreme coordinates.

#### Scenario: Oversized image is refused

- **WHEN** rasterization is requested at dimensions beyond the documented limit
- **THEN** it fails naming the limit rather than attempting the allocation

#### Scenario: Degenerate geometry is handled

- **WHEN** a primitive list contains zero-length lines, empty paths, infinite coordinates and
  not-a-number values
- **THEN** rasterization completes or returns an error, and does not panic

#### Scenario: Consumers agree on a shared corpus

- **WHEN** a corpus of primitive lists is drawn by the rasterizer and by the PDF writer
- **THEN** a comparison test asserts the two outputs agree within a documented tolerance
