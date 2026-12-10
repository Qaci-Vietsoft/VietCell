# Spec Delta

## Purpose

Lays out mathematical notation — fractions, roots, exponents, sums, matrices — into the same drawing
primitives everything else uses, so an equation on a lesson sheet prints, exports to PDF and renders
headlessly like a chart does.

## ADDED Requirements

### Requirement: An equation is stored as source text, not as a picture

An equation object SHALL store its notation as text in one documented source language, plus the
font size it is set at. The laid-out result SHALL be derived from that text, so an equation can be
edited, searched and round-tripped without loss.

#### Scenario: The source survives a round trip

- **WHEN** a workbook containing equations is saved and reopened
- **THEN** each equation's source text and size are unchanged

#### Scenario: Editing the source changes the drawing

- **WHEN** an equation's source text is edited
- **THEN** the drawn result reflects the new notation on the next render

#### Scenario: It is not stored as an image

- **WHEN** the saved file is inspected
- **THEN** the equation is present as text, not as a rasterized picture

### Requirement: Layout is a pure function into drawing primitives

Equation layout SHALL take the source text, a font size and a text-measurement interface, and SHALL
return drawing primitives — glyph runs, rules and filled paths — with no toolkit, no window and no
global state. The same inputs SHALL give identical output.

#### Scenario: Layout runs headless

- **WHEN** an equation is laid out in a command-line process with no display
- **THEN** it produces its primitives successfully

#### Scenario: Output is deterministic

- **WHEN** the same equation is laid out twice with the same inputs
- **THEN** the two primitive lists are identical

#### Scenario: The crate carries no toolkit dependency

- **WHEN** the layer check inspects the equation layout code
- **THEN** it reports no GUI, windowing or graphics-surface dependency

#### Scenario: Text is measured, never estimated

- **WHEN** an equation containing Vietnamese text in an operator name is laid out
- **THEN** the space reserved comes from the measurement interface, including its tone marks

### Requirement: A declared set of constructs is supported, and the rest is refused

VietCell SHALL declare which mathematical constructs it lays out — at least fractions, radicals,
superscripts and subscripts, large operators with limits, delimiters that grow, matrices, accents
and the symbol set. A construct outside the declared set SHALL be reported as unsupported with its
position, and SHALL NOT be dropped or approximated with a different construct.

#### Scenario: Declared constructs are enumerable

- **WHEN** the construct catalogue is listed
- **THEN** every supported construct is reported with its translated name

#### Scenario: An unsupported construct is located

- **WHEN** an equation uses a construct outside the set
- **THEN** layout reports it as unsupported with its position in the source, and the equation is
  marked as not fully rendered

#### Scenario: No silent approximation

- **WHEN** that equation is drawn
- **THEN** the unsupported part is shown as an explicit marker rather than as a similar-looking
  construct

### Requirement: An equation renders at the drawing's own scale and prints as vectors

The laid-out primitives SHALL scale with the output rather than being rasterized, SHALL be drawn by
the rasterizer, the interface and the PDF writer identically within the documented tolerance, and
SHALL take their colour from resolved theme values.

#### Scenario: Magnifying stays sharp

- **WHEN** a PDF containing an equation is magnified
- **THEN** its rules and glyphs remain sharp

#### Scenario: Consumers agree

- **WHEN** an equation's primitives are drawn by the rasterizer and by the PDF writer
- **THEN** the comparison test reports agreement within the documented tolerance

#### Scenario: Both themes render legibly

- **WHEN** an equation is drawn under the light and the dark theme
- **THEN** its colour comes from resolved tokens and meets the glyph contrast requirement against
  the sheet background in both

### Requirement: An equation has an accessible reading

An equation object SHALL expose the author's alternative text where present, and otherwise a
generated reading derived from its source structure, so a reader who cannot see it learns what it
says.

#### Scenario: Author text takes precedence

- **WHEN** an author supplied Vietnamese alternative text for an equation
- **THEN** that text is announced unchanged

#### Scenario: A generated reading describes the structure

- **WHEN** an equation with no alternative text is focused
- **THEN** a reading derived from its constructs is exposed, naming the fraction, the radical or the
  operator it contains

#### Scenario: The accessibility check lists an undescribed equation

- **WHEN** the accessibility check runs
- **THEN** an equation with neither author text nor a derivable reading is listed with its sheet and
  position

### Requirement: Layout is bounded and never panics

Layout SHALL impose documented limits on source length, nesting depth, matrix size and total
primitives, SHALL report an error naming the limit when exceeded, and SHALL never panic or overflow
the stack on any source text, including malformed and hostile input.

#### Scenario: Deep nesting is refused by limit

- **WHEN** an equation nests fractions beyond the documented depth
- **THEN** layout fails naming the depth limit

#### Scenario: Malformed source is reported with a position

- **WHEN** the source text is unbalanced or truncated
- **THEN** layout reports the error with the position in the source, and the object is marked as not
  rendered

#### Scenario: Hostile corpus is safe

- **WHEN** the hostile equation corpus is laid out — unbalanced delimiters, a million operators,
  embedded NUL, very deep nesting, enormous matrices
- **THEN** each returns an error or lays out, and none panics or overflows the stack

### Requirement: Equation operations are commands available headless

Creating, editing, listing and rendering an equation SHALL each be a registered command with a
headless path, and rendering SHALL be able to produce an image at a caller-specified size for
testing and automation.

#### Scenario: Creating an equation headless

- **WHEN** an automation client creates an equation from source text at an anchor
- **THEN** the object exists and the result reports any unsupported construct

#### Scenario: Headless render is reproducible

- **WHEN** the same equation is rendered twice at the same size with the same fonts
- **THEN** the two images are identical
