## MODIFIED Requirements

### Requirement: Text is normalized on entry

Text entering a workbook — typed, pasted, or imported — SHALL be normalized to Unicode
Normalization Form C (NFC) before it is stored, so a word typed with a precomposed character and the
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

#### Scenario: Pasted and imported text is normalized

- **WHEN** text holding a Vietnamese word in decomposed form (base vowel followed by combining tone
  marks) is pasted into a cell, or arrives in a cell from an opened CSV, XLSX or ODS file
- **THEN** the cell holds the word in NFC, it compares equal to the same word typed precomposed, and
  saving the workbook writes the NFC form

#### Scenario: Text inside a typed formula is normalized

- **WHEN** a formula typed into a cell contains a string literal with a decomposed Vietnamese word
- **THEN** the stored formula holds that literal in NFC, so the formula's result compares equal to the
  precomposed word

