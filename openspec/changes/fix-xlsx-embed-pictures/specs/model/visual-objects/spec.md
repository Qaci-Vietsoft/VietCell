## MODIFIED Requirements

### Requirement: Images are placed, scaled and cropped without re-encoding

An image object SHALL store its source bytes and format unchanged, plus display size and crop
insets. Scaling and cropping SHALL be display properties; the stored bytes SHALL NOT be
re-encoded. Unsupported image formats SHALL be reported rather than shown as a broken placeholder.

#### Scenario: Scaling does not re-encode

- **WHEN** an image is inserted, scaled and the workbook saved
- **THEN** the stored bytes are byte-identical to the source file

#### Scenario: Crop is non-destructive

- **WHEN** an image is cropped and then the crop is reset
- **THEN** the full image is shown again

#### Scenario: Unsupported format is reported

- **WHEN** an image in an unsupported format is encountered
- **THEN** the result names the format as unsupported and the object is marked as such rather than
  drawn as a broken image

#### Scenario: An image survives saving and reopening

- **GIVEN** a PNG and a JPEG inserted at named anchors with display sizes and alternative text
- **WHEN** the workbook is saved as XLSX, the source image files are deleted, and the workbook is
  reopened
- **THEN** both images are present at the same anchors and sizes with the same alternative text,
  and their bytes are byte-identical to the original files

#### Scenario: A saved image is a real picture for other applications

- **WHEN** a workbook with an image is saved as XLSX
- **THEN** the package contains the image as a picture in the sheet's drawing with its bytes in a
  media part, so another spreadsheet application shows it

#### Scenario: Pictures written by another application are read

- **WHEN** a file written by another spreadsheet application containing pictures is opened
- **THEN** each picture becomes an image object with its bytes, anchor, size and alternative text

#### Scenario: A workbook from before embedding reports a missing image

- **GIVEN** a workbook saved before images were embedded, whose image source file no longer exists
- **WHEN** it is opened
- **THEN** it opens, and the result warns that the image is missing, naming its source path
