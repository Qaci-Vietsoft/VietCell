## MODIFIED Requirements

### Requirement: Columns are typed on import with a preview and per-column control

Import SHALL offer a preview in which each column's treatment can be set to text, number, date
with an order, or skipped, using the active locale's conventions by default. A column set to text
SHALL preserve leading zeros and long digit strings exactly.

#### Scenario: Leading zeros are preserved as text

- **WHEN** a column of Vietnamese phone numbers with leading zeros is set to text
- **THEN** every value keeps its leading zero and none is converted to a number

#### Scenario: Long digit strings are not rounded

- **WHEN** a column of nineteen-digit identifiers is set to text
- **THEN** each value is stored exactly, with no loss of digits

#### Scenario: Dates import in the chosen order

- **WHEN** a date column is set to day-month-year
- **THEN** ambiguous values are read in that order, regardless of the active locale

#### Scenario: Default typing follows the locale

- **WHEN** the preview opens under vi-VN with no per-column choices made
- **THEN** numbers are read with comma decimals and dates in day-month-year order

#### Scenario: Nhập CSV vào sổ đang mở giữ định dạng ngày

- **WHEN** ở vi-VN, một sổ mới đang mở và lệnh `file.importCsv` nhập tệp UTF-8 có cột B gồm tiêu đề
  `Ngày` và hai giá trị `21/12/2026`, `03/04/2025`, không chọn kiểu cột nào
- **THEN** B2 chứa số sê-ri ngày 21/12/2026 (`=DAY(B2)` là 21, `=MONTH(B2)` là 12) và hiển thị
  `21/12/2026`; B3 hiển thị `03/04/2025`; định dạng số của B2, B3 là `dd/mm/yyyy`, giống hệt kết quả
  khi mở cùng tệp bằng `file.open`

#### Scenario: Nhập CSV vào trang mới cũng giữ định dạng ngày, giờ và phần trăm

- **WHEN** cùng tệp, có thêm cột C `08:30:00` và cột D `12,5%`, được nhập bằng `file.importCsv` với
  `sheet` là tên một trang chưa có
- **THEN** trang mới được tạo, ô ngày hiển thị `21/12/2026`, ô giờ hiển thị `08:30:00`, ô phần trăm
  hiển thị `12,50%` và có giá trị 0,125; cột văn bản và số thường giữ định dạng General

#### Scenario: Hoàn tác lần nhập CSV bỏ cả định dạng đã thêm

- **WHEN** lần nhập CSV ở trên được hoàn tác một lần
- **THEN** các ô đích trở lại đúng nội dung và định dạng trước khi nhập
