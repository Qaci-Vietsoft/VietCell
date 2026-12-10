# core/value-model Specification

## Purpose

Defines what a cell can hold, how the kinds convert into one another, how errors travel through
a calculation, and how dates and times are stored as numbers, so every formula, file format and
automation call agrees on the meaning of a value.

## Requirements

### Requirement: Cell value kinds

A cell value SHALL be exactly one of: blank, number, text, logical, or error. There SHALL be no
separate date kind: a date or time is a number carrying a date number format, so arithmetic on
dates needs no special case.

#### Scenario: Blank is distinct from empty text

- **WHEN** one cell is empty and another holds the empty string
- **THEN** the first is blank and the second is text, and a test for blankness distinguishes them

#### Scenario: A date is a number

- **WHEN** a cell holds a date
- **THEN** its value is a number and its displayed form comes from its number format

### Requirement: Numbers are IEEE-754 doubles with a stated precision limit

Numbers SHALL be stored as 64-bit binary floating point. VietCell SHALL document that this
limits significant decimal digits, and SHALL round displayed results rather than claim exact
decimal arithmetic.

#### Scenario: Precision beyond the limit is not invented

- **WHEN** a number with more significant decimal digits than a double can hold is entered
- **THEN** the stored value is the nearest representable double, and the user is not shown digits
  the stored value does not carry

#### Scenario: Division producing a non-terminating decimal

- **WHEN** the formula for one divided by three is evaluated
- **THEN** the result is the nearest double to one third and displays rounded to the cell format

### Requirement: Error value set

The error kind SHALL have exactly these members: division by zero, wrong value type, broken
reference, unknown name, invalid number, value not available, empty intersection, blocked
spill, uncomputable formula, and data still loading. Each SHALL have one stable textual form,
used identically in formulas, in files and in automation results.

#### Scenario: Error text round-trips

- **WHEN** an error value is written to a file and read back
- **THEN** it is the same error, identified by the same text

#### Scenario: Unknown error text is rejected on import

- **WHEN** a file declares a cell error whose text is not in the set
- **THEN** the import reports a warning naming the cell and stores the wrong-value-type error
  rather than inventing a new error kind

### Requirement: Error names are not translated

Error values SHALL display with their documented interchange text in every locale, including
vi-VN, because that text is part of the file and formula interchange contract. An explanation of
the error MAY be translated; the value text itself SHALL NOT be.

#### Scenario: Vietnamese interface shows the untranslated error

- **WHEN** the interface language is Vietnamese and a cell divides by zero
- **THEN** the cell displays the interchange text for division by zero, untranslated

#### Scenario: Explanation is translated

- **WHEN** the user asks why that cell shows an error and the interface language is Vietnamese
- **THEN** the explanation is in Vietnamese while the quoted error text is unchanged

### Requirement: Errors propagate through calculation

An error SHALL propagate through any operation that reads it, unless the operation is documented
to inspect errors. When several arguments are errors, the result SHALL be the error of the first
such argument in evaluation order, so results are deterministic.

#### Scenario: Arithmetic on an error yields that error

- **WHEN** a cell holding a broken-reference error is added to the number 1
- **THEN** the result is the broken-reference error

#### Scenario: First error wins

- **WHEN** an operation receives a wrong-value-type error in its first argument and a
  division-by-zero error in its second
- **THEN** the result is the wrong-value-type error

#### Scenario: An error-inspecting operation does not propagate

- **WHEN** an operation documented to test for errors receives an error argument
- **THEN** it returns its own result rather than propagating the error

### Requirement: Coercion to number

When an operation requires a number, a logical SHALL coerce with true as 1 and false as 0; text
that parses as a number in the active locale SHALL coerce to that number; blank SHALL coerce to
0; and text that does not parse SHALL yield the wrong-value-type error.

#### Scenario: Vietnamese decimal text coerces

- **WHEN** the active locale is vi-VN and text written with a dot thousands separator and a comma
  decimal separator is used where a number is required
- **THEN** it coerces to the number that Vietnamese convention writes that way

#### Scenario: Non-numeric text fails

- **WHEN** the Vietnamese text for a greeting is used where a number is required
- **THEN** the result is the wrong-value-type error

#### Scenario: Blank counts as zero in arithmetic

