# engine/session-and-history Specification

## Purpose

Holds the open documents, the selection and the edit history for a VietCell session, so a user
can undo any change, a script can make many changes that undo as one, and a defect in one
command cannot leave a document in a half-edited state.

## Requirements

### Requirement: A session holds several independent documents

A session SHALL hold zero or more open documents, each with its own content, selection and
history, and SHALL identify one as active. Executing a command SHALL affect only the document it
names, defaulting to the active one.

#### Scenario: Undo is per document

- **WHEN** a change is made in one document and the user switches to another and undoes
- **THEN** nothing in the second document changes, and the first document keeps its change

#### Scenario: Closing a document releases its history

- **WHEN** a document is closed
- **THEN** its history is released and the remaining documents keep theirs

### Requirement: Selection is session state, not document content

The session SHALL record, per document, the active sheet, the active cell and the selected
ranges, including a multi-area selection. Changing the selection SHALL NOT mark the document
modified and SHALL NOT add an undo step.

#### Scenario: Selecting does not dirty the document

- **WHEN** the user selects a different range in a saved document
- **THEN** the document is still reported as saved

#### Scenario: Multiple areas are selectable

- **WHEN** the user selects two non-adjacent ranges
- **THEN** the selection reports both areas, and a command applied to the selection applies to
  both

### Requirement: Undo and redo restore the previous state

A command that changes a document SHALL add exactly one undo step. Undo SHALL restore the
document and the selection as they were immediately before that command, and redo SHALL reapply
it. Making a new change after an undo SHALL discard the redo stack.

#### Scenario: Undo restores content and selection

- **WHEN** a command changes a range and the user undoes it
- **THEN** the range holds its prior values and the selection is what it was before the command

#### Scenario: New change clears redo

- **WHEN** the user undoes a change and then makes a different change
- **THEN** redo is unavailable

#### Scenario: Undo at the start of history

- **WHEN** the user undoes with no steps in history
- **THEN** nothing changes and the undo control is disabled rather than failing

### Requirement: Grouped commands undo as one step

The engine SHALL let a caller run several commands as one undo step, both within a single call
and across calls through an explicitly opened and closed group. While a group is open on a
document, its commands SHALL add no undo steps of their own and undo and redo SHALL be
unavailable on that document.

#### Scenario: A script is one undo step

- **WHEN** a script makes twenty edits inside one group and the user undoes once
- **THEN** all twenty edits are reverted together

#### Scenario: Undo is unavailable while a group is open

- **WHEN** a group is open on a document
- **THEN** undo and redo on that document are disabled, and the interface says why

### Requirement: A failed group rolls back completely

If a grouped operation fails or is rolled back, every change it made SHALL be reverted and no
undo step SHALL remain for it, so a partial result is never left behind.

#### Scenario: Failure mid-group reverts everything

- **WHEN** the tenth of twenty grouped edits fails
- **THEN** the document is as it was before the first edit, and the result reports the failure

#### Scenario: Abandoned group is recoverable

- **WHEN** a caller opens a group and stops without closing it, and the user then asks to stop
  the running action
- **THEN** the open group is rolled back, undo works on that document again, and the user is told
  in the interface language

### Requirement: History is bounded by steps and by retained memory

History SHALL retain at most a documented number of steps, and SHALL also trim older steps when
its estimated retained content exceeds a documented memory budget. The newest step SHALL remain
undoable even if that step alone exceeds the budget. The budget is a retention policy, not a
measure or a cap of process memory, and SHALL be documented as such.

#### Scenario: Oldest steps are trimmed at the step limit

- **WHEN** the number of steps would exceed the limit
- **THEN** the oldest step is discarded and the newest is retained

#### Scenario: A single huge step stays undoable

- **WHEN** one command changes more content than the whole memory budget
- **THEN** that step is still undoable, and older steps are trimmed to make room

### Requirement: A panicking command cannot corrupt a document

Command execution SHALL catch escaped panics and report a translated failure naming the
command, including under vi-VN. Outside a group, recovery SHALL restore pre-command content,
selection and history. Inside a group, it SHALL roll back and close the outermost group,
preserve prior history and create no group undo step. The session SHALL remain usable.

#### Scenario: Panic leaves no trace in the document

- **WHEN** a command panics part-way through editing outside an undo group
- **THEN** the document, selection and history are as they were before it ran, and the result is
  a failure naming the command

#### Scenario: Session survives the panic

- **WHEN** the user runs another command after a panicking one
- **THEN** it executes normally

#### Scenario: A group open before the panic still undoes correctly

- **WHEN** a command panics while a group opened before it was still open
- **THEN** the entire outermost group is rolled back and closed, the document and selection
  equal their pre-group state, no step remains for the group, and prior undo and redo remain usable

### Requirement: Modified state and save are explicit

The session SHALL report, per document, whether it has unsaved changes, and SHALL mark a
document unmodified when it is saved. Closing a document with unsaved changes SHALL require an
explicit decision rather than discarding them silently.

#### Scenario: Saving clears the modified flag

- **WHEN** a modified document is saved successfully
- **THEN** it reports no unsaved changes

#### Scenario: Closing with unsaved changes asks first

- **WHEN** a close is requested for a document with unsaved changes
- **THEN** the result asks for a decision, in the interface language, and nothing is discarded
  until the user chooses

#### Scenario: Automation close requires an explicit choice

- **WHEN** an automation client requests a close on a modified document without stating whether
  to discard
- **THEN** the command fails saying the choice is required, rather than discarding the changes
