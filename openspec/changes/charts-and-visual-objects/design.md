# Design

## Context

See `proposal.md` — Why. The ranges series read come from `workbook-model-and-editing`; axis and
label formatting comes from `locale-and-number-formats`; the structural rewrite pass that keeps
anchors correct is also that change's.

The constraint that shapes everything here is layering: `crates/chart` sits at layer 3, below the
interface. It cannot ask a window how wide a string is, cannot own a canvas, and cannot reach for
a plotting library that assumes one. So the design question is not "which chart library" but "what
is the narrow interface through which layout gets text metrics and emits drawing".

## Goals / Non-Goals

**Goals:**

- Chart layout as a pure function, testable in continuous integration without a display.
- One primitive vocabulary that the window, the PDF writer and the rasterizer all consume, with no
  consumer-specific branches in layout.
- Charts and sparklines that are honest about data they cannot plot, and readable without colour
  perception.
- Determinism: same inputs, identical primitives, identical pixels.

**Non-Goals:**

- Interaction. Hit-testing, drag handles and the chart task pane are
  `ui-shell-and-accessibility`'s; layout exposes the coordinate mapping they need and stops there.
- Serialization. `file-formats-print-and-export` writes this model into the package.
- Three-dimensional types, map charts and anything needing an external service. Declared absent and
  reported, never approximated with a different chart.

## Decisions

### Separate the chart *definition* from chart *layout*

`model/chart-definition` lives in `crates/model` at layer 2: it is data, bound to ranges, and it is
what gets saved. `render/chart-layout` lives in `crates/chart` at layer 3 and depends on the
definition plus resolved data.

The split matters because the definition must be editable, undoable and serializable without any
rendering code present, and because a headless automation client that builds a chart should not pay
for layout.

### Text measurement is an injected trait, not a dependency

`trait TextMetrics { fn measure(&self, run: &TextRunSpec) -> Metrics; }`. Layout takes
`&dyn TextMetrics`. The interface passes an implementation backed by its real font stack; the PDF
writer passes one backed by the embedded font metrics; tests pass a deterministic stub.

*Alternative considered:* layout estimates text size from character count and font size. Rejected
outright — it is the standard way charts end up with overlapping Vietnamese labels, because tone
marks change height and no character-count heuristic knows that.

A consequence the spec states: two measurement implementations produce *different but both valid*
layouts. Tests must therefore assert invariants ("no two label rectangles intersect"), not pixel
positions.

### A closed primitive enum, matched exhaustively

`Primitive` is an enum with no catch-all variant, and consumers match exhaustively. Adding a
variant breaks every consumer's compile — which is the point: a chart feature that emits something
the PDF writer silently ignores would produce a chart that prints wrong, and that is exactly the
class of bug that is hard to notice.

A test asserts consumers do not use a wildcard arm, so the compile-time guarantee cannot be
defeated by a convenient `_ => {}`.

### Primitives carry resolved colours and full text

Theme resolution happens *before* primitives exist, so a consumer needs no theme — stated in the
spec because it is what lets the PDF writer stay at layer 0. Elided text runs carry the complete
string, so the accessible reading of a chart is derivable from the primitive list rather than
requiring a second traversal of the definition. That is how
`ui-shell-and-accessibility` will describe a chart to a screen reader without re-implementing
layout.

### Device-independent units with explicit scale at the consumer

Geometry is in a documented device-independent unit; the consumer applies its scale. Line widths
have a documented physical minimum so hairlines survive a print job, where "one pixel" is
meaningless.

### Deterministic automatic axis bounds and tick selection

Automatic bounds come from a documented algorithm: expand the data range to "nice" numbers
(multiples of 1, 2, 2.5, 5 times a power of ten), pick a tick count from the available space,
handle the all-equal-values case by a stated rule rather than a zero-height range. Determinism is a
spec requirement, so the algorithm takes no input other than data, axis settings and available
space — no clock, no hash iteration, no floating-point accumulation order that varies.

### Label overlap resolved by a documented cascade, and the choice reported

Horizontal, then rotated, then staggered, then skipped at an interval, then elided. The layout
result reports which step was used. Reporting it is what makes it testable and what lets the
interface tell a user "labels are shown every third category".

### Unplottable data is a reported list, not a substitution

Errors, non-positive values on a log axis and missing categories go into
`LayoutResult::unplottable`, and the point is simply absent from the drawing. Substituting zero is
the single most dangerous thing a chart can do — it draws a plausible, wrong picture — and the
project's "never present partial behaviour as success" rule applies to pictures as much as to
numbers.

### Sparklines are cell decorations, not objects

A sparkline group is a model record holding its cells and data ranges; the cell keeps its own
value and remains editable. Making sparklines objects would give them anchors, z-order and
selection semantics they do not want, and would break typing into the cell.

Group scaling is the default because individual scaling makes a column of sparklines actively
misleading — each cell would fill its own height regardless of magnitude. The spec requires the
mode to be reportable so the user can tell which comparison they are looking at.

### Accessibility obligations are specified, not left to the interface

No-colour-alone and contrast are requirements *here*, in the renderer, because by the time the
interface draws a primitive list the decision has already been made. The default series palette
varies lightness as well as hue, and multi-series line charts vary marker shape by default. A
contrast test over the palette against both theme backgrounds runs in continuous integration.

### Headless image rendering is a first-class command

`render.chart` / `render.range` to an image at a given size, with fonts supplied explicitly. This
serves three purposes at once: visual regression testing in continuous integration, the agent
interface's ability to show a user what a sheet looks like, and the "every feature works without
the GUI" invariant.

Fonts as an explicit input is what makes the output reproducible across machines — otherwise the
test passes on the developer's laptop and fails in the container.

## Risks / Trade-offs

- **Writing chart layout from scratch is a large surface with many small visual judgements.** →
  Keep the type catalogue honest: declare what is supported, report the rest as unsupported, and
  grow the catalogue in its own changes rather than half-implementing types.
- **Injected text metrics means layout differs between consumers.** → Test invariants, not
  coordinates; add a rasterizer-versus-PDF comparison over a shared corpus with a documented
  tolerance to catch real divergence.
- **An exhaustive closed enum makes adding a primitive expensive.** → That cost is the feature; it
  is paid once per primitive and it prevents silently-ignored drawing.
- **Visual regression tests are notoriously brittle.** → Fonts are explicit inputs, rasterization
  is deterministic, and comparisons use a documented tolerance; a failure should mean a real change.
- **"Nice number" axis algorithms have corner cases (all-equal values, single point, huge
  magnitudes).** → Each corner is a stated rule with its own test rather than an emergent
  behaviour.
- **Group-scaled sparklines can look empty for a small row next to a huge one.** → That is the
  honest picture; the mode is reportable and switchable, and the spec requires the empty-range case
  to say so rather than draw a flat line.

## Migration Plan

No migration. Order: the primitive vocabulary and the rasterizer land first, with the
consumer-agreement corpus; then the chart definition in the model; then layout per chart-type
family, each family with its own tests; sparklines last, since they reuse layout's scale
arithmetic.

## Open Questions

- Whether to expose the coordinate mapping as a value or as a callable, for interaction use.
  Deferrable: `ui-shell-and-accessibility` owns interaction and either shape satisfies the spec's
  requirement that the mapping be exposed and consistent.
- Which chart-type families to ship first. Deferrable: the spec requires the supported set to be
  declared and the rest reported as unsupported, which is true for any order.
