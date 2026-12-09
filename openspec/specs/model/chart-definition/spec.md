# model/chart-definition Specification

## Purpose

Describes what a chart is — its type, its series, its axes and its labels — as data bound to
ranges, so a chart updates when the cells do and means the same thing whether it is drawn on
screen, printed, or written to a file.

## Requirements

### Requirement: A chart is a typed set of series bound to ranges

A chart SHALL have a type, one or more series, and an optional category source. Each series SHALL
bind its values, its optional name and its optional category override to ranges or to literal
arrays, and SHALL recalculate when those ranges change.

#### Scenario: Chart follows its data

- **WHEN** a value in a series range changes
- **THEN** the chart's drawn result reflects the new value on the next render

#### Scenario: Series name comes from a cell

- **WHEN** a series name is bound to a cell containing Vietnamese text
- **THEN** the legend shows that text, and it updates when the cell changes

#### Scenario: A deleted series range is reported

- **WHEN** the range a series binds to is deleted
- **THEN** the series is marked as having a broken reference and the chart reports it, rather than
  drawing nothing silently

### Requirement: Supported chart types are declared and unsupported ones are refused

VietCell SHALL declare the chart types it supports, including at least column, bar, line, area,
pie, doughnut, scatter, bubble, radar, stock, histogram, box-and-whisker, waterfall, treemap and
combination charts, each with its documented variants. A type outside the declared set SHALL be
reported as unsupported and SHALL NOT be substituted with a different type.

#### Scenario: Declared types are enumerable

- **WHEN** the chart type catalogue is listed
- **THEN** every supported type and variant is reported, with translated names

#### Scenario: Unsupported type is not substituted

- **WHEN** a file contains a chart of an unsupported type
- **THEN** the chart is reported as unsupported with its location and is not drawn as another type

#### Scenario: Combination charts mix types per series

- **WHEN** a combination chart assigns a column type to one series and a line type to another
- **THEN** each series is drawn with its own type on the chart

### Requirement: Axes have scale, tick and format behaviour

Each axis SHALL support automatic or explicit minimum, maximum and tick intervals, a logarithmic
option, reversed direction, a crossing point, tick mark and label placement, and a number format.
Automatic bounds SHALL be computed deterministically from the data.

#### Scenario: Automatic bounds are deterministic

- **WHEN** the same data is laid out twice with automatic axis bounds
- **THEN** the bounds are identical

#### Scenario: Explicit bounds clip the data visibly

- **WHEN** an explicit maximum is below the largest value
- **THEN** the drawn series is clipped at the axis and the clipping is visible rather than the
  value being silently rescaled

#### Scenario: Axis labels use the locale's number format

- **WHEN** a value axis carries a currency format and the data locale is vi-VN
- **THEN** the axis labels show dot grouping, comma decimals and the đồng symbol as the format
  specifies

#### Scenario: Logarithmic axis refuses non-positive data

- **WHEN** a logarithmic axis is applied to data containing zero or negative values
- **THEN** those points are reported as unplottable rather than being dropped silently

### Requirement: Titles, legends, labels and gridlines are configurable

A chart SHALL support a title, axis titles, a legend with a position, data labels with a choice of
contents and a number format, major and minor gridlines, and a plot area. Text elements SHALL be
bindable to cells as well as set literally.

#### Scenario: Title bound to a cell updates

- **WHEN** a chart title is bound to a cell and that cell's Vietnamese text changes
- **THEN** the chart title changes with it

#### Scenario: Data labels show chosen contents

- **WHEN** data labels are set to show value and percentage
- **THEN** each label shows both, formatted through the chart's number format

#### Scenario: Legend position is honoured

- **WHEN** the legend is moved to the bottom
- **THEN** the plot area grows and the legend is drawn below it

#### Scenario: Long Vietnamese labels do not overlap

- **WHEN** category labels are long Vietnamese phrases
- **THEN** they are rotated, staggered or elided as documented, and never drawn overlapping

