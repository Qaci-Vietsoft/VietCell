# Spec Delta

## Purpose

Gives Vietnamese users the three calculations they otherwise do by hand — an amount written out in
Vietnamese words, a personal name split into its parts, and a date converted between the solar and
lunar calendars — as ordinary worksheet functions.

## ADDED Requirements

### Requirement: Vietnamese functions live in a declared namespace

Functions specific to Vietnamese SHALL carry a documented name prefix that marks them as VietCell
extensions, SHALL be declared through the same function registry as every other function, and
SHALL NOT use a name that appears in the published function list VietCell measures parity against.

#### Scenario: Prefix marks the extension

- **WHEN** the function catalogue is listed
- **THEN** each Vietnamese-specific function is shown with the documented prefix and marked as a
  VietCell extension rather than a parity function

#### Scenario: No collision with a published name

- **WHEN** the registry is compared against the committed published function list
- **THEN** no Vietnamese-specific function shares a name with any entry, and a collision fails the
  check naming both

#### Scenario: Coverage counts them separately

- **WHEN** the coverage report is generated
- **THEN** extension functions are counted apart from parity functions, so neither number is
  inflated by the other

### Requirement: A workbook using them states what happens elsewhere

Saving a workbook that uses an extension function SHALL store the formula so that the cell's last
computed value remains readable in another application, and the save result SHALL report that the
formula itself will not recalculate there.

#### Scenario: Save warns about portability

- **WHEN** a workbook containing an extension function is saved
- **THEN** the result reports that those formulas do not recalculate in applications without
  VietCell, naming the cells

#### Scenario: The cached value survives

- **WHEN** that file is opened in an application that does not know the function
- **THEN** the cell shows the value VietCell last computed rather than an empty cell

#### Scenario: Reopening in VietCell recalculates

- **WHEN** the same file is reopened in VietCell
- **THEN** the formula recalculates normally

### Requirement: Number to words reads an amount in Vietnamese

A function SHALL convert a number to Vietnamese words. It SHALL handle the irregular forms
Vietnamese uses: the "mươi" contraction, "một" becoming "mốt" in the units place of a ten, "năm"
becoming "lăm" after a ten, the zero-tens filler "linh" or "lẻ", and the grouping words for
thousand, million and billion. Options SHALL control capitalization, a currency word, and whether
the result ends with a closing word.

#### Scenario: Irregular unit forms are produced

- **WHEN** the numbers 21, 15 and 105 are converted
- **THEN** the results use the conventional Vietnamese forms for each — the "mốt" form for the unit
  after a ten, the "lăm" form for five after a ten, and the zero-tens filler before a lone unit

#### Scenario: Grouping words scale correctly

- **WHEN** a number in the billions is converted
- **THEN** the grouping words for thousand, million and billion appear in the conventional order
  with no group omitted or repeated

#### Scenario: Currency option appends the unit word

- **WHEN** the currency option names Vietnamese đồng
- **THEN** the result ends with the đồng word, and with the closing word when that option is on

#### Scenario: A decimal fraction is handled as documented

- **WHEN** a number with a fractional part is converted
- **THEN** the documented behaviour applies — reading the fraction, rounding it, or refusing — and
  the documentation states which, rather than silently dropping it

#### Scenario: Out-of-range input is refused

- **WHEN** a number beyond the documented magnitude limit, or a negative number where the options
  forbid one, is converted
- **THEN** the function returns an error naming the limit rather than a truncated reading

#### Scenario: Reference cases come from a cited list

- **WHEN** the function's tests are reviewed
- **THEN** its expected readings come from a cited Vietnamese source rather than from VietCell's
  own output

### Requirement: Name parsing splits a Vietnamese name into parts it can defend

A function SHALL split a Vietnamese personal name into family name, middle names and given name,
and a companion function SHALL recompose them. The split SHALL use the convention that the first
token is the family name and the last is the given name, with everything between as middle names,
and SHALL report low confidence rather than guessing when the name does not fit that shape.

#### Scenario: A three-part name splits conventionally

- **WHEN** a three-token Vietnamese name is split
- **THEN** the first token is the family name, the last is the given name, and the middle token is
  the middle name

#### Scenario: Compound family names are reported, not silently split

- **WHEN** a name begins with a compound family name
- **THEN** the function applies its documented rule and reports that the split is uncertain, so the
  user can correct it

#### Scenario: A single token is not invented into three parts

- **WHEN** a name of one token is split
- **THEN** the given name holds it, the family and middle parts are empty, and the result says the
  name had too few parts to split

#### Scenario: Diacritics and case are preserved exactly

- **WHEN** a name with diacritics and mixed case is split and recomposed
- **THEN** the recomposed name is identical to the input, character for character

#### Scenario: Sorting by given name is possible

- **WHEN** a column of names is split and sorted by the given-name part under vi-VN collation
- **THEN** the order follows Vietnamese alphabetical order on the given name, which is how
  Vietnamese rosters are conventionally ordered

### Requirement: Lunar conversion is astronomical, bounded and timezone-explicit

A function SHALL convert a Gregorian date to the Vietnamese lunar date and back, computed from the
documented astronomical algorithm rather than a lookup table, using the timezone Vietnamese lunar
dates are reckoned in. It SHALL report leap months. Its valid range SHALL be documented, and a date
outside it SHALL return an error naming the range.

#### Scenario: A known date converts both ways

- **WHEN** a date whose lunar equivalent is published is converted, and the result converted back
- **THEN** the lunar date matches the published value and the round trip returns the original date

#### Scenario: Leap months are identified

- **WHEN** a date falling in a lunar leap month is converted
- **THEN** the result marks the month as a leap month, distinctly from the ordinary month of the
  same number

#### Scenario: The timezone is fixed, not the machine's

- **WHEN** the same date is converted on machines set to different timezones
- **THEN** both give the same lunar date, because the conversion uses the documented reckoning
  timezone

#### Scenario: Out-of-range dates are refused

- **WHEN** a date outside the documented valid range is converted
- **THEN** the function returns an error naming the range rather than an extrapolated result

#### Scenario: Reference data is cited

- **WHEN** the conversion's tests are reviewed
- **THEN** the expected lunar dates come from a cited published source covering several decades,
  including leap-month years

### Requirement: Extension functions obey every library rule

Each Vietnamese-specific function SHALL be declared with its arity, argument shapes, volatility and
translated help like any other function, SHALL be pure and non-panicking, SHALL lift over arrays
where its arguments are scalar, and SHALL report an unsupported case rather than guessing.

#### Scenario: Help is available in both languages

- **WHEN** a Vietnamese-specific function's help is requested
- **THEN** its description and per-argument help are shown, translated when the interface language
  is Vietnamese

#### Scenario: Array lifting works

- **WHEN** the number-to-words function is given a range of numbers
- **THEN** the result is an array of readings in the same shape

#### Scenario: The hostile-input sweep covers them

- **WHEN** the hostile-argument sweep runs over the catalogue
- **THEN** these functions are included, and none panics on extreme numbers, empty text,
  one-megabyte text or dense combining marks

#### Scenario: Purity is enforced

- **WHEN** the purity harness runs
- **THEN** none of these functions reads the clock, the filesystem or the network, and the lunar
  function takes its date from its argument rather than from the system clock
