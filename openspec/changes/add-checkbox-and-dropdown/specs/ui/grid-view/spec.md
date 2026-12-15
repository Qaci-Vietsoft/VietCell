## ADDED Requirements

### Requirement: Grid renders and operates checkbox and dropdown list cells in Vietnamese

Lưới tính SHALL vẽ ô checkbox dưới dạng hộp kiểm có trạng thái chọn/bỏ chọn rõ ràng (đạt chuẩn tương phản và nhãn AccessKit tiếng Việt) và cho phép click hoặc nhấn `Space` để chuyển đổi qua `cell.toggleCheckbox`. Với ô có quy tắc danh sách (`data.validation`), lưới SHALL hiển thị nút mũi tên dropdown tại ô đang chọn, mở danh sách lựa chọn bằng chuột hoặc bàn phím (`Alt+Down`), và ghi giá trị đã chọn qua lệnh đã đăng ký.

#### Scenario: Clicking a checkbox cell toggles state via command layer
- GIVEN ô B2 hiển thị checkbox chưa chọn trên lưới
- WHEN người dùng click chuột trái vào ô checkbox B2
- THEN B2 chuyển sang trạng thái đã chọn, lịch sử undo tăng 1 bước và không mở trình soạn thảo văn bản

#### Scenario: Selecting an item from a list dropdown writes Vietnamese text
- GIVEN ô D2 có quy tắc danh sách gồm `["Giỏi", "Khá", "Trung bình"]`
- WHEN người dùng chọn ô D2, mở nút dropdown và chọn `"Giỏi"`
- THEN ô D2 nhận giá trị `"Giỏi"`, danh sách đóng lại và có thể hoàn tác một bước

#### Scenario: Invalid manual entry on blocking list rule is rejected in Vietnamese
- GIVEN ô D2 có quy tắc danh sách chặn với các giá trị `["Giỏi", "Khá"]`
- WHEN người dùng nhập `"Không hợp lệ"` vào D2 và nhấn Enter
- THEN hệ thống từ chối ghi giá trị, giữ nguyên giá trị cũ của D2 và hiển thị thông báo lỗi bằng tiếng Việt
