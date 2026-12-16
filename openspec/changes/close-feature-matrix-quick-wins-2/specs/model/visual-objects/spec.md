# Spec Delta

## ADDED Requirements

### Requirement: A smart chip is a static labeled annotation of a fixed kind

A smart chip SHALL be insertable as a visual object of one of a fixed set of kinds: person, file,
date, place, stock, or currency. It SHALL carry a required, non-empty label and MAY carry a
target reference. A smart chip SHALL NOT perform a live data lookup: its label and target are
fixed at insertion and do not update on their own.

#### Scenario: A chip of a supported kind is inserted

- **WHEN** a smart chip is inserted with a supported kind and a non-empty label
- **THEN** the chip is added to the sheet as a visual object carrying that kind and label, and the
  command succeeds

#### Scenario: An unsupported kind is rejected

- **WHEN** a smart chip is inserted with a kind outside the supported set
- **THEN** the command fails naming that the chip kind is not supported, and no chip is added

#### Scenario: An empty label is rejected

- **WHEN** a smart chip is inserted with an empty or whitespace-only label
- **THEN** the command fails naming that the label must not be empty, and no chip is added
