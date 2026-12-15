## ADDED Requirements

### Requirement: Grid renders conditional formatting visuals and table banding in documented layer order

Lưới SHALL vẽ hiệu ứng định dạng có điều kiện (nền, chữ, viền, thanh dữ liệu, thang màu, bộ biểu tượng) và sọc bảng trên vùng nhìn thấy theo thứ tự lớp phủ đã quy định, không làm che mất nội dung ô hoặc đường viền ô đang chọn và hiển thị rõ ràng với văn bản tiếng Việt.

#### Scenario: Data bar draws proportionally including negative axis
- GIVEN vùng A1:A4 chứa `-50, 0, 50, 100` được gắn quy tắc `dataBar`
- WHEN lưới vẽ vùng A1:A4
- THEN thanh của `100` dài gấp đôi `50`, thanh của `-50` vẽ ngược phía qua trục âm và số vẫn đọc được

#### Scenario: Table outer frame follows hidden or filtered rows
- GIVEN bảng A1:C5 có hàng 5 đang bị ẩn
- WHEN lưới vẽ bảng A1:C5
- THEN viền dưới của bảng được vẽ ở hàng 4 là hàng cuối cùng đang hiển thị

### Requirement: Styles galleries and conditional formatting dialogs display Vietnamese labels while dispatching canonical keys

Ribbon Home > Styles SHALL hiển thị thư viện Cell Styles, thư viện Format as Table và menu/hộp thoại Conditional Formatting với nhãn tiếng Việt đầy đủ, nhưng gửi khóa định danh chuẩn (`"Heading 1"`, `"TableStyleMedium2"`, `"cellIs"`) vào lệnh đã đăng ký.

#### Scenario: Selecting a Vietnamese-labelled cell style swatch dispatches canonical key
- GIVEN giao diện tiếng Việt đang mở thư viện Kiểu ô trên ribbon Home
- WHEN người dùng chọn mục `"Tiêu đề 1"`
- THEN giao diện gọi `home.cellStyle` với `name = "Heading 1"` và ô đang chọn áp dụng đúng kiểu đó

#### Scenario: Creating a conditional rule with incomplete formula disables confirmation
- GIVEN hộp thoại `"Quy tắc định dạng mới"` đang mở ở chế độ công thức
- WHEN ô nhập công thức đang để trống
- THEN nút xác nhận bị vô hiệu hóa với chú giải AccessKit tiếng Việt cho đến khi người dùng nhập công thức hợp lệ
