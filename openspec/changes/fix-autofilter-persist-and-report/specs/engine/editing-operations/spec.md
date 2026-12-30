## MODIFIED Requirements

### Requirement: Filtering hides rows without changing data

An autofilter SHALL be applicable to a range or a table, with per-column criteria by value
selection, text, number, date, colour, and top-and-bottom rank. Filtering SHALL hide
non-matching rows and SHALL NOT alter any cell. The active criteria SHALL be reportable.

#### Scenario: Filter hides rather than deletes

- **WHEN** a filter is applied and then cleared
- **THEN** every row is visible again with its data unchanged

#### Scenario: Value list offers distinct values

- **WHEN** a column's filter list is opened over Vietnamese labels
- **THEN** the distinct values are listed in locale collation order

#### Scenario: Criteria are reportable headless

- **WHEN** an automation client asks for the active filter criteria
- **THEN** each column's criteria are reported, along with the count of hidden rows

#### Scenario: Bộ lọc được ghi vào tệp XLSX

- **GIVEN** A1 `Tỉnh`, A2 `Hà Nội`, A3 `Huế`, A4 `Hà Nội`; `data.filter range=A1:A4`;
  `data.filterBy column=A values="Hà Nội"`
- **WHEN** sổ được lưu bằng `file.saveAs` thành `.xlsx`
- **THEN** `xl/worksheets/sheet1.xml` có `<autoFilter ref="A1:A4">` chứa `filterColumn colId="0"`
  với một `filter val="Hà Nội"`, và hàng 3 có `hidden="1"`

#### Scenario: Bỏ lọc sau khi mở lại hiện lại hàng bị lọc

- **GIVEN** tệp `.xlsx` ở scenario trên được mở lại bằng `file.open` trong phiên mới
- **WHEN** `data.clearFilter` được chạy
- **THEN** lệnh thành công, hàng 3 hiện, A1:A4 giữ nguyên giá trị
- **AND** lưu lại thành `.xlsx` thì hàng 3 không còn `hidden="1"` và trang vẫn có `<autoFilter ref="A1:A4">`

#### Scenario: Bộ lọc mở lại vẫn dùng được

- **GIVEN** tệp `.xlsx` ở scenario đầu được mở lại
- **WHEN** `data.filterBy column=A values="Huế"` được chạy
- **THEN** hàng 2 và hàng 4 ẩn, hàng 3 hiện

#### Scenario: Điều kiện so sánh được lưu và áp lại sau khi mở lại

- **GIVEN** A1 `Tên`, B1 `Điểm`, B2:B5 lần lượt 3, 7, 5, 9; `data.filter range=A1:B5`;
  `data.filterBy column=B op=">" value=5`; sổ được lưu thành `.xlsx` rồi mở lại
- **WHEN** B2 được đổi thành 10 rồi `data.reapply` được chạy
- **THEN** hàng 2, 3, 5 hiện, hàng 4 ẩn

#### Scenario: Hàng ẩn bằng tay trong vùng lọc vẫn ẩn sau khi mở lại và bỏ lọc

- **GIVEN** A1:A5 là `Tỉnh`, `Hà Nội`, `Huế`, `Hà Nội`, `Hà Nội`; hàng 5 được ẩn bằng tay; bộ lọc
  A1:A5 lọc cột A theo `Hà Nội`; sổ được lưu thành `.xlsx` rồi mở lại
- **WHEN** `data.clearFilter` được chạy
- **THEN** hàng 3 hiện, hàng 5 vẫn ẩn

#### Scenario: Đọc bộ lọc từ tệp của ứng dụng khác

- **GIVEN** một tệp `.xlsx` do ứng dụng khác ghi, trang có `<autoFilter ref="A1:B5">` với
  `filterColumn colId="1"` lọc giá trị `x`, và hàng 3, 5 (không có `x` ở cột B) có `hidden="1"`
- **WHEN** tệp được mở bằng `file.open` rồi `data.clearFilter` được chạy
- **THEN** lệnh thành công và hàng 3, 5 hiện

#### Scenario: Bỏ lọc hay áp lại trên trang chưa có bộ lọc thì thất bại

- **GIVEN** trang có dữ liệu A1:A4, không có bộ lọc và không hàng nào bị lọc ẩn (có thể có hàng ẩn bằng
  tay, kể cả hàng ẩn trong tệp không có `<autoFilter>`)
- **WHEN** `data.clearFilter` hoặc `data.reapply` được chạy
- **THEN** lệnh thất bại với lý do bằng ngôn ngữ giao diện nêu trang chưa có bộ lọc; không hàng nào đổi
  trạng thái ẩn và lịch sử hoàn tác không có bước mới

#### Scenario: Lọc theo cột trên trang trống thì thất bại

- **GIVEN** một trang trống, không có bộ lọc
- **WHEN** `data.filterBy column=A values=x` được chạy
- **THEN** lệnh thất bại với lý do nêu vùng cần lọc phải có hàng tiêu đề và ít nhất một hàng dữ liệu;
  trang không có bộ lọc sau lệnh

#### Scenario: Lọc nâng cao không có gì để làm thì thất bại

- **GIVEN** một trang trống
- **WHEN** `data.advancedFilter` được chạy không tham số
- **THEN** lệnh thất bại với lý do bằng ngôn ngữ giao diện; tài liệu không đổi
- **AND** trên vùng A1:A4 có dữ liệu, `data.advancedFilter range=A1:A4` không có vùng điều kiện, lọc
  tại chỗ, không bật chỉ bản ghi không trùng, cũng thất bại với lý do nêu cần vùng điều kiện hoặc bật
  chỉ bản ghi không trùng

#### Scenario: Bỏ lọc vẫn hiện hàng ẩn bởi lọc nâng cao tại chỗ

- **GIVEN** A1:A4 có dữ liệu, A6:A7 là vùng điều kiện `Tỉnh` / `Huế`; `data.advancedFilter range=A1:A4
  criteria=A6:A7` lọc tại chỗ làm hàng 2 và 4 ẩn; trang không có bộ lọc tự động
- **WHEN** `data.clearFilter` được chạy
- **THEN** lệnh thành công và hàng 2, 4 hiện
