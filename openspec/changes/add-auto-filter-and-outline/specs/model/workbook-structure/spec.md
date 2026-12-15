## ADDED Requirements

### Requirement: Outline group and ungroup commands manage row and column hierarchy up to depth eight

`data.group` và `data.ungroup` SHALL thêm hoặc bớt nhóm phân cấp cho hàng hoặc cột trên `Outlines` (`crates/model/src/sheet/outline.rs`) trong giới hạn tối đa 8 tầng lồng nhau. Gỡ nhóm MUST hiện lại các hàng/cột chỉ bị ẩn bởi nhóm đó, giữ nguyên hàng/cột tự ẩn bằng tay, và từ chối bằng tiếng Việt khi vượt quá 8 tầng.

#### Scenario: Group rows and refuse exceeding depth limit in Vietnamese
- GIVEN trang tính đã có 8 nhóm hàng lồng nhau tại hàng 2:10
- WHEN người dùng chạy `data.group` tạo nhóm thứ 9 bao trùm hàng 2:10
- THEN lệnh bị từ chối với thông báo tiếng Việt nêu giới hạn tối đa 8 cấp phân cấp và cấu trúc nhóm không đổi

#### Scenario: Ungroup reveals group-hidden lines while preserving hand-hidden lines
- GIVEN nhóm hàng 2:5 đang thu gọn trong đó hàng 3 vốn bị ẩn bằng tay (`Hidden::ByHand`)
- WHEN người dùng chạy `data.ungroup` trên hàng 2:5
- THEN nhóm bị xóa, các hàng 2, 4, 5 hiện lại còn hàng 3 vẫn giữ ẩn

### Requirement: Detail collapse, expand, level visibility and outline settings preserve hidden state

`data.hideDetail`, `data.showDetail`, `data.showLevels` và `data.outlineSettings` SHALL thu gọn/mở rộng nhóm (giữ nguyên nhóm con tự thu gọn trước đó khi mở nhóm cha), lọc hiển thị theo cấp `1..8`, cấu hình vị trí dòng/cột tóm tắt (`summaryBelow`, `summaryRight`) và hoàn tác một bước.

#### Scenario: Expanding an outer group keeps an independently collapsed inner group hidden
- GIVEN nhóm ngoài hàng 2:7 chứa nhóm trong hàng 3:5 đang thu gọn riêng
- WHEN người dùng thu gọn nhóm ngoài rồi mở rộng lại nhóm ngoài bằng `data.showDetail`
- THEN hàng 2, 6, 7 hiện lại nhưng hàng 3:5 vẫn ở trạng thái thu gọn

#### Scenario: Show outline levels displays only up to chosen depth
- GIVEN bảng có 3 cấp nhóm hàng
- WHEN người dùng chạy `data.showLevels` với `rows = 1`
- THEN chỉ các dòng tóm tắt cấp 1 hiển thị và các dòng chi tiết cấp sâu hơn bị ẩn

#### Scenario: Invalid outline level is rejected in Vietnamese
- GIVEN một trang tính đang mở
- WHEN người dùng chạy `data.showLevels` với `rows = 0` hoặc thiếu cả `rows` lẫn `cols`
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu rõ tham số cấp hợp lệ từ 1 đến 8
