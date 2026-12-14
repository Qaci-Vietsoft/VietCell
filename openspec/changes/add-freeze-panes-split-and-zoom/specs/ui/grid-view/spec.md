## ADDED Requirements

### Requirement: View options, freeze panes, split and zoom are registered commands with Vietnamese UI

Hệ thống SHALL cung cấp các lệnh `view.freezeTopRow`, `view.freezeFirstColumn`, `view.freezePanes`, `view.unfreezePanes`, `view.split`, `view.gridlines`, `view.headings`, `view.zoom`, `view.zoom100` qua `Session::execute`. Đóng băng và ẩn/hiện lưới tiêu đề lưu theo trang tính; Zoom giữ trong `10%–400%` không đổi kích thước lưu và báo lỗi tiếng Việt nếu vượt biên.

#### Scenario: Freeze top row keeps row 1 visible while scrolling down
- GIVEN trang tính có dữ liệu ở hàng 1 và hàng 50
- WHEN người dùng gọi `view.freezeTopRow` rồi cuộn xuống hàng 50
- THEN hàng 1 vẫn hiển thị cố định ở mép trên lưới trong khi hàng 50 hiển thị bên dưới
- AND gọi `view.unfreezePanes` trả lưới về một vùng cuộn bình thường

#### Scenario: Toggle gridlines and headings updates display per sheet
- GIVEN trang tính đang hiển thị đường lưới và tiêu đề hàng/cột
- WHEN người dùng tắt `view.gridlines` và `view.headings`
- THEN lưới ẩn đường kẻ ô và tiêu đề A/B/C, 1/2/3 trên trang tính đó, vẫn giữ nguyên dữ liệu ô

#### Scenario: Zoom scales within 10 to 400 percent and rejects invalid values
- GIVEN trang tính đang mở ở mức zoom mặc định `100%`
- WHEN người dùng đặt `view.zoom` thành `150` rồi kiểm tra độ rộng cột A trong model
- THEN lưới hiển thị theo tỷ lệ `150%` và độ rộng cột A lưu trong model không đổi
- AND đặt `view.zoom` ngoài khoảng `10..=400` bị từ chối với thông báo tiếng Việt