### Requirement: Blanks, errors and hidden data have declared handling

A chart SHALL declare how it treats blank cells — as gaps, as zero, or by connecting across them
— how it treats error values, and whether data in hidden rows and columns is plotted. The default
SHALL be documented.

#### Scenario: Blanks as gaps leave the line broken

- **WHEN** a line series contains a blank and the setting is gaps
- **THEN** the line is broken at that point

#### Scenario: Blanks as zero drops the line

- **WHEN** the same series is set to treat blanks as zero
- **THEN** the line descends to zero at that point

#### Scenario: Error values are not plotted as zero

- **WHEN** a series range contains an error value
- **THEN** that point is omitted and reported, not plotted as zero

#### Scenario: Hidden data setting is honoured

- **WHEN** rows containing series data are hidden and the chart is set not to plot hidden data
- **THEN** those points disappear from the chart

### Requirement: Error bars, trendlines and secondary axes are supported with stated methods

A series MAY carry error bars from a fixed value, a percentage, a standard deviation, a standard
error or a custom range; a trendline of a documented kind with its equation and fit statistic
available; and an assignment to a secondary axis. Each computed statistic's method SHALL be
documented.

#### Scenario: Trendline reports its equation

- **WHEN** a linear trendline is added and its equation display is enabled
- **THEN** the equation and the fit statistic are shown, computed by the documented method

#### Scenario: Secondary axis scales independently

- **WHEN** one series is moved to the secondary axis
- **THEN** it is scaled by that axis and both axes are drawn

#### Scenario: A trendline that cannot be fitted is reported

- **WHEN** a trendline kind cannot be fitted to the data
- **THEN** it is reported as not fitted rather than drawn from a fallback

### Requirement: Chart colours come from theme tokens

Series colours, axis and gridline colours and text colours SHALL be taken from the workbook
theme's tokens unless explicitly overridden per element, so changing the theme restyles the chart.
Default series colours SHALL be a documented, accessible sequence.

#### Scenario: Theme change restyles the chart

- **WHEN** the workbook theme changes and a chart uses default colours
- **THEN** the chart's series colours change with the theme

#### Scenario: Explicit override survives a theme change

- **WHEN** a series colour is set explicitly
- **THEN** a theme change leaves it unchanged

#### Scenario: Default sequence is distinguishable

- **WHEN** the default series colour sequence is checked
- **THEN** adjacent colours differ in lightness as well as hue, so they remain distinguishable
  without colour perception

### Requirement: Chart information does not depend on colour alone

A chart with more than one series SHALL distinguish them by a second channel in addition to
colour — marker shape, line pattern, fill pattern or direct labelling — and its text SHALL meet
the contrast requirement against its background.

#### Scenario: Multi-series line chart varies markers

- **WHEN** a line chart has three series with default styling
- **THEN** each series has a distinct marker shape or line pattern as well as a distinct colour

#### Scenario: Chart text meets contrast

- **WHEN** a chart's titles, labels and axis text are checked against their backgrounds
- **THEN** every pair meets the text contrast requirement in both the light and dark themes

#### Scenario: Pie slices are directly labelled or patterned

- **WHEN** a pie chart has more than two slices with default styling
- **THEN** the slices are distinguishable without relying on colour, by labelling or pattern

### Requirement: Chart definition operations are commands available headless

Creating a chart, changing its type, adding and removing series, configuring axes, titles,
legends, labels, error bars and trendlines, and listing a chart's definition SHALL each be a
registered command with a headless path.

#### Scenario: Building a chart headless

- **WHEN** an automation client creates a column chart over a range and sets its title and legend
  position
- **THEN** the chart exists with that definition, reported in the result

#### Scenario: Listing a chart's definition

- **WHEN** an automation client reads a chart
- **THEN** it receives the type, every series with its bound ranges, the axis settings and the
  label configuration
