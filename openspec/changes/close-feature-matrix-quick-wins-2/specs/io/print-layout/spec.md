# Spec Delta

## ADDED Requirements

### Requirement: A sheet may show a screen-only background image

A sheet SHALL accept a background image shown behind its grid on screen only. The image SHALL be
limited to a documented maximum file size, and SHALL be rejected unless its content matches a
supported image format. The background SHALL NOT affect that sheet's page setup, pagination, print
output or PDF export, and SHALL be clearable, returning the sheet to no background.

#### Scenario: A valid image becomes the sheet's background

- **WHEN** an image file within the size limit and in a supported format is set as the
  background
- **THEN** the sheet stores it as its background image and the command succeeds

#### Scenario: An oversized or invalid file is refused

- **WHEN** the chosen file exceeds the documented size limit, or its content does not match a
  supported image format
- **THEN** the command fails naming the problem, and the sheet's background is unchanged

#### Scenario: The background never reaches print or PDF output

- **WHEN** a sheet has a background image set
- **THEN** that sheet's pagination is unchanged from before the background was set, and its
  exported PDF bytes are identical to what they were before the background was set

#### Scenario: Clearing removes the background

- **WHEN** the background is cleared on a sheet that has one
- **THEN** the sheet reports no background image
