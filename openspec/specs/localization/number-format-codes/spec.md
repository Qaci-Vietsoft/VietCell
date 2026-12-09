# localization/number-format-codes Specification

## Purpose

Turns a stored value and a format code into the text a user reads, so a number can show as a
Vietnamese đồng amount, a day-month-year date, a percentage or an elapsed duration without
changing the value underneath.

## Requirements

### Requirement: A format code has up to four sections

A format code SHALL be divided by semicolons into at most four sections, applied in order to
positive numbers, negative numbers, zero, and text. A code with fewer sections SHALL apply the
documented fallbacks: one section applies to all numbers, two apply to non-negative and
negative, three leave text unformatted.

#### Scenario: Two sections split by sign

- **WHEN** a code has two sections and the value is negative
- **THEN** the second section formats it, and the sign is produced by that section rather than
  prepended automatically

#### Scenario: Text section only applies to text

- **WHEN** a four-section code formats a text value
- **THEN** the fourth section is used and the numeric sections are not consulted

#### Scenario: A fifth section is rejected

- **WHEN** a code contains five sections
- **THEN** parsing fails with an error naming the section count, and the cell keeps its previous
  format

### Requirement: Digit placeholders control rounding and padding

The code SHALL support a placeholder that shows a digit or zero, one that shows a digit or
nothing, and one that shows a digit or an aligning space. The integer part SHALL never be
truncated; the fractional part SHALL be rounded half away from zero to the number of fractional
placeholders.

#### Scenario: Fraction is rounded, not truncated

- **WHEN** a value with three decimal places is formatted with two fractional placeholders and
  its third decimal is 5
- **THEN** the second decimal is rounded up

#### Scenario: Integer part is never cut

- **WHEN** a four-digit value is formatted with a code having two integer placeholders
- **THEN** all four digits are shown

#### Scenario: Optional placeholder omits a zero

- **WHEN** a whole number is formatted with an optional fractional placeholder
- **THEN** no decimal separator and no trailing zero are shown

### Requirement: Grouping and scaling come from the code and the locale

A grouping separator inside the digit placeholders SHALL enable locale grouping. The same
separator placed after the last digit placeholder SHALL instead scale the value down by a
thousand per occurrence. A percent sign SHALL scale the value up by a hundred and show the sign.

#### Scenario: Vietnamese grouping uses the locale separator

- **WHEN** a value in the millions is formatted with grouping under vi-VN
- **THEN** the groups are separated by a dot and the decimal separator is a comma

#### Scenario: Trailing separator scales to thousands

- **WHEN** a value of 1,500,000 is formatted with a code ending in one grouping separator after
  the digits
- **THEN** the displayed number is 1,500 scaled to thousands, and the stored value is unchanged

#### Scenario: Percent scales and marks

- **WHEN** the stored value 0.075 is formatted as a percentage with one decimal
- **THEN** the display reads 7.5 followed by the percent sign, with the locale's decimal
  separator

### Requirement: Date and time patterns format a serial

The code SHALL support year, month, day, hour, minute, second and fractional-second patterns,
twelve-hour time with a meridiem indicator, and the locale's month and day names in long and
short form. Minute and month SHALL be disambiguated by position relative to a time pattern.

#### Scenario: Vietnamese month name is used

- **WHEN** a serial is formatted with a long month-name pattern under vi-VN
- **THEN** the Vietnamese month name is shown

#### Scenario: Minute versus month is resolved by context

- **WHEN** the same letter pattern appears after an hour pattern and elsewhere after a day
  pattern
- **THEN** the first is formatted as minutes and the second as a month

#### Scenario: A non-serial value with a date code

- **WHEN** a text value carries a date format code
- **THEN** the text section applies if present, and otherwise the text is shown unformatted
  rather than converted

### Requirement: Elapsed time exceeds the clock

A pattern enclosed in square brackets SHALL show elapsed hours, minutes or seconds accumulated
rather than wrapped, so a total of 30 hours shows as 30 and not as 6.

#### Scenario: Hours accumulate past 24

- **WHEN** a serial representing 30 hours is formatted with an elapsed-hours pattern
- **THEN** the display reads 30 hours

#### Scenario: Wrapped pattern still wraps

- **WHEN** the same serial is formatted with an ordinary hours pattern
- **THEN** the display reads 6 hours

