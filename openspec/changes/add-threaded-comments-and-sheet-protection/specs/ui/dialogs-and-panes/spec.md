## ADDED Requirements

### Requirement: Comments pane and protection dialogs in Vietnamese

Giao diện SHALL cung cấp ngăn "Bình luận" (`review.showComments`) và hộp thoại "Bảo vệ trang tính", "Cho phép sửa vùng" bằng tiếng Việt, đạt chuẩn AccessKit, thao tác được bằng bàn phím và chỉ gọi lớp lệnh đã đăng ký.

#### Scenario: Reply in comments pane
- GIVEN ô B2 có bình luận và ngăn Bình luận đang mở
- WHEN người dùng nhập `"Đã xử lý"` và nhấn "Trả lời"
- THEN phản hồi được thêm vào luồng qua `review.replyComment` và undo tăng 1 bước

#### Scenario: Protect sheet dialog with mismatched confirmation
- GIVEN hộp thoại "Bảo vệ trang tính" đang mở
- WHEN nhập mật khẩu `"abc"` và xác nhận `"abd"` rồi nhấn "Đồng ý"
- THEN hộp thoại vẫn mở và hiển thị `"Mật khẩu xác nhận không khớp."`

#### Scenario: Cancel dialog
- GIVEN hộp thoại "Bảo vệ trang tính" đang mở
- WHEN nhấn `Escape`
- THEN trang tính không bị bảo vệ và lịch sử undo không đổi
