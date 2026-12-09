# localization/text-services Specification

## Purpose

Makes text behave correctly for Vietnamese: the same word compares equal however its tone marks
were typed, sorts in Vietnamese alphabetical order, and can be found with or without diacritics
when the user asks for that.

## Requirements

### Requirement: Text is normalized on entry

Text entering a workbook — typed, pasted, or imported — SHALL be normalized to one documented
Unicode normal form before it is stored, so a word typed with a precomposed character and the
same word typed with a combining mark are stored identically and compare equal.

#### Scenario: Two encodings of the same word unify

- **WHEN** a Vietnamese word is typed once with precomposed vowel-plus-tone characters and once
  with a base vowel followed by a combining tone mark
- **THEN** both cells hold identical stored text and compare equal

#### Scenario: Normalization does not alter other scripts

- **WHEN** text in a script unaffected by the chosen normal form is entered
- **THEN** its bytes are unchanged

#### Scenario: Length reflects the stored form

- **WHEN** a character-count function is applied to a normalized Vietnamese word
- **THEN** the count is of the stored form's characters, and the same word typed either way gives
  the same count

### Requirement: Case folding covers Vietnamese letters

Case conversion and case-insensitive comparison SHALL handle every Vietnamese letter, including
the vowels carrying diacritics and the letter D with stroke, and SHALL NOT alter a tone mark when
changing case.

#### Scenario: Uppercasing keeps tone marks

- **WHEN** a Vietnamese word with tone marks is converted to upper case
- **THEN** each letter is uppercased and every tone mark is preserved in place

#### Scenario: D with stroke folds to its own pair

- **WHEN** the letter D with stroke is compared case-insensitively with its upper-case form
- **THEN** they are equal, and neither is equal to plain D

### Requirement: Collation orders the Vietnamese alphabet

Ordering text under vi-VN SHALL follow Vietnamese alphabetical order: the letters with
diacritics sort after their base letter rather than being treated as the base letter, D with
stroke sorts after D, and tone marks order within a letter in the conventional Vietnamese
sequence.

#### Scenario: Diacritic letters follow their base

- **WHEN** words beginning with A, A-with-breve and A-with-circumflex are sorted under vi-VN
- **THEN** they order with plain A first, then A-with-breve, then A-with-circumflex

#### Scenario: D with stroke follows D

- **WHEN** words beginning with D and with D-with-stroke are sorted under vi-VN
- **THEN** every D word precedes every D-with-stroke word

#### Scenario: Tone marks order within a letter

- **WHEN** words differing only by the tone mark on the same vowel are sorted under vi-VN
- **THEN** they order in the conventional Vietnamese tone sequence, deterministically

### Requirement: Collation follows the active locale and is reported

Sorting and ordered comparison SHALL use the active data locale's collation, and a sort result
SHALL record which locale's collation produced it. Sorting the same data under a different
locale MAY give a different order, and this SHALL be documented rather than treated as a defect.

#### Scenario: Sort records its collation

- **WHEN** a range is sorted
- **THEN** the result reports the locale whose collation was used

#### Scenario: Same data, different locale, different order

- **WHEN** a column of Vietnamese names is sorted under vi-VN and then under a locale with no
  Vietnamese rules
- **THEN** the two orders may differ, and each is stable and reproducible under its own locale

### Requirement: Diacritic-insensitive matching is opt-in

Text matching SHALL be diacritic-sensitive by default, so two distinct Vietnamese words are not
treated as the same. A search or lookup MAY be asked to ignore diacritics, and that choice SHALL
be explicit at the call site and visible in the interface.

#### Scenario: Default matching distinguishes words

- **WHEN** a search for a Vietnamese word without diacritics runs with the default setting
- **THEN** cells holding the diacritic-bearing word do not match

#### Scenario: Opt-in matching finds both

- **WHEN** the user enables ignore-diacritics in the find interface and searches the same term
- **THEN** cells holding the word with and without diacritics both match, and the interface shows
  that the option is on

#### Scenario: Formula lookups are unaffected by the interface option

- **WHEN** the find interface has ignore-diacritics enabled and a lookup function is evaluated
- **THEN** the lookup is diacritic-sensitive, because the option is a property of the search
  call, not a global mode

### Requirement: Text services never panic on hostile input

The normalization, folding, collation and matching paths SHALL return a result or an error for
any byte sequence or string, including unpaired surrogates in imported data, very long strings,
and dense combining-mark sequences.

#### Scenario: Dense combining marks are handled

- **WHEN** a cell holds a base character followed by thousands of combining marks and is sorted
  and searched
- **THEN** the operations complete or return an error, and none panics

#### Scenario: Invalid imported bytes are rejected at the boundary

- **WHEN** imported data contains bytes that are not valid text in its declared encoding
- **THEN** the import reports a warning naming the location and substitutes a replacement
  character rather than storing invalid text
