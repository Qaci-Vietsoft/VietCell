## ADDED Requirements

### Requirement: Drop-downs and colour palettes are named by their purpose

A drop-down SHALL be named by what it chooses (its tooltip or the label beside it) and SHALL expose
the shown choice as its value. Each entry of a colour palette SHALL be named, the empty choice by its
label and each swatch by its hexadecimal colour code.

#### Scenario: Ribbon drop-down names its purpose and value

- **WHEN** the font name drop-down on the Home tab is inspected
- **THEN** its accessible name is "Tên phông chữ" and its value is the current font

#### Scenario: Sort dialog rows name their drop-downs

- **WHEN** the Sort dialog is open with one level
- **THEN** both drop-downs on that row are named "Sắp xếp theo"

#### Scenario: Palette entries are named

- **WHEN** the sheet tab colour palette is open
- **THEN** the empty choice is named "Không màu" and each swatch is named by its `#RRGGBB` code
