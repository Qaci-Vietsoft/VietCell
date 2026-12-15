## ADDED Requirements

### Requirement: Protection configuration and password verification

Hệ thống SHALL quản lý cờ bảo vệ trang tính (`review.protectSheet`, `review.unprotectSheet`), bảo vệ cấu trúc sổ làm việc (`review.protectWorkbook`) và vùng cho phép sửa (`review.allowEditRanges`) kèm thông báo tiếng Việt, đồng thời nêu rõ đây là cơ chế chống sửa vô ý.

#### Scenario: Wrong password on unprotect
- GIVEN Sheet1 được bảo vệ với mật khẩu `"abc"`
- WHEN chạy `review.unprotectSheet` với mật khẩu `"sai"`
- THEN trang tính vẫn được bảo vệ và báo lỗi tiếng Việt `"Mật khẩu không đúng."`

#### Scenario: Unprotect without password is undoable
- GIVEN Sheet1 được bảo vệ không mật khẩu
- WHEN chạy `review.unprotectSheet`
- THEN bảo vệ được gỡ và undo khôi phục trạng thái bảo vệ

### Requirement: Protection XLSX round trip

Hệ thống SHALL nhập và xuất `sheetProtection`, `protectedRanges` và `workbookProtection` XLSX giữ nguyên cờ quyền tiếng Việt, vùng cho phép sửa và băm mật khẩu.

#### Scenario: Round trip keeps flags and edit ranges
- GIVEN trang tính bảo vệ có cờ chèn hàng bị cấm và một vùng cho phép sửa A1:A5
- WHEN lưu XLSX rồi mở lại
- THEN trạng thái bảo vệ, cờ và vùng cho phép sửa giữ nguyên
