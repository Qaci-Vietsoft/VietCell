# io/file-detection-and-recovery Specification

## Purpose

Works out what a file actually is before trusting its name, fails understandably on a damaged
one, and gets a user's unsaved work back after a crash or a power cut.

## Requirements

### Requirement: Format is detected from content, not from the extension

Opening a file SHALL identify its format by inspecting its content, and SHALL use the extension
only as a tie-breaker. A mismatch between content and extension SHALL be reported.

#### Scenario: Mislabelled file opens by content

- **WHEN** a delimited text file is named with a spreadsheet extension
- **THEN** it is detected as delimited text, imported as such, and the mismatch is reported

#### Scenario: Extension-free file opens

- **WHEN** a file with no extension is opened
- **THEN** its format is detected from content and it opens

#### Scenario: Unrecognized content is refused clearly

- **WHEN** a file matches no supported format
- **THEN** the open fails saying the format was not recognized, naming what was inspected, rather
  than attempting a parse

### Requirement: A damaged file produces a clear report and loses nothing already open

A corrupt or truncated file SHALL fail with a message distinguishing corruption from an
unsupported format and from unsupported encryption. The failure SHALL leave any already-open
document untouched.

#### Scenario: Truncated file is identified as damaged

- **WHEN** a truncated package is opened
- **THEN** the result says the file appears damaged, naming where parsing stopped

#### Scenario: Three failure kinds are distinguishable

- **WHEN** a corrupt file, an unsupported format and an encrypted file are each opened through the
  command line
- **THEN** each produces a distinct message and exit status

#### Scenario: Open failure does not disturb the session

- **WHEN** an open fails for any reason while another document is open
- **THEN** that document, its selection and its history are unchanged

### Requirement: Partial recovery is offered where content survives

When a damaged file still contains readable content, VietCell SHALL offer to open what it could
read, clearly marked as a recovered partial document, and SHALL list what was lost. It SHALL NOT
present a recovered document as the original.

#### Scenario: Recoverable content is offered

- **WHEN** a damaged file's first two sheets are readable
- **THEN** the user is offered a recovered document containing them, with the loss listed

#### Scenario: Recovered document will not overwrite the original

- **WHEN** the user saves a recovered document
- **THEN** the save defaults to a new file, and overwriting the original requires an explicit
  confirmation

#### Scenario: Automation recovery is explicit

- **WHEN** an automation client opens a damaged file
- **THEN** the result reports the damage and does not return a document unless recovery was
  explicitly requested

### Requirement: Saving is atomic and never destroys the previous file on failure

A save SHALL write to a temporary location and replace the target only after the write and its
integrity check succeed. A failed save SHALL leave the previous file intact and report the
failure.

#### Scenario: Interrupted save leaves the old file

- **WHEN** a save is interrupted by a write error partway through
- **THEN** the original file is unchanged and the result reports the failure

#### Scenario: Written file is verified before replacing

- **WHEN** a save completes its write
- **THEN** the output is checked to be readable before it replaces the target

#### Scenario: Read-only target is reported before work begins

- **WHEN** the target file or its directory is not writable
- **THEN** the save fails early saying so, in the interface language

### Requirement: Unsaved work is recorded periodically and offered after a crash

VietCell SHALL record unsaved changes to a recovery location at a documented interval and on
documented events, and on the next start SHALL offer to restore any recovery data it finds,
identifying the document and the time of the last record.

#### Scenario: Recovery is offered after an abnormal exit

- **WHEN** VietCell starts after a previous run ended without saving
- **THEN** it lists the recoverable documents with their last-record times and offers to restore
  them

#### Scenario: Declining recovery does not delete the data immediately

- **WHEN** the user declines recovery
- **THEN** the recovery data is retained for the documented period, so the choice is reversible

#### Scenario: Successful save clears the recovery record

- **WHEN** a document is saved normally
- **THEN** its recovery record is removed

#### Scenario: Recovery data is written where the platform expects

- **WHEN** recovery data is written
- **THEN** it goes to the documented per-user application data location, not beside the user's
  file

### Requirement: Opening the same file twice is detected

Opening a file that is already open in this session SHALL activate the existing document rather
than opening a second copy. A file locked or in use by another application SHALL be reported, and
MAY be opened read-only at the user's choice.

#### Scenario: Second open activates the first

- **WHEN** an already-open file is opened again
- **THEN** its existing document is activated and no second copy appears

#### Scenario: File in use is reported with a read-only option

- **WHEN** a file is locked by another application
- **THEN** the result says so and offers to open a read-only copy

### Requirement: File paths are handled without assumption about the platform

Path handling SHALL work with Vietnamese characters and spaces in file and directory names, with
long paths on platforms that support them, and with paths that differ only in case on
case-insensitive filesystems. A path that cannot be used SHALL be reported with the reason.

#### Scenario: Vietnamese path opens and saves

- **WHEN** a workbook is saved to a directory whose name contains Vietnamese diacritics and
  spaces, then reopened from it
- **THEN** both operations succeed and the stored path is correct

#### Scenario: Case-insensitive collision is not a silent overwrite

- **WHEN** a save targets a name differing only in case from an existing file on a
  case-insensitive filesystem
- **THEN** the user is told it will replace that file, and must confirm

#### Scenario: Unusable path is explained

- **WHEN** a path exceeds the platform's limit or contains a character the platform forbids
- **THEN** the save fails naming the reason, in the interface language
