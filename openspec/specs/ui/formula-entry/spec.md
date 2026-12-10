# ui/formula-entry Specification

## Purpose

Where a user writes a formula — in the cell or in the formula bar — with the help that makes it
possible: coloured references, click-to-insert, function suggestions, and an error marked exactly
where it is.

## Requirements

### Requirement: A cell is editable in place and in the formula bar, consistently

Editing SHALL be possible in the cell and in the formula bar, with the same content, the same
caret behaviour and the same commit and cancel semantics. Committing SHALL run the cell-entry
command; cancelling SHALL leave the cell unchanged.

#### Scenario: The two editors agree

- **WHEN** editing is started in the cell, text is typed, and focus moves to the formula bar
- **THEN** the formula bar shows the same in-progress text with the caret preserved

#### Scenario: Cancelling restores the previous content

- **WHEN** a cell's content is edited and the cancel key is pressed
- **THEN** the cell holds its previous content and no undo step was added

#### Scenario: Committing runs the command

- **WHEN** editing is committed
- **THEN** the cell-entry command runs and its outcome, including a parse failure, is reported

### Requirement: The formula bar grows and then scrolls

The formula bar SHALL grow with its content up to a documented number of lines and SHALL scroll
beyond that, keeping the caret visible. One line SHALL be at least the height the interface font's
row requires, so a counted line always fits.

#### Scenario: Multi-line formula expands the bar

- **WHEN** a formula containing line breaks is edited
- **THEN** the bar grows up to the documented maximum and then scrolls with the caret in view

#### Scenario: Line height accommodates the font

- **WHEN** the interface font's row is taller than the nominal line height
- **THEN** the bar's line height is increased so no line is clipped

#### Scenario: Vietnamese text is not clipped

- **WHEN** Vietnamese text with stacked tone marks is edited in the bar
- **THEN** every mark is fully visible

### Requirement: References in the edited formula are coloured and outlined

While a formula is being edited, each distinct reference SHALL be given a colour from a documented
sequence, and the referenced range SHALL be outlined on the sheet in the same colour. The colours
SHALL come from theme tokens and SHALL remain distinguishable without colour perception.

#### Scenario: Reference and range share a colour

- **WHEN** a formula with three references is edited
- **THEN** each reference's text and its outlined range share a colour from the sequence

#### Scenario: Outlines are distinguishable without colour

- **WHEN** several reference outlines are shown
- **THEN** they are also distinguished by a second channel, such as line pattern, so colour is not
  the only signal

#### Scenario: Colours follow the theme

- **WHEN** the theme changes
- **THEN** the reference colours change with it and still meet the contrast requirement on the
  sheet

### Requirement: Clicking or selecting on the sheet inserts a reference

While editing at a position where a reference is valid, selecting a cell or range on the sheet
SHALL insert its reference at the caret, and dragging SHALL update the inserted reference live. A
keyboard mode SHALL do the same without the pointer.

#### Scenario: Click inserts a reference

- **WHEN** a cell is clicked while the caret is after an operator
- **THEN** that cell's reference is inserted at the caret

#### Scenario: Keyboard pointing works

- **WHEN** the keyboard pointing mode is entered and the arrow keys are used
- **THEN** the reference updates as the pointed cell moves, and committing accepts it

#### Scenario: Pointing is refused where a reference is invalid

- **WHEN** the caret is inside a text literal
- **THEN** clicking a cell does not insert a reference

#### Scenario: Anchor cycling is available

- **WHEN** the anchor-cycling binding is used with the caret in a reference
- **THEN** the reference cycles through the four anchoring combinations

### Requirement: Function autocomplete suggests and explains

Typing a function name's prefix SHALL offer matching functions with their translated descriptions,
selectable by keyboard. Once a call is open, an argument hint SHALL show the function's arguments
with the current one emphasized, using the active locale's argument separator.

#### Scenario: Prefix offers matches

- **WHEN** a user types an equals sign and two letters
- **THEN** functions whose names begin with those letters are offered, with Vietnamese
  descriptions under a Vietnamese interface

#### Scenario: Argument hint tracks the caret

- **WHEN** the caret moves between arguments of an open call
- **THEN** the hint emphasizes the argument the caret is in

#### Scenario: The hint shows the locale separator

- **WHEN** the data locale is vi-VN
- **THEN** the argument hint separates arguments with a semicolon

#### Scenario: Autocomplete never changes the text without intent

- **WHEN** a suggestion is offered and the user continues typing or dismisses it
- **THEN** the typed text is unchanged and nothing is inserted

### Requirement: Names and table columns are offered where they are valid

Autocomplete SHALL offer defined names and, inside a structured reference, the table's column
names, including Vietnamese names with spaces, inserting the correct bracketing automatically.

#### Scenario: Vietnamese column name completes with brackets

- **WHEN** a structured reference is opened and a Vietnamese column label's prefix is typed
- **THEN** the column is offered and inserting it adds the required bracketing

#### Scenario: Defined names are offered

- **WHEN** a name's prefix is typed where an operand is valid
- **THEN** matching defined names are offered with their scope indicated

### Requirement: Entry errors are marked at the reported position

When a formula fails to parse or a locale separator is ambiguous, the editor SHALL mark the
reported position, show the translated explanation, keep the text so the user can fix it, and
leave the cell's previous content in place.

#### Scenario: Missing parenthesis is marked

- **WHEN** a formula missing a closing parenthesis is committed
- **THEN** the position is marked in the editor, the explanation is shown in the interface
  language, and the text remains for editing

#### Scenario: Ambiguous separator is explained

- **WHEN** a vi-VN user separates arguments with commas
- **THEN** the error names the expected separator and marks the position

#### Scenario: The cell is untouched until a successful commit

- **WHEN** entry fails
- **THEN** the cell's previous content and the undo history are unchanged

### Requirement: Entry is fully keyboard operable and announced

Every entry affordance — editing, pointing, autocomplete, the argument hint, anchor cycling, error
marking — SHALL be operable by keyboard with no focus trap, and SHALL expose its role, name and
state. Opening a suggestion list and a parse error SHALL be announced.

#### Scenario: Suggestions are navigable and announced

- **WHEN** the suggestion list opens
- **THEN** it is announced, its items are navigable by keyboard, and the focused item's name and
  description are exposed

#### Scenario: Error is announced, not only coloured

- **WHEN** a parse error is marked
- **THEN** the explanation is announced through a live region in addition to being marked visually

#### Scenario: Escape leaves no trap

- **WHEN** the cancel key is pressed with a suggestion list open
- **THEN** the list closes, a second press cancels editing, and focus returns to the grid
