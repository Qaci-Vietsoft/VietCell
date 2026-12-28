## MODIFIED Requirements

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

#### Scenario: A time without a date is shown

- **WHEN** the values 0,5, 0,999 and a typed `12:30` are shown with `hh:mm`, `hh:mm:ss` and
  `h:mm AM/PM` under vi-VN in the 1900 date system
- **THEN** they show `12:00`, `23:58`, `12:30`, `12:00:00` and `12:00` followed by the locale's
  afternoon designator (`12:00 CH` under vi-VN) as the codes require, never an empty cell

#### Scenario: Day zero with a date code

- **WHEN** the value 0,25 is shown with `dd/mm/yyyy hh:mm` in the 1900 date system
- **THEN** it shows `00/01/1900 06:00`
