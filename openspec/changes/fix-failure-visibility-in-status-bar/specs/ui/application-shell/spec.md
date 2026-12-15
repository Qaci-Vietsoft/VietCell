# Spec Delta

## MODIFIED Requirements

### Requirement: The shell reports outcomes, including partial and unsupported ones
The shell SHALL render every command outcome variant distinctly: success quietly, warnings in a
surface the user can review, partial completion naming what was not done, and an unsupported
refusal saying so. It SHALL NOT render a partial or unsupported outcome as success. A failure
SHALL be visibly distinct by shape, not only by text colour, because the status area shares
space with the sheet-tab strip and a colour difference alone is easy to miss there.

#### Scenario: Warnings are reviewable
- **WHEN** a command completes with warnings
- **THEN** every warning is present in the rendered output, reviewable rather than only counted

#### Scenario: Unsupported is visibly a refusal
- **WHEN** a command reports Unsupported
- **THEN** the rendered text says so and does not read as success

#### Scenario: A rendering test covers every variant
- **WHEN** each outcome variant is rendered
- **THEN** a test asserts what its rendering must and must not contain

#### Scenario: A failure draws a mark no other outcome draws
- **WHEN** a command fails
- **THEN** the status area draws a mark ahead of the message, using a character the interface
  font is already known to cover, that no successful, partial or unsupported outcome draws
