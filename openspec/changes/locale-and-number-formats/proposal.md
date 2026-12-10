# Proposal

## Why

A spreadsheet is unusable in Vietnam if `1.234.567,89 ₫` has to be typed as `1234567.89` and
read back as `1,234,567.89`. Number formats, separators, date order and sorting are not polish:
they are how a Vietnamese user enters and reads every value. They also have to be exactly right
for interchange, because a number format is stored as a code string inside the file and the same
workbook must display sensibly for a colleague in another locale.

## Why now

`foundation-core-and-command-model` specifies that typed entry and coercion take the active
locale as input, and that a number's displayed form comes from its number format. It
deliberately left both undefined. Nothing above layer 0 can display a value until this change
fills that hole, so it blocks the model, the function library and every interface change.

## What Changes

- Introduce the **number-format code language**: up to four sections selected by sign and text,
  digit and literal placeholders, thousands grouping, scaling, dates and times, elapsed time,
  fractions, scientific notation, repeat-and-fill, colours and comparison conditions.
- Define the **General format**, the fallback used when no format is set, including how it
  chooses between decimal and scientific notation and how it fits a value to the column width.
- Define **locale data**: decimal and grouping separators, the grouping pattern, the list and
  function argument separator, currency symbol and placement, date and time order and
  separators, month and day names, and the first day of the week — with vi-VN values specified.
- Define **text services on Vietnamese text**: Unicode normalization on input, case folding over
  Vietnamese letters, collation that orders the Vietnamese alphabet correctly, and
  diacritic-insensitive matching as an explicitly opt-in behaviour for search.
- Define the **built-in format catalogue** a user picks from, with a Vietnamese đồng currency and
  accounting format, and day-month-year date formats, present in the catalogue from the start.

## Capabilities

### New Capabilities
- `localization/number-format-codes`: the format-code language, its sections and placeholders,
  the General format, and how a value plus a code produces display text.
- `localization/locale-data`: the per-locale conventions — separators, currency, date and time
  patterns, names, first day of week — their vi-VN values, and how a locale is selected and
  stored in a workbook.
- `localization/text-services`: normalization, case folding, collation and diacritic-insensitive
  matching for Vietnamese and for the other scripts VietCell carries text in.

### Modified Capabilities
<!-- None. `core/value-model` already states its locale-dependent behaviour (coercion using
     locale numeric conventions, locale collation, typed entry in locale order); this change
     supplies the locale data that behaviour reads, and alters none of its requirements. -->

## Impact

- Creates `crates/numfmt` (layer 0) and extends `crates/i18n` with locale data; both are
  dependencies of the model, the function library and every interface crate.
- Defines the display path every later change calls, so the format-code parser's output shape is
  **BREAKING** to change after the model and interface land.
- Adds a locale setting to the workbook and to the session, which the file formats must persist.

## Out of scope

- The `TEXT`, `VALUE`, `DOLLAR` and date functions that expose formatting to formulas — they
  live in `function-library` and call this capability.
- The format painter, the cell-format dialog and the format gallery — `ui-shell-and-accessibility`.
- Legacy Vietnamese character encodings in files (VNI, TCVN3, Windows-1258) —
  `file-formats-print-and-export` owns decoding; this change owns the text once it is Unicode.
- Translating the interface — `localization/translation-system` in
  `foundation-core-and-command-model`. Locale and interface language are independent by that
  change's requirement.
