## ADDED Requirements

### Requirement: Table creation from a range

Hệ thống SHALL tạo Table từ vùng ô liền kề qua `insert.table` hoặc `home.formatAsTable`, gán tên duy nhất trong workbook, tạo tên cột tiếng Việt mặc định khi thiếu tiêu đề, hoàn tác được một bước và báo lỗi bằng tiếng Việt khi vùng không hợp lệ hoặc giao bảng khác.

#### Scenario: Create a table with header row
- GIVEN vùng A1:C5 có A1:C1 là `"Tên"`, `"Lớp"`, `"Điểm"`
- WHEN chạy `insert.table` trên A1:C5 với `header = true`
- THEN workbook có bảng `Bang1` phủ A1:C5, các cột tên `Tên`, `Lớp`, `Điểm` và undo tăng 1 bước

#### Scenario: Header row missing text generates column names
- GIVEN A1:B3 có A1 trống và B1 là `"Điểm"`
- WHEN chạy `insert.table` với `header = true`
- THEN cột trống nhận tên `Cột1` và giá trị ô A1 được ghi `Cột1`

#### Scenario: Overlapping table is rejected in Vietnamese
- GIVEN bảng `Bang1` phủ A1:C5
- WHEN chạy `insert.table` trên B3:D8
- THEN lệnh bị từ chối, dữ liệu giữ nguyên và báo lỗi tiếng Việt `"Vùng chọn giao với bảng khác."`

### Requirement: Table name validation

Hệ thống SHALL kiểm tra tên bảng khi tạo hoặc đổi tên qua `table.rename`: hỗ trợ chữ cái tiếng Việt có dấu, từ chối tên rỗng, trùng tên bảng/tên đã định nghĩa, chứa khoảng trắng hoặc giống địa chỉ ô bằng thông báo tiếng Việt.

#### Scenario: Rename to duplicate name
- GIVEN workbook có bảng `DoanhThu` và `Bang2`
- WHEN chạy `table.rename` đổi `Bang2` thành `DoanhThu`
- THEN lệnh bị từ chối và báo lỗi tiếng Việt `"Tên bảng đã tồn tại."`

#### Scenario: Rename to cell-like name
- GIVEN bảng `Bang1`
- WHEN đổi tên thành `A1`
- THEN lệnh bị từ chối với thông báo tiếng Việt `"Tên bảng không hợp lệ."`

#### Scenario: Rename with Vietnamese letters
- GIVEN bảng `Bang1`
- WHEN đổi tên thành `DoanhThuQuý`
- THEN tên được chấp nhận và công thức tham chiếu `Bang1[...]` được cập nhật sang `DoanhThuQuý[...]`

### Requirement: Table resize, options and convert to range

Hệ thống SHALL hỗ trợ đổi kích thước bảng qua `table.resize`, bật tắt tùy chọn bảng (`table.headerRow`, `table.totalRow`, `table.bandedRows`, `table.bandedColumns`, `table.firstColumn`, `table.lastColumn`, `table.style`, `table.totalFunction`) và chuyển về vùng thường qua `table.convertToRange` với thông báo tiếng Việt.

#### Scenario: Convert table to range keeps values
- GIVEN bảng `Bang1` phủ A1:C5
- WHEN chạy `table.convertToRange`
- THEN bảng bị xóa, giá trị và công thức ô giữ nguyên, tham chiếu có cấu trúc đổi thành địa chỉ ô

#### Scenario: Resize that drops the header row is rejected
- GIVEN bảng `Bang1` phủ A1:C5 có hàng tiêu đề
- WHEN chạy `table.resize` sang A2:C5
- THEN lệnh bị từ chối với thông báo tiếng Việt `"Hàng tiêu đề phải nằm trong vùng bảng."`

### Requirement: Structured references and table persistence

Bộ phân tích công thức SHALL phân giải `Bang1[Cột]`, `[@Cột]` và `Bang1[#Headers]` kể cả tên cột tiếng Việt có dấu, và tệp XLSX SHALL khứ hồi cấu trúc bảng qua phần bảng tính mà không đổi giá trị hay hiển thị lỗi sai ngôn ngữ.

#### Scenario: Column reference in SUM
- GIVEN bảng `Bang1` có cột `Điểm` ở C2:C5 với giá trị 5, 6, 7, 8
- WHEN ô E1 nhập `=SUM(Bang1[Điểm])`
- THEN E1 hiển thị 26

#### Scenario: Unknown column yields reference error
- GIVEN bảng `Bang1` không có cột `Xếp loại`
- WHEN ô E1 nhập `=SUM(Bang1[Xếp loại])`
- THEN E1 trả lỗi `#REF!` và không làm hỏng bảng
