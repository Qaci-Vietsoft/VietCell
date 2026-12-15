# Spec Delta

## ADDED Requirements

### Requirement: A sheet may carry a screen-only background image
A sheet MAY carry a background image, set from a local PNG, JPEG or GIF file. It SHALL be
rejected when the file cannot be read, exceeds the documented size limit, or is not a
recognised image format. It SHALL be clearable independently of setting a new one.

#### Scenario: A valid image is accepted
- **WHEN** a sheet background is set from a readable PNG, JPEG or GIF file under the size limit
- **THEN** the sheet records the image and the command succeeds

#### Scenario: An unreadable or oversized file is refused
- **WHEN** a sheet background is set from a file that cannot be read, is not a recognised image
  format, or exceeds the size limit
- **THEN** the command fails and the sheet's background is unchanged

#### Scenario: Clearing removes a previously set background
- **WHEN** a sheet with a background image has it cleared
- **THEN** the sheet has no background image afterward

### Requirement: A background image is never printed or exported
A sheet's background image SHALL NOT appear in any print preview, print job or PDF export: it
is a screen-only backdrop, the same boundary Excel itself draws around this feature.

#### Scenario: Printing a sheet with a background produces no trace of it
- **WHEN** a sheet carrying a background image is printed, previewed or exported to PDF
- **THEN** the output is identical to the same sheet with no background image set
