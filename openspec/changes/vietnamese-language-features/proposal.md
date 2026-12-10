# Proposal

## Why

Everything specified so far makes VietCell *correct* for Vietnamese — it sorts, normalizes, formats
and encodes Vietnamese text properly. None of it makes VietCell *useful in a way Excel is not*. The
three things a Vietnamese accountant, teacher or clerk does by hand every week, because no
spreadsheet does them, are: write an amount out in words on an invoice, split a full name into its
parts for a roster, and convert between the solar and lunar calendars for holidays and anniversaries.
Spell-checking Vietnamese in a cell is the fourth.

These are the project's distinctive contribution. They are also the part most at risk of being
specified loosely, because each one hides real linguistic complexity: Vietnamese number-to-words has
irregular forms, Vietnamese names have no fixed field count, and the lunar calendar needs an
astronomical computation with a timezone, not a lookup table.

## What Changes

- Introduce **Vietnamese worksheet functions** in their own namespace: reading a number out in
  Vietnamese words with the forms Vietnamese actually uses, splitting and recomposing a Vietnamese
  personal name, and converting between the Gregorian calendar and the Vietnamese lunar calendar.
- Define how these functions sit alongside the interchange-named library: a distinct prefix, a
  declared behaviour when the workbook is opened in another application, and no collision with any
  published function name.
- Introduce **Vietnamese spell checking** inside cells: a dictionary with its provenance recorded,
  marking that does not alter the cell, suggestions, a per-workbook custom dictionary, and the
  ability to turn it off.
- Define the **accuracy obligation** for all of the above: each function states what it is correct
  for and what it refuses, with cited reference data rather than our own output as the expectation.

## Capabilities

### New Capabilities
- `calc/vietnamese-functions`: the Vietnamese-specific worksheet functions — number to words, name
  parsing, lunar calendar conversion — their namespace, their arguments, their documented limits,
  and their behaviour in a workbook opened elsewhere.
- `localization/spell-check`: checking Vietnamese text in cells — the dictionary and its
  provenance, how a suspected word is marked without changing the cell, suggestions, the custom
  dictionary, and the off switch.

### Modified Capabilities
<!-- None. `calc/function-registry` already governs how a function is declared, how its arguments
     are shaped and how an incomplete one must report itself; these functions are declared through
     that contract rather than changing it. -->

## Impact

- Adds a Vietnamese-function module to `crates/functions` and a spell-check module to a new
  `crates/spell` at layer 1, plus a dictionary asset whose provenance goes in `ATTRIBUTION.md`.
- Introduces the project's first functions that are **not** in any published function list, so the
  coverage report must count them separately from parity functions, and the file formats must
  record what happens to them on round trip.
- The lunar-calendar conversion is the first calculation in the product that depends on an
  astronomical algorithm and a fixed timezone; it sets the precedent for how such a thing is
  bounded and cited.
- Depends on `function-library` for the registry contract, `locale-and-number-formats` for text
  services and locale data, and `foundation-core-and-command-model` for date serials.

## Out of scope

- Generating Vietnamese text with a language model — writing a formula from a sentence, explaining
  a formula, translating a range. That is `ai-assistant`, which has a different correctness
  standard: these functions must be deterministic and exactly right, an assistant must be
  presented as a suggestion.
- Grammar checking, style checking, or diacritic restoration on unaccented input. The spell check
  here flags words not in a dictionary; it does not rewrite the user's text.
- Vietnamese administrative data — province and ward lists, tax or insurance rules. Those change by
  decree and belong in data a user supplies, not in the application.
- Other calendars (Khmer, Chinese variants). The implementation may share code, but only the
  Vietnamese lunar calendar is specified and tested here.
