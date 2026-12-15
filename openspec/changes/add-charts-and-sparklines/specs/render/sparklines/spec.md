## ADDED Requirements

### Requirement: Sparkline group insertion validates source and destination shapes

Lệnh `sparkline.insert` SHALL tạo nhóm sparkline khi vùng nguồn và vùng đích có số hàng hoặc cột khớp nhau; ngược lại lệnh SHALL bị từ chối.

#### Scenario: One sparkline per source row
- GIVEN vùng nguồn B2:G4 (3 hàng) và vùng đích H2:H4
- WHEN người dùng chạy `sparkline.insert` kiểu đường
- THEN H2, H3, H4 mỗi ô có một sparkline vẽ dữ liệu của hàng tương ứng và undo xoá cả nhóm trong một bước

#### Scenario: Mismatched shapes are rejected in Vietnamese
- GIVEN vùng nguồn B2:G4 (3 hàng) và vùng đích H2:H3 (2 ô)
- WHEN người dùng chạy `sparkline.insert`
- THEN lệnh bị từ chối, không tạo sparkline và hiển thị lỗi tiếng Việt `"Vùng đích không khớp với số dòng của vùng dữ liệu"`

#### Scenario: Destination overlapping the source is rejected
- GIVEN vùng nguồn B2:G4 và vùng đích G2:G4 nằm trong vùng nguồn
- WHEN người dùng chạy `sparkline.insert`
- THEN lệnh bị từ chối với lỗi tiếng Việt và sổ làm việc không đổi

### Requirement: Sparkline clear removes only the selected group cells

`sparkline.clear` SHALL xoá sparkline của các ô đích đang chọn mà không đổi giá trị ô; ô không có sparkline SHALL được bỏ qua.

#### Scenario: Clear leaves cell values intact
- GIVEN H2 có sparkline và giá trị `"Xu hướng"`
- WHEN người dùng chạy `sparkline.clear` trên H2
- THEN sparkline biến mất, H2 vẫn là `"Xu hướng"` và undo khôi phục sparkline

#### Scenario: Clear on a cell without sparkline is a no-op
- GIVEN ô J2 không có sparkline
- WHEN người dùng chạy `sparkline.clear` trên J2
- THEN lệnh thành công, không thêm bước undo và không báo lỗi
