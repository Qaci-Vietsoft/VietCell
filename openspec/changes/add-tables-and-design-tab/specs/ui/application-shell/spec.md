## ADDED Requirements

### Requirement: Table Design contextual tab in Vietnamese

Giao diện ribbon SHALL hiển thị tab ngữ cảnh "Thiết kế bảng" bằng tiếng Việt khi ô đang chọn nằm trong bảng, gồm tên bảng, Hàng tiêu đề, Hàng tổng, Xen kẽ hàng/cột, Cột đầu/cuối, đổi kích thước, chuyển về vùng và bộ sưu tập kiểu bảng; mỗi điều khiển gọi lệnh `table.*` tương ứng.

#### Scenario: Toggle Total Row
- GIVEN ô B3 nằm trong bảng `Bang1`
- WHEN bật "Hàng tổng" trong tab Thiết kế bảng
- THEN một hàng tổng được thêm dưới bảng qua `table.totalRow` và có thể hoàn tác một bước

#### Scenario: Tab hidden outside a table
- GIVEN ô H20 không thuộc bảng nào
- WHEN ô H20 được chọn
- THEN tab "Thiết kế bảng" không hiển thị