### Requirement: Fractions and scientific notation

The code SHALL support a fraction form with a fixed or digit-limited denominator, and a
scientific form with an exponent whose sign and digit count the code controls.

#### Scenario: Fraction with a limited denominator

- **WHEN** a value is formatted as a fraction with a two-digit denominator limit
- **THEN** the nearest fraction with a denominator under 100 is shown

#### Scenario: Scientific exponent shows its sign

- **WHEN** a small value is formatted with a scientific code requiring an exponent sign
- **THEN** the exponent is shown with a minus sign and the required number of digits

### Requirement: Literals, repeat-and-fill and padding

A code SHALL include literal characters directly, escaped, or in quotes, and SHALL support a
repeat-and-fill marker that fills the remaining column width with the following character and a
width-padding marker that reserves the width of the following character.

#### Scenario: Repeat fills the column

- **WHEN** a code uses the repeat marker followed by a dash and the cell is widened
- **THEN** the dashes fill the new width and the value stays aligned

#### Scenario: Padding reserves width without printing

- **WHEN** a code uses the padding marker followed by a closing parenthesis
- **THEN** a space the width of that parenthesis is reserved and no parenthesis is drawn

### Requirement: Colours and comparison conditions select a section

A section MAY name a colour, applied to the displayed text. A section MAY carry a comparison
condition, and the first section whose condition matches SHALL be used. A conditional code
SHALL fall back to the last unconditional section when no condition matches.

#### Scenario: Negative values are coloured

- **WHEN** a code colours its negative section red and the value is negative
- **THEN** the displayed text is red, and the cell's own font colour is unchanged

#### Scenario: Condition selects a section

- **WHEN** a code's first section applies to values above a threshold and the value is below it
- **THEN** a later section formats the value

#### Scenario: Colour must be from the documented set

- **WHEN** a code names a colour outside the documented set
- **THEN** parsing fails naming the colour, and the cell keeps its previous format

### Requirement: The General format adapts to the value and the width

When no format is set, a value SHALL be displayed under the General format: a number shows as
many significant digits as fit the column, switching to scientific notation when the magnitude
makes the fixed form unreadable; text shows unchanged; and a value too wide for its column after
adaptation SHALL be shown as a width-overflow marker rather than silently truncated.

#### Scenario: Narrow column switches to scientific

- **WHEN** a very large number is displayed under General in a narrow column
- **THEN** it is shown in scientific notation rather than cut off

#### Scenario: Overflow is visible

- **WHEN** a date-formatted value cannot fit its column at all
- **THEN** the cell shows the overflow marker, and widening the column restores the value

#### Scenario: General uses locale separators

- **WHEN** a fractional number is displayed under General with the data locale set to vi-VN
- **THEN** its decimal separator is a comma

### Requirement: Format codes are stored unlocalized

A format code SHALL be stored in its interchange form, with the pattern letters and the
separator placeholders independent of locale, and SHALL be presented to the user in the locale's
conventions. A workbook SHALL therefore display correctly for a user in another locale.

#### Scenario: A code written under vi-VN opens elsewhere

- **WHEN** a workbook whose cells use grouped currency codes is opened with a different data
  locale
- **THEN** the numbers group and separate using that locale's conventions from the same stored
  code

#### Scenario: The format dialog shows locale conventions

- **WHEN** a user in vi-VN inspects a cell's custom format
- **THEN** the sample preview uses Vietnamese separators while the stored code is unchanged

### Requirement: Built-in formats include Vietnamese conventions

VietCell SHALL ship a catalogue of built-in formats, and that catalogue SHALL include a
Vietnamese đồng currency format and an accounting form of it, day-month-year short and long
date formats, and a 24-hour time format, available whenever the data locale is vi-VN.

#### Scenario: Đồng currency is one click away

- **WHEN** a vi-VN user applies the currency format from the catalogue
- **THEN** the cell shows the đồng symbol in the position Vietnamese convention uses, with dot
  grouping and no decimals by default

#### Scenario: Short date is day-month-year

- **WHEN** a vi-VN user applies the short date format
- **THEN** the date displays day first, then month, then year

#### Scenario: Catalogue names are translated

- **WHEN** the catalogue is listed with the interface language set to Vietnamese
- **THEN** each format's name is Vietnamese while its stored code is unchanged
