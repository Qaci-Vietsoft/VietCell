## ADDED Requirements

### Requirement: Sheet protection blocks edits to locked cells

Khi trang tính được bảo vệ qua `review.protectSheet`, lớp lệnh SHALL từ chối mọi ghi vào ô khóa từ UI, CLI hoặc MCP, giữ nguyên dữ liệu và báo lỗi bằng tiếng Việt.

#### Scenario: Edit locked cell on protected sheet
- GIVEN Sheet1 được bảo vệ và A1 ở trạng thái khóa
- WHEN chạy lệnh ghi giá trị `5` vào A1
- THEN lệnh bị từ chối, A1 giữ giá trị cũ và báo lỗi tiếng Việt `"Ô đang được bảo vệ, không thể chỉnh sửa."`

#### Scenario: Edit unlocked cell on protected sheet
- GIVEN Sheet1 được bảo vệ và B1 được mở khóa
- WHEN ghi giá trị `5` vào B1
- THEN B1 nhận giá trị 5

#### Scenario: Unprotected sheet ignores lock flag
- GIVEN Sheet1 không được bảo vệ và A1 có cờ khóa
- WHEN ghi giá trị vào A1
- THEN ghi thành công

### Requirement: Allowed operations and editable ranges on protected sheet

Hệ thống SHALL tôn trọng danh sách quyền thao tác (định dạng ô, chèn hàng, sắp xếp, lọc) và cho phép sửa ô trong vùng `review.allowEditRanges` trên trang tính bảo vệ; thao tác bị cấm SHALL báo lỗi bằng tiếng Việt.

#### Scenario: Insert rows not allowed
- GIVEN Sheet1 được bảo vệ và không cho phép chèn hàng
- WHEN chạy lệnh chèn hàng
- THEN lệnh bị từ chối với thông báo tiếng Việt `"Thao tác không được phép trên trang tính đã bảo vệ."`

#### Scenario: Edit inside allowed range with password
- GIVEN vùng A1:A5 cho phép sửa kèm mật khẩu riêng trên trang tính bảo vệ
- WHEN ghi vào A3 mà chưa mở khóa vùng
- THEN lệnh bị từ chối và yêu cầu mật khẩu bằng tiếng Việt

### Requirement: Workbook structure protection enforcement

Hệ thống SHALL từ chối thêm, xóa, đổi tên, ẩn hoặc di chuyển trang tính khi `review.protectWorkbook` đang bật và báo lỗi bằng tiếng Việt.

#### Scenario: Delete sheet on protected workbook
- GIVEN workbook được bảo vệ cấu trúc
- WHEN chạy lệnh xóa trang tính `Sheet2`
- THEN lệnh bị từ chối với thông báo tiếng Việt `"Cấu trúc sổ làm việc đang được bảo vệ."`
