## ADDED Requirements

### Requirement: Grid renders merged ranges as a single cell and navigates past hidden merged cells

Lưới SHALL vẽ vùng gộp như một ô duy nhất bằng nội dung, nền và viền của ô góc trên-trái, không vẽ đường kẻ lưới chia bên trong vùng gộp. Click vào ô bất kỳ trong vùng gộp SHALL chọn cả vùng gộp và đặt ô góc trên-trái làm ô hoạt động.

#### Scenario: Clicking inside a merged range selects the whole merge
- GIVEN A1:C1 là vùng gộp hiển thị `"Báo cáo"`
- WHEN người dùng click vào ô B1 trên lưới
- THEN vùng chọn là A1:C1 và ô hoạt động là A1

#### Scenario: Arrow navigation skips across merged span
- GIVEN A1:C1 là vùng gộp và ô hoạt động là A1
- WHEN người dùng nhấn phím mũi tên phải
- THEN ô hoạt động chuyển sang D1

### Requirement: Grid and ribbon render rotation, indent, shrink to fit, double underline and border presets in Vietnamese

Lưới SHALL vẽ chữ xoay góc, chữ thụt lề, chữ thu nhỏ vừa ô khi `shrink` bật, gạch chân đôi, gạch ngang và mọi kiểu viền (kể cả viền chéo và nét đôi) đúng với dấu tiếng Việt. Ribbon Home SHALL cung cấp điều khiển căn dọc, thụt lề, xoay chữ, gộp ô và menu mẫu viền bằng tiếng Việt.

#### Scenario: Rotated Vietnamese header renders without clipping tone marks
- GIVEN B2 chứa `"Quý 1"` với góc xoay 45 độ
- WHEN lưới vẽ ô B2
- THEN văn bản hiển thị nghiêng 45 độ kèm đầy đủ dấu tiếng Việt

#### Scenario: Border menu and orientation menu run registered commands
- GIVEN giao diện tiếng Việt đang mở với vùng B2:D4 được chọn
- WHEN người dùng chọn mẫu viền `"Viền ngoài"` hoặc góc xoay `"Xoay ngược chiều kim đồng hồ"` từ ribbon Home
- THEN nút gọi đúng lệnh `home.borders` hoặc `home.orientation` và cập nhật lưới ngay