- **WHEN** a blank cell is added to the number 5
- **THEN** the result is 5

### Requirement: Coercion to text

When an operation requires text, a number SHALL coerce using its general numeric form rather
than its displayed number format, a logical SHALL coerce to its interchange literal, and blank
SHALL coerce to the empty string. The logical literals SHALL NOT be translated when used as
text, so a formula result does not change meaning with the interface language.

#### Scenario: Number coerces without its cell format

- **WHEN** a cell displaying an amount under a Vietnamese currency format is joined to text
- **THEN** the joined text contains the number general form, without the currency symbol or
  grouping the cell displays

#### Scenario: Logical coerces to an untranslated literal

- **WHEN** a logical true is used where text is required and the interface language is Vietnamese
- **THEN** the text is the untranslated interchange literal for true

### Requirement: Comparison and ordering across kinds

Comparing values of different kinds SHALL order them blank-equivalent, then numbers, then text,
then logicals, so sorting and lookup are total and deterministic. Text comparison SHALL be
case-insensitive for equality and SHALL use the active locale collation for ordering.

#### Scenario: Number sorts before text

- **WHEN** the number 10 and the text for the digit 2 are compared
- **THEN** the number sorts before the text

#### Scenario: Case-insensitive equality

- **WHEN** a Vietnamese place name is compared for equality with the same name in lower case
- **THEN** they are equal

#### Scenario: Vietnamese ordering uses locale collation

- **WHEN** the place names Da Nang, Can Tho and Dak Lak, written with their Vietnamese
  diacritics, are ordered under vi-VN collation
- **THEN** Can Tho comes first and the two names beginning with the Vietnamese letter D-with-stroke
  follow it, that letter ordering after plain D as Vietnamese alphabetical order requires

### Requirement: Date and time serials under two epochs

A workbook SHALL record which date system it uses: the 1900 system, where serial 1 is
1900-01-01, or the 1904 system, where serial 0 is 1904-01-01. A time SHALL be the fractional
part of the serial. Conversion both ways SHALL use calendar arithmetic from a date library, not
hand-rolled month or leap-year tables.

#### Scenario: Known serial converts under the 1900 system

- **WHEN** serial 45,000 is converted to a date in a workbook using the 1900 system
- **THEN** the result is 2023-03-15

#### Scenario: The same serial differs under the 1904 system

- **WHEN** serial 45,000 is converted in a workbook using the 1904 system
- **THEN** the result is a date four years and one day later than under the 1900 system

#### Scenario: Fractional part is the time of day

- **WHEN** a serial whose fractional part is one half is converted
- **THEN** the time is noon

### Requirement: The 1900 leap-year discrepancy is reproduced deliberately

For interchange, the 1900 date system SHALL treat serial 60 as the date 1900-02-29, which did
not exist, because the published file formats require it. VietCell SHALL document this as an
interchange compatibility rule rather than a calendar fact, and SHALL NOT let it affect the 1904
system.

#### Scenario: Serial 60 is accepted for interchange

- **WHEN** a file written by another application stores serial 60 and it is read in the 1900
  system
- **THEN** the value round-trips unchanged rather than being rejected or shifted

#### Scenario: Dates after the discrepancy align

- **WHEN** serial 61 is converted in the 1900 system
- **THEN** the result is 1900-03-01

### Requirement: Typed entry resolves what the user meant

When a user types into a cell, VietCell SHALL decide the resulting value kind from the text
using the active locale: a leading equals sign starts a formula, text matching a locale date or
time pattern becomes a serial with a matching number format, text matching a locale number
becomes a number, the logical literals become logicals, and anything else stays text.

#### Scenario: Vietnamese date order is recognized

- **WHEN** the active locale is vi-VN and the user types the last day of 2026 in day-month-year
  order with slashes
- **THEN** the cell holds the matching serial with a day-month-year number format

#### Scenario: Ambiguous date is read in locale order

- **WHEN** the active locale is vi-VN and the user types a date whose first two components are
  both valid as a day and as a month
- **THEN** the first component is read as the day, following Vietnamese convention

#### Scenario: Leading apostrophe forces text

- **WHEN** the user types an apostrophe followed by a Vietnamese phone number with a leading zero
- **THEN** the cell holds that number as text with its leading zero intact, and the apostrophe is
  not part of the value
