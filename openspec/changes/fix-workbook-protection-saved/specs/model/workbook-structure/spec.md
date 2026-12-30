## MODIFIED Requirements

### Requirement: Protection restricts edits without providing security

Sheet protection SHALL restrict which actions are allowed on that sheet, honouring each cell's
locked and hidden-formula flags, and workbook protection SHALL restrict structural changes.
VietCell SHALL present protection as an accident-prevention feature and SHALL NOT describe it as
security, since the interchange formats do not make it one.

#### Scenario: Locked cell refuses an edit

- **WHEN** a sheet is protected and an edit targets a locked cell
- **THEN** the command fails with a reason naming the protection, in the interface language

#### Scenario: Unlocked cell is editable on a protected sheet

- **WHEN** a sheet is protected and an edit targets a cell marked unlocked
- **THEN** the edit succeeds

#### Scenario: Protection is not presented as security

- **WHEN** the user enables protection
- **THEN** the interface states that it prevents accidental changes and does not protect the
  file's contents from someone with the file

#### Scenario: Automation is subject to protection

- **WHEN** an automation client edits a locked cell on a protected sheet
- **THEN** the command fails the same way it does through the interface

#### Scenario: Bảo vệ sổ tính còn hiệu lực sau khi lưu XLSX và mở lại

- **GIVEN** sổ có hai trang `Trang1`, `Hai`; `review.protectWorkbook on=true password=MatKhau-123`
  thành công
- **WHEN** sổ được lưu bằng `file.saveAs` thành tệp `.xlsx` rồi mở lại bằng `file.open` trong phiên mới
- **THEN** `sheet.add name=Ba` thất bại với lý do nêu bảo vệ sổ tính, bằng ngôn ngữ giao diện, và sổ
  vẫn chỉ có hai trang
- **AND** `sheet.rename`, `sheet.delete`, `sheet.move`, `sheet.visibility` trên trang `Hai` cũng thất
  bại như trước khi lưu

#### Scenario: Mật khẩu bảo vệ sổ tính vẫn được kiểm sau khi mở lại

- **GIVEN** tệp `.xlsx` vừa lưu ở scenario trên đã được mở lại
- **WHEN** `review.protectWorkbook on=false password=sai` được chạy
- **THEN** lệnh thất bại, báo mật khẩu không đúng, và sổ vẫn được bảo vệ
- **WHEN** sau đó `review.protectWorkbook on=false password=MatKhau-123` được chạy
- **THEN** lệnh thành công và `sheet.add name=Ba` thành công

#### Scenario: Tệp đã lưu ghi bảo vệ cấu trúc theo dạng chuẩn và không chứa mật khẩu rõ

- **GIVEN** sổ được bảo vệ với mật khẩu `MatKhau-123` và được lưu thành `.xlsx`
- **WHEN** đọc các phần XML trong gói
- **THEN** `xl/workbook.xml` có đúng một phần tử `workbookProtection` với `lockStructure="1"`, đứng
  trước `bookViews` (hoặc trước `sheets` nếu không có `bookViews`)
- **AND** không phần nào của gói chứa chuỗi `MatKhau-123`

#### Scenario: Bảo vệ sổ tính không mật khẩu cũng được lưu

- **GIVEN** `review.protectWorkbook on=true` không có mật khẩu
- **WHEN** sổ được lưu thành `.xlsx` rồi mở lại
- **THEN** `sheet.add` thất bại vì bảo vệ sổ tính
- **AND** `review.protectWorkbook on=false` không mật khẩu thành công

#### Scenario: Sổ không được bảo vệ thì tệp không ghi bảo vệ cấu trúc

- **GIVEN** sổ chưa từng bật bảo vệ sổ tính, hoặc đã bật rồi tắt trước khi lưu
- **WHEN** sổ được lưu thành `.xlsx` rồi mở lại
- **THEN** `xl/workbook.xml` không có `workbookProtection` và `sheet.add` thành công

#### Scenario: Đọc bảo vệ cấu trúc từ tệp của ứng dụng khác

- **GIVEN** một tệp `.xlsx` do ứng dụng khác ghi, có `<workbookProtection lockStructure="1"/>` trong
  `xl/workbook.xml`
- **WHEN** tệp được mở bằng `file.open`
- **THEN** sổ ở trạng thái bảo vệ cấu trúc: `sheet.add` thất bại vì bảo vệ sổ tính
