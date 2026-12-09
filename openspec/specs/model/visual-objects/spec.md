# model/visual-objects Specification

## Purpose

Holds the things that sit on top of a sheet rather than in its cells — charts, images, shapes and
text boxes — with rules for where they are anchored and what happens to them when the grid under
them changes shape.

## Requirements

### Requirement: An object is anchored to the grid in one of three ways

Each object SHALL be anchored as moving and sizing with cells, moving but not sizing with cells,
or fixed in position and size. The anchoring SHALL be stored per object and SHALL be changeable.

#### Scenario: Move-and-size anchoring follows a column width change

- **WHEN** a column under a move-and-size anchored object is widened
- **THEN** the object widens with it

#### Scenario: Move-only anchoring keeps its size

- **WHEN** the same column is widened under a move-only anchored object
- **THEN** the object moves right but keeps its width

#### Scenario: Fixed anchoring ignores the grid

- **WHEN** rows above a fixed object are inserted
- **THEN** the object stays where it is

### Requirement: Objects survive structural edits by their anchoring rule

Inserting and deleting rows, columns and cells SHALL reposition and resize objects according to
their anchoring. Deleting the cells a move-and-size object spans entirely SHALL delete the
object, undoably, and SHALL report it.

#### Scenario: Insert shifts an anchored object

- **WHEN** a row is inserted above a cell-anchored object
- **THEN** the object moves down by that row's height

#### Scenario: Deleting the spanned cells deletes the object

- **WHEN** every row a move-and-size object spans is deleted
- **THEN** the object is deleted, the result reports it, and undo restores it

#### Scenario: Object anchoring is visited by the structural pass

- **WHEN** the structural-edit coverage test runs
- **THEN** object anchors are among the range-holding subsystems it asserts are visited

### Requirement: Geometry, rotation and z-order are stored and manipulable

Each object SHALL store its offset and size relative to its anchor, an optional rotation, and a
position in the sheet's z-order. Commands SHALL move, resize, rotate and reorder objects, and
SHALL constrain geometry to documented minimums rather than allowing a zero or negative size.

#### Scenario: Z-order changes what is on top

- **WHEN** two overlapping objects are reordered
- **THEN** the one brought forward draws over the other

#### Scenario: Degenerate size is refused

- **WHEN** a resize would give an object zero or negative width
- **THEN** the command fails naming the minimum and the object is unchanged

#### Scenario: Rotation does not change the anchor

- **WHEN** an object is rotated
- **THEN** its anchor cell and offset are unchanged and only its rotation differs

### Requirement: Objects can be grouped and ungrouped

Objects SHALL be groupable into a single object that moves, resizes and reorders as one, with
nesting to a documented depth. Ungrouping SHALL restore the members' individual geometry.

#### Scenario: A group moves as one

- **WHEN** a group of three objects is moved
- **THEN** all three move together, keeping their relative positions

#### Scenario: Ungrouping restores members

- **WHEN** a moved and resized group is ungrouped
- **THEN** each member becomes independent with geometry consistent with the group's last state

#### Scenario: Nesting depth is bounded

- **WHEN** grouping would exceed the documented nesting depth
- **THEN** the command fails naming the limit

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

### Requirement: Shapes and text boxes have geometry, fill, outline and text

A shape SHALL have a type from a documented set, a fill, an outline, and optional text with its
own alignment and formatting. A text box SHALL be a shape whose text is its content. Text SHALL
wrap within the shape and SHALL be reported as overflowing rather than silently clipped.

#### Scenario: Vietnamese text wraps inside a shape

- **WHEN** Vietnamese text longer than the shape's width is placed in it
- **THEN** it wraps on word boundaries with tone marks intact

#### Scenario: Overflowing text is reported

- **WHEN** text cannot fit the shape at its current size
- **THEN** the overflow is indicated to the user and reported in automation results, rather than
  being invisibly clipped

#### Scenario: Unsupported shape type is named

- **WHEN** a file contains a shape type outside the documented set
- **THEN** it is reported as unsupported with its location, and is not drawn as a different shape

### Requirement: Every object carries alternative text

Each object SHALL have an alternative text field, authored by the workbook's author, exposed to
assistive technology and preserved through a round trip. An object without alternative text SHALL
be reportable so an author can find and fix it.

#### Scenario: Alternative text reaches assistive technology

- **WHEN** an object with alternative text is focused
- **THEN** that text is what assistive technology announces

#### Scenario: Missing alternative text is findable

- **WHEN** a workbook is checked for accessibility
- **THEN** every object lacking alternative text is listed with its sheet and position

#### Scenario: Authored text is not translated

- **WHEN** an author's Vietnamese alternative text is read with the interface language set to
  English
- **THEN** the author's text is announced unchanged

### Requirement: Object operations are commands available headless

Inserting, deleting, moving, resizing, rotating, reordering, grouping, cropping, setting
alternative text and listing objects SHALL each be a registered command with a headless path.
Listing SHALL report each object's kind, anchor, geometry, z-order and alternative text.

#### Scenario: Listing objects from automation

- **WHEN** an automation client lists a sheet's objects
- **THEN** each is reported with its kind, anchor, geometry, z-order and alternative text

#### Scenario: Inserting an image headless

- **WHEN** an automation client inserts an image from bytes at a named anchor
- **THEN** the object is created and reported, with no interface involved

### Requirement: Object counts and sizes are bounded

A sheet SHALL support a documented maximum object count and a documented maximum image size, and
SHALL report an error naming the limit rather than degrading. Reading a file that exceeds a limit
SHALL report it per object rather than failing the whole file.

#### Scenario: Exceeding the object limit is named

- **WHEN** inserting an object would exceed the documented count
- **THEN** the command fails naming the limit

#### Scenario: An oversized image in a file is reported per object

- **WHEN** a file contains an image larger than the documented maximum
- **THEN** that object is reported as skipped with its location and the rest of the file opens
