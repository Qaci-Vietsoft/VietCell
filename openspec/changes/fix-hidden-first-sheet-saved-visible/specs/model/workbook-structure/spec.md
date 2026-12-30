## MODIFIED Requirements

### Requirement: Sheets have three visibility states

A sheet SHALL be visible, hidden, or very hidden. A hidden sheet SHALL be unhideable through the
interface; a very hidden sheet SHALL NOT appear in the unhide list and SHALL be changeable only
through a command. Formulas SHALL reference cells on hidden sheets normally.

#### Scenario: Hidden sheet is listed for unhiding

- **WHEN** the user opens the unhide list with one hidden and one very hidden sheet present
- **THEN** only the hidden sheet is listed

#### Scenario: Very hidden sheet is reachable by command

- **WHEN** an automation client sets a very hidden sheet to visible by command
- **THEN** it becomes visible

#### Scenario: Formulas see hidden sheets

- **WHEN** a formula references a range on a hidden sheet
- **THEN** it evaluates against that range's values as if the sheet were visible

#### Scenario: Trang ẩn ở vị trí đầu vẫn ẩn sau khi lưu XLSX và mở lại

- **GIVEN** sổ có hai trang, trang `Hai` được chuyển về vị trí 1 (`sheet.move position=1`) và được
  ẩn (`sheet.visibility state=hidden`); trang còn lại hiện
- **WHEN** sổ được lưu bằng `file.saveAs` thành tệp `.xlsx` rồi mở lại bằng `file.open`
- **THEN** thứ tự trang vẫn là `Hai` rồi trang còn lại; `Hai` có trạng thái ẩn và có trong danh sách
  hiện lại; trang còn lại hiện
- **AND** trong `xl/workbook.xml` của tệp đã lưu, phần tử `<sheet name="Hai">` có `state="hidden"`

#### Scenario: Trang ẩn sâu ở vị trí đầu vẫn ẩn sâu sau khi lưu XLSX và mở lại

- **GIVEN** sổ có ba trang; trang ở vị trí 1 được đặt ẩn sâu (`state=veryHidden`), trang ở vị trí 2
  được đặt ẩn, trang ở vị trí 3 hiện
- **WHEN** sổ được lưu thành `.xlsx` rồi mở lại
- **THEN** trang vị trí 1 có trạng thái ẩn sâu và không có trong danh sách hiện lại; trang vị trí 2
  ẩn và có trong danh sách hiện lại; trang vị trí 3 hiện
- **AND** `xl/workbook.xml` ghi `state="veryHidden"` cho trang vị trí 1 và `state="hidden"` cho trang
  vị trí 2

#### Scenario: Trang mở ra sau khi lưu là trang hiện đầu tiên

- **GIVEN** sổ có trang ẩn ở vị trí 1 và trang hiện ở vị trí 2
- **WHEN** sổ được lưu thành `.xlsx`
- **THEN** `xl/workbook.xml` không đánh dấu trang ẩn là trang đang chọn: `activeTab` (nếu có) trỏ tới
  trang vị trí 2, và chỉ `sheetView` của trang vị trí 2 có `tabSelected="1"`

#### Scenario: Trang ẩn ở vị trí sau vẫn được lưu như trước

- **GIVEN** sổ có trang hiện ở vị trí 1 và trang ẩn ở vị trí 2
- **WHEN** sổ được lưu thành `.xlsx` rồi mở lại
- **THEN** trang vị trí 1 hiện và trang vị trí 2 ẩn, như trước khi lưu
