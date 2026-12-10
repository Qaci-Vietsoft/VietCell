# localization/translation-system Specification

## Purpose

Makes every piece of text VietCell shows a person translatable through one mechanism, with
Vietnamese shipping as a first-class language from the first release, so no feature has to be
retrofitted for language later.

## Requirements

### Requirement: All user-facing text goes through the translation system

Every string VietCell presents to a person — labels, menus, dialogs, status text, warnings and
error explanations — SHALL be looked up through the translation system. Strings that are part of
an interchange contract, such as function names, error value text and address notation, SHALL
NOT be translated.

#### Scenario: A new label is translatable

- **WHEN** a change adds a user-facing label
- **THEN** that label is declared through the translation system and appears in the catalogue of
  translatable strings

#### Scenario: A hard-coded label is caught

- **WHEN** a change presents a literal string to the user without going through the translation
  system
- **THEN** the repository check for untranslated strings fails and names the string and its
  location

#### Scenario: Interchange text is excluded

- **WHEN** a function name or an error value text is displayed
- **THEN** it is not looked up for translation and reads identically in every language

### Requirement: English strings are the translation keys

The source text SHALL be English, and that English text SHALL be the key under which
translations are stored. A change SHALL add English text only; translated catalogues are
supplied separately so that translation work never blocks a feature.

#### Scenario: Feature change adds English only

- **WHEN** a feature change adds three new user-facing strings
- **THEN** the change contains their English text and no translated catalogue edits

#### Scenario: Renaming English text is a key change

- **WHEN** the English text of an existing string is changed
- **THEN** the change reports that its translations are now missing, so they can be re-supplied

### Requirement: Vietnamese is a shipping locale

Vietnamese (vi-VN) SHALL be a supported interface language in every release, selectable by the
user and detected from the operating system when it is the system language. Vietnamese text
SHALL render with its full diacritics in every interface surface, including cells, the formula
bar, dialogs and the window title.

#### Scenario: Vietnamese is selectable

- **WHEN** the user opens the language setting
- **THEN** Vietnamese is listed and selecting it switches the interface without a restart

#### Scenario: Vietnamese is detected from the system

- **WHEN** VietCell starts on a system whose language is Vietnamese and the user has not chosen a
  language
- **THEN** the interface starts in Vietnamese

#### Scenario: Diacritics render correctly

- **WHEN** Vietnamese text using stacked tone marks is shown in a cell, in the formula bar and in
  a dialog
- **THEN** each mark renders in place with no clipping and no substituted glyph

### Requirement: A missing translation falls back to English

When a string has no translation in the active language, VietCell SHALL display the English
source text. A missing translation SHALL NOT produce an empty label, a key, a placeholder or a
failure, and SHALL NOT block a release.

#### Scenario: Untranslated string shows English

- **WHEN** the active language is Vietnamese and a string has no Vietnamese translation
- **THEN** the English text is shown in its place

#### Scenario: Coverage is reportable

- **WHEN** a maintainer asks for translation coverage
- **THEN** a report lists, per language, how many strings are translated and which are missing

### Requirement: Placeholders are ordered by the translation

A translatable string with substituted values SHALL identify each value by name, so a
translation can place them in a different order than English without changing code. A
translation that omits or misnames a placeholder SHALL be reported rather than shown broken.

#### Scenario: Vietnamese reorders the values

- **WHEN** an English message names a count and then a sheet, and the Vietnamese translation
  needs the sheet first
- **THEN** the Vietnamese message places them in its own order using the same named values

#### Scenario: Bad placeholder is reported

- **WHEN** a translation references a placeholder the source string does not define
- **THEN** the translation check fails naming the string and the placeholder, and the interface
  falls back to English for it

### Requirement: Layout survives longer translations

Interface layout SHALL accommodate translated text that is longer than the English source,
wrapping or eliding rather than overlapping or truncating silently. Vietnamese labels are often
longer than English ones, so this SHALL be verified for Vietnamese, not only for English.

#### Scenario: Longer Vietnamese label fits

- **WHEN** a Vietnamese label is substantially longer than its English source
- **THEN** its control grows, wraps or elides with its full text available to the user, and does
  not overlap a neighbouring control

#### Scenario: Elided text stays reachable

- **WHEN** a label is elided for width
- **THEN** its full text is available through a tooltip and to assistive technology

### Requirement: Language choice is separate from data locale

The interface language and the data locale SHALL be settable independently. Changing the
interface language SHALL NOT change how numbers, dates or currency are parsed or displayed, and
changing the data locale SHALL NOT change the interface language.

#### Scenario: Vietnamese interface with another data locale

- **WHEN** the user sets the interface to Vietnamese and keeps a non-Vietnamese data locale
- **THEN** menus are Vietnamese while number and date entry follow the chosen data locale

#### Scenario: Data locale change leaves the interface alone

- **WHEN** the user switches the data locale to vi-VN
- **THEN** the interface language is unchanged
