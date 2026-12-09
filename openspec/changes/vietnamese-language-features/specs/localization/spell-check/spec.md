# Spec Delta

## Purpose

Flags Vietnamese words in cells that are not in a dictionary, so a typo in a report is caught
before it is printed — while never changing what the user typed without being asked.

## ADDED Requirements

### Requirement: The dictionary is a recorded asset with stated provenance

Spell checking SHALL use a Vietnamese word list shipped as a project asset, with its source,
licence and version recorded in the attribution file. A dictionary whose provenance is not recorded
SHALL fail the provenance check.

#### Scenario: Provenance is recorded

- **WHEN** the provenance check runs
- **THEN** the dictionary asset is listed with its source, licence and version

#### Scenario: Its coverage is documented honestly

- **WHEN** the documentation is read
- **THEN** it states what the word list covers and what it does not — proper nouns, place names,
  loanwords, technical terms — so an unflagged or flagged word is not mistaken for a verdict on
  correctness

#### Scenario: A missing dictionary disables the feature visibly

- **WHEN** the dictionary cannot be loaded
- **THEN** spell checking reports itself as unavailable rather than silently flagging nothing

### Requirement: Checking marks text without changing the cell

A suspected word SHALL be marked in the interface without altering the cell's value, its format or
its formula, and without adding an undo step. The mark SHALL NOT be stored in the workbook.

#### Scenario: The cell is untouched

- **WHEN** a cell containing a suspected word is checked
- **THEN** its value, format and formula are unchanged and no undo step was added

#### Scenario: A saved workbook carries no marks

- **WHEN** a workbook with flagged words is saved and inspected
- **THEN** it contains no spell-check marks

#### Scenario: The mark is not colour alone

- **WHEN** a suspected word is marked
- **THEN** the mark uses an underline or another shape in addition to colour, and the cell's
  suspected words are reported to assistive technology

### Requirement: Only Vietnamese text in text cells is checked

Checking SHALL apply to cells whose content is text, SHALL skip formulas, numbers, dates and
errors, and SHALL skip text the user has marked as not to be checked. Words shorter than a
documented length and tokens that are not words — codes, identifiers, numbers with letters —
SHALL be skipped.

#### Scenario: Formula cells are skipped

- **WHEN** a sheet of formulas is checked
- **THEN** no formula text is flagged

#### Scenario: Codes are not flagged as misspellings

- **WHEN** a column holds product codes mixing letters and digits
- **THEN** none is flagged

#### Scenario: A range can be excluded

- **WHEN** the user marks a range as not to be checked
- **THEN** checking skips it, and that exclusion is stored in the workbook

### Requirement: Suggestions are offered and applied only on request

For a suspected word, the checker SHALL offer ranked suggestions based on documented edit-distance
and diacritic-difference rules. A suggestion SHALL be applied only when the user chooses it, as one
undoable command, and applying it SHALL NOT change anything else in the cell.

#### Scenario: Diacritic typos rank first

- **WHEN** a word is written with a wrong tone mark on an otherwise correct Vietnamese word
- **THEN** the correctly accented word ranks above suggestions that differ by a letter

#### Scenario: Nothing changes until the user picks

- **WHEN** suggestions are shown and the user dismisses them
- **THEN** the cell is unchanged

#### Scenario: Applying one is a single undo step

- **WHEN** the user applies a suggestion
- **THEN** the replacement happens as one undoable command affecting only that word in that cell

#### Scenario: Replace-all across a sheet is reported

- **WHEN** the user applies one correction everywhere it occurs
- **THEN** the result reports how many cells changed, and one undo reverts all of them

### Requirement: A custom dictionary belongs to the workbook or the user

The user SHALL be able to add a word so it is no longer flagged, choosing whether the addition is
stored in the workbook or in their own preferences. Words added to the workbook SHALL travel with
the file; words added to preferences SHALL NOT.

#### Scenario: A workbook word travels with the file

- **WHEN** a term is added to the workbook's dictionary and the file is sent to a colleague
- **THEN** it is not flagged when they open it

#### Scenario: A personal word stays local

- **WHEN** a term is added to the user's own dictionary
- **THEN** a saved workbook does not contain it

#### Scenario: Added words are listable and removable

- **WHEN** the user opens the dictionary list
- **THEN** both sets are shown separately and a word can be removed from either

### Requirement: Checking is off by default, explicit, and bounded

Spell checking SHALL be off until the user turns it on or runs it, SHALL be scoped to a selection,
a sheet or the workbook, SHALL run without blocking the interface beyond the documented
responsiveness threshold, and SHALL be interruptible with partial results reported.

#### Scenario: A new workbook does not check

- **WHEN** a new workbook is opened
- **THEN** no cell is flagged until checking is turned on or run

#### Scenario: A large sheet stays responsive

- **WHEN** checking runs over a sheet with a hundred thousand text cells
- **THEN** the interface remains responsive, progress is shown, and the run can be interrupted

#### Scenario: Interruption reports what was covered

- **WHEN** a run is interrupted
- **THEN** the result states which range was checked and that the rest was not

### Requirement: Checking is available headless and reports results as data

A command SHALL check a scope and return the suspected words with their cells and suggestions,
without an interface, so a script or an agent can report on a workbook's text.

#### Scenario: Automation receives the findings

- **WHEN** an automation client checks a sheet
- **THEN** it receives each suspected word with its cell reference and ranked suggestions

#### Scenario: Automation never auto-corrects

- **WHEN** an automation client checks a workbook without asking for corrections
- **THEN** no cell is changed

#### Scenario: Bulk correction from automation is explicit

- **WHEN** an automation client asks to apply a specific correction
- **THEN** it is applied as one undoable command and the result reports every cell changed
