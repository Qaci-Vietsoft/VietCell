## ADDED Requirements

### Requirement: Format as Table dialog in Vietnamese

Giao diện SHALL cung cấp hộp thoại "Định dạng thành bảng" bằng tiếng Việt (nhãn AccessKit và điều hướng bàn phím đầy đủ) cho phép chọn kiểu, xác nhận vùng và tùy chọn "Bảng có hàng tiêu đề", rồi gọi `insert.table` hoặc `home.formatAsTable` qua lớp lệnh.

#### Scenario: Confirm dialog creates styled table
- GIVEN người dùng chọn A1:C5 và mở "Định dạng thành bảng"
- WHEN chọn một kiểu bảng, bật "Bảng có hàng tiêu đề" và nhấn "Đồng ý"
- THEN bảng được tạo với kiểu đã chọn, nút lọc hiện ở hàng tiêu đề và undo tăng 1 bước

#### Scenario: Cancel leaves sheet unchanged
- GIVEN hộp thoại đang mở với vùng A1:C5
- WHEN nhấn "Hủy" hoặc `Escape`
- THEN không có bảng nào được tạo và lịch sử undo không đổi

#### Scenario: Invalid range shows Vietnamese error
- GIVEN người dùng nhập vùng `A1:` trong hộp thoại
- WHEN nhấn "Đồng ý"
- THEN hộp thoại vẫn mở và hiển thị `"Vùng dữ liệu không hợp lệ."`
