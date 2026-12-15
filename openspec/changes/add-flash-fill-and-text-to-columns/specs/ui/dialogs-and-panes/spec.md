## ADDED Requirements

### Requirement: Text to Columns dialog and Flash Fill preview in Vietnamese

Giao diện SHALL cung cấp hộp thoại "Chuyển văn bản thành cột" và xem trước điền theo mẫu (`Ctrl+E`) bằng tiếng Việt, đạt chuẩn AccessKit, thao tác bằng bàn phím và chỉ gọi lớp lệnh đã đăng ký.

#### Scenario: Apply after preview
- GIVEN người dùng chọn A1:A10 và mở hộp thoại, chọn dấu phân tách `;`
- WHEN xem trước đúng và nhấn "Hoàn tất"
- THEN dữ liệu được tách qua `data.textToColumns` và undo tăng 1 bước

#### Scenario: Cancel keeps data
- GIVEN hộp thoại đang mở
- WHEN nhấn "Hủy" hoặc `Escape`
- THEN không ô nào thay đổi và lịch sử undo không đổi

#### Scenario: Flash Fill shortcut shows preview
- GIVEN B2 có một ví dụ và A3:A10 có dữ liệu nguồn
- WHEN người dùng nhấn `Ctrl+E`
- THEN các giá trị đề xuất hiển thị xem trước và chỉ ghi qua `data.flashFill` khi nhấn `Enter`

#### Scenario: Flash Fill failure message
- GIVEN mẫu không nhất quán
- WHEN nhấn `Ctrl+E`
- THEN hiển thị `"Không tìm thấy mẫu nhất quán để điền."` và không ghi dữ liệu
