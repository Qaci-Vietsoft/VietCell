# Spec Delta

## ADDED Requirements

### Requirement: Named foreign formats are listed by name, not by description
The discoverable list of read formats SHALL name each supported binary legacy format and open
document format by its extension (xls, xlsb, ods), not only describe it in prose. An
extension-only-readable format SHALL be marked read-only in the same listing.

#### Scenario: xls, xlsb and ods appear by name
- **WHEN** a client asks which formats are supported for reading
- **THEN** the list names xls, xlsb and ods explicitly alongside their prose description

#### Scenario: xlsb is marked read-only
- **WHEN** a client asks which formats are supported for writing
- **THEN** xlsb is absent from the write list, and the read list marks it as import-only
