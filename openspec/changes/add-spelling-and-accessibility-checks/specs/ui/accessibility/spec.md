## ADDED Requirements

### Requirement: Accessibility checker command reports workbook accessibility issues in Vietnamese
`review.checkAccessibility` SHALL quét toàn sổ làm việc để tìm ảnh, hình khối hoặc biểu đồ thiếu alt text, ô gộp và trang tính mang tên mặc định, trả về danh sách có tên sheet, vị trí và mô tả tiếng Việt mà không sửa dữ liệu.

#### Scenario: Checker finds missing alt text, merged cells and default sheet names
- GIVEN sổ làm việc có sheet tên `"Sheet1"` chứa một ảnh thiếu alt text và một vùng ô gộp A1:B1
- WHEN người dùng chạy `review.checkAccessibility`
- THEN kết quả liệt kê đủ ba vấn đề với tên `"Sheet1"`, mã đối tượng/số lượng và mô tả bằng tiếng Việt

#### Scenario: Accessible sheet returns no issues
- GIVEN sổ làm việc có sheet tên `"Báo cáo Q1"`, không có ô gộp và mọi ảnh, hình khối, biểu đồ đều có alt text
- WHEN người dùng chạy `review.checkAccessibility`
- THEN kết quả trả về danh sách rỗng và thông báo đạt kiểm tra bằng tiếng Việt

### Requirement: Proofing, statistics and accessibility dialogs operate in Vietnamese by keyboard
Giao diện SHALL cung cấp hộp thoại Kiểm tra chính tả (`F7`), Thống kê sổ làm việc và Kiểm tra khả năng truy cập hoàn toàn bằng tiếng Việt, điều hướng và đóng/xác nhận được bằng bàn phím với vai trò và thông báo AccessKit.

#### Scenario: Keyboard user completes spelling correction dialog
- GIVEN hộp thoại Kiểm tra chính tả mở bằng phím `F7` đang hiển thị từ sai ở ô B2
- WHEN người dùng dùng `Tab` chọn gợi ý và nhấn `Enter` vào nút `"Thay thế"`
- THEN ô B2 được cập nhật qua `review.changeSpelling`, màn hình đọc thông báo kết quả và `Escape` trả tiêu điểm về lưới
