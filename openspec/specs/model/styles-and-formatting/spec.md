# model/styles-and-formatting Specification

## Purpose

Describes how a cell looks — font, fill, borders, alignment, number format and protection flags
— in a way that costs almost nothing when a million cells share one appearance, and defines which
format wins when several apply to the same cell.

## Requirements

### Requirement: A cell format is a complete, interned record

A cell format SHALL comprise font (family, size, weight, slant, underline, strikethrough,
colour, script position), fill, the four borders plus diagonals with style and colour,
horizontal and vertical alignment with wrapping, shrink-to-fit, indent and rotation, reading
order, the number-format code, and the locked and hidden-formula flags. Formats SHALL be interned
so identical formats are stored once.

#### Scenario: A million cells share one stored format

- **WHEN** a bold font is applied to a million cells
- **THEN** one format record exists and each cell holds a reference to it, which a memory
  assertion demonstrates

#### Scenario: Changing one cell does not change its neighbours

- **WHEN** one of those cells is then given a different fill
- **THEN** a second format record appears, that cell references it, and the others are unchanged

#### Scenario: Format equality ignores creation order

- **WHEN** the same format is constructed by two different sequences of commands
- **THEN** both resolve to the same interned record

### Requirement: Format precedence is defined and total

A cell's effective format SHALL be resolved in a defined order: the cell's own format, then any
table style applying to it, then the column default, then the row default, then the workbook
default. Conditional formatting SHALL be applied on top of the resolved format and SHALL NOT
change it.

#### Scenario: Cell format beats column default

- **WHEN** a column default sets a currency format and one cell in it sets a date format
- **THEN** that cell displays as a date and the rest of the column as currency

#### Scenario: Conditional formatting does not alter the stored format

- **WHEN** a conditional rule colours a cell's text red and the rule stops matching
- **THEN** the cell's text returns to its resolved format's colour, which was never modified

#### Scenario: Precedence is reported

- **WHEN** an automation client asks why a cell displays as it does
- **THEN** the result names which level supplied each attribute

### Requirement: Named cell styles apply and track

A workbook SHALL hold named cell styles, including a documented set of built-ins. Applying a
named style SHALL set the attributes that style defines and leave the others. Editing a named
style SHALL update every cell using it.

#### Scenario: Editing a style updates its users

- **WHEN** a named style's font size is changed and fifty cells use that style
- **THEN** all fifty display at the new size without being individually edited

#### Scenario: Applying a style is partial by design

- **WHEN** a style that defines only a fill is applied to a cell with a custom font
- **THEN** the fill changes and the font is kept

#### Scenario: Built-in style names are translated

- **WHEN** the style gallery is listed with the interface language set to Vietnamese
- **THEN** each built-in style's displayed name is Vietnamese while its stored identity is
  unchanged

### Requirement: Applying a format to a whole row or column is stored as a default

Applying a format to an entire row or column SHALL set that row's or column's default rather than
writing a format to every cell, so the operation is constant in storage and the used range does
not expand to the grid bounds.

#### Scenario: Whole-column format costs one record

- **WHEN** a format is applied to an entire column on an empty sheet
- **THEN** one column default is stored, no per-cell records are created, and the used range does
  not grow to the whole grid

#### Scenario: Later cells inherit the default

- **WHEN** a value is typed into that column after the format was applied
- **THEN** it displays with the column's format

### Requirement: Fonts are requested by name with a reported substitution

A format SHALL store a font by family name. When the named family is unavailable, VietCell SHALL
substitute a font that covers the text's script, keep the stored name unchanged, and report the
substitution rather than appearing to use the requested font.

#### Scenario: Missing font substitutes and reports

- **WHEN** a workbook specifies a font family that is not installed
- **THEN** text renders in a covering substitute, the stored family name is unchanged on save, and
  the open result reports the substitution

#### Scenario: Vietnamese coverage drives the substitute

- **WHEN** the substitute must render Vietnamese text with stacked tone marks
- **THEN** a family covering those characters is chosen, and no character renders as a missing
  glyph box

### Requirement: Theme colours resolve through the workbook theme

A colour MAY be stored as a theme slot with a tint rather than as a fixed value. Changing the
workbook theme SHALL change every colour stored as a slot and SHALL NOT change colours stored as
fixed values.

#### Scenario: Theme change recolours slot-based cells

- **WHEN** the workbook theme is changed and some cells use theme slots while others use fixed
  colours
- **THEN** the slot-based cells take the new theme's colours and the fixed ones are unchanged

#### Scenario: Tint is applied to the slot colour

- **WHEN** a cell stores a theme slot with a lightening tint
- **THEN** its displayed colour is the themed colour adjusted by that tint

### Requirement: Format operations are commands and are undoable

Every formatting change SHALL be a registered command, SHALL be available headless, and SHALL be
undoable as one step per command. Copying a format from one range to another SHALL be a command
rather than an interface-only gesture.

#### Scenario: Formatting headless

- **WHEN** an automation client applies a border and a number format to a range
- **THEN** both are applied and the result reports success, with no interface involved

#### Scenario: One undo reverts one formatting command

- **WHEN** a command applies bold to a range and the user undoes once
- **THEN** the whole range returns to its previous format
