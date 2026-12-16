# Spec Delta

## ADDED Requirements

### Requirement: Built-in Vietnamese classroom templates start a ready-to-use workbook
VietCell SHALL offer starting a new workbook from a built-in template instead of a blank sheet.
Each template SHALL name its sheet, style its header row, and pre-fill at least one sample data
row so the result is immediately usable, not an empty shell with headers only. The initial set
SHALL include a gradebook (bảng điểm) and a class roster (danh sách lớp).

#### Scenario: Starting from the gradebook template gives a named, headered, sample-filled sheet
- **WHEN** a new workbook is started from the gradebook template
- **THEN** the sheet is renamed for the template, its header row is styled, and its first data row
  already holds a sample student's ID and name rather than being blank

#### Scenario: Starting from the class roster template uses that template's own columns
- **WHEN** a new workbook is started from the class roster template
- **THEN** its header row names that template's own columns, distinct from the gradebook's
