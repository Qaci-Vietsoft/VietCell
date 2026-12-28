## MODIFIED Requirements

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

#### Scenario: Replace leaves words with other diacritics alone by default

- **WHEN** cells hold `Má`, `Mà` and `Ma`, and a replace of `Ma` with `Bo` runs without the
  ignore-diacritics option being turned on
- **THEN** only the cell holding `Ma` changes, the result reports one replacement, and `Má` and
  `Mà` are unchanged

#### Scenario: A command call that omits the option is diacritic-sensitive

- **WHEN** find, find-all or replace is run from a script, the command line or the automation
  gateway without stating the ignore-diacritics option
- **THEN** it matches diacritic-sensitively, exactly as if the option had been given as off
