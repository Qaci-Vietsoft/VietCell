## MODIFIED Requirements

### Requirement: Reading is bounded, hostile-input safe and never panics

The reader SHALL impose documented limits on package entry count, uncompressed size, compression
ratio, XML nesting depth and entity expansion, and SHALL reject a file exceeding one with an error
naming the limit. No file SHALL cause a panic, an unbounded allocation, or an infinite loop.

#### Scenario: Compression bomb is refused

- **WHEN** a package whose uncompressed size vastly exceeds its compressed size is opened
- **THEN** it is refused with an error naming the ratio limit, and memory use stays bounded

#### Scenario: Entity expansion is refused

- **WHEN** a part declares recursively expanding entities
- **THEN** the read fails naming the expansion limit

#### Scenario: Hostile corpus is safe

- **WHEN** the hostile-file corpus is opened — truncated packages, cyclic relationships,
  mislabelled parts, enormous attribute values, deeply nested XML
- **THEN** each returns an error or opens with warnings, and none panics or hangs

#### Scenario: A rejected file leaves the session usable

- **WHEN** a file is refused for exceeding a limit
- **THEN** no document is opened, the session is unaffected, and the message names the limit

#### Scenario: Cells far apart do not count as the space between them

- **GIVEN** a workbook whose only values are in A1 and XFD1048576, or in A1 and Z100000
- **WHEN** it is saved and the saved file is reopened
- **THEN** the save succeeds, and the reopened workbook holds exactly those cells with their
  values, formulas and formats

#### Scenario: A sparse file written elsewhere opens

- **WHEN** a file written by another application with a handful of cells spread across the whole
  grid is opened
- **THEN** it opens with those cells, and memory use is proportional to the cells stored, not to
  the rectangle around them

#### Scenario: The limit counts stored cells

- **WHEN** a file stores more cells than the documented stored-cell limit
- **THEN** it is refused with an error naming that limit, and the session is unaffected
