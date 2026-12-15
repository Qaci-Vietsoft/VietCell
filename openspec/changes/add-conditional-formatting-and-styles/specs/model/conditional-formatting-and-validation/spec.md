## ADDED Requirements

### Requirement: Conditional formatting command adds validated rules with single-step undo

`home.conditionalFormat` SHALL thêm quy tắc định dạng có điều kiện (so sánh, văn bản, trống/lỗi, ngày, xếp hạng, trung bình, trùng/duy nhất, công thức, thang màu, thanh dữ liệu, bộ biểu tượng) cho vùng chọn trên trang tính. Quy tắc có công thức sai cú pháp hoặc ngưỡng không hợp lệ MUST bị từ chối bằng tiếng Việt trước khi ghi, và thao tác hoàn tác một bước.

#### Scenario: Add a Vietnamese text containment rule and undo
- GIVEN vùng A1:A5 chứa `"Hà Nội"`, `"Hà Nam"`, `"Ha Noi"`
- WHEN người dùng chạy `home.conditionalFormat` tìm chứa `"hà"` với mẫu tô đỏ nhạt
- THEN quy tắc được lưu ở `Sheet::cf_rules`, chỉ `"Hà Nội"` và `"Hà Nam"` khớp, và Ctrl+Z xóa quy tắc trong một bước

#### Scenario: Color scale validates stops and clamps percentages
- GIVEN vùng B1:B4 chứa các số từ 10 đến 40
- WHEN người dùng thêm thang màu 3 điểm với các mốc `min`, `percent: 50`, `max`
- THEN quy tắc thang màu được lưu với đủ 3 mốc màu hợp lệ

#### Scenario: Invalid formula rule is rejected in Vietnamese
- GIVEN vùng A1:A3 đang mở
- WHEN người dùng chạy `home.conditionalFormat` với công thức rỗng hoặc `"=C1>"`
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu công thức không hợp lệ và danh sách quy tắc không đổi

#### Scenario: Malformed color scale stops are rejected in Vietnamese
- GIVEN một trang tính đang mở
- WHEN người dùng thêm thang màu chỉ có 1 mốc hoặc mốc số nhận giá trị chữ
- THEN lệnh bị từ chối bằng tiếng Việt và không lưu quy tắc hỏng

### Requirement: Conditional rules are listed, reordered, edited, cleared and resolved without mutating cell styles

`home.manageRules` SHALL liệt kê, sửa, xóa và đổi thứ tự ưu tiên quy tắc; `home.clearRules` SHALL xóa quy tắc trên vùng chọn hoặc toàn trang tính. Phân giải quy tắc MUST kết hợp từng thuộc tính theo thứ tự ưu tiên, dừng khi gặp `stop_if_true`, và không thay đổi `StyleId` gốc của ô.

#### Scenario: Reordering rules changes winning fill without modifying stored style
- GIVEN ô A1 có nền vàng do người dùng đặt và chịu 2 quy tắc trùng nhau đặt nền đỏ và nền xanh
- WHEN người dùng dùng `home.manageRules` đẩy quy tắc nền xanh lên đầu rồi sau đó chạy `home.clearRules`
- THEN nền xanh thắng khi quy tắc còn hiệu lực và sau khi xóa quy tắc, A1 trở về đúng nền vàng ban đầu

#### Scenario: Stop-if-true halts lower-priority conditional rules
- GIVEN A1 khớp quy tắc 1 đặt chữ đậm có `stop_if_true = true` và quy tắc 2 đặt nền đỏ
- WHEN phân giải định dạng có điều kiện tại A1
- THEN A1 chỉ nhận chữ đậm từ quy tắc 1 và quy tắc 2 không được áp dụng

#### Scenario: Out-of-range rule index is rejected in Vietnamese
- GIVEN trang tính đang có 1 quy tắc ở vị trí 0
- WHEN người dùng chạy `home.manageRules` với `edit: 5`
- THEN lệnh bị từ chối với thông báo tiếng Việt `"Không tìm thấy quy tắc định dạng ở vị trí 5."` và quy tắc 0 giữ nguyên
