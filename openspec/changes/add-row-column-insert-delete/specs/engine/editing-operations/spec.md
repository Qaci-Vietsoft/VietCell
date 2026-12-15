## ADDED Requirements

### Requirement: Row and column insert and delete commands shift sheet state atomically

Hệ thống SHALL cung cấp các lệnh `row.insert`, `row.delete`, `column.insert`, `column.delete` để chèn/xóa hàng cột tại vị trí chỉ định. Thao tác SHALL dịch chuyển ô, liên kết, ghi chú, kích thước hàng cột và cập nhật tham chiếu công thức (`#REF!` cho ô bị xóa), hoàn tác một bước và báo lỗi tiếng Việt khi sai biên.

#### Scenario: Insert row shifts cells, notes and formulas in one undo step
- GIVEN ô A2 có giá trị `10`, ô A3 có ghi chú `"Ghi chú 3"` và ô B3 có công thức `=A2*2`
- WHEN người dùng gọi `row.insert` tại hàng `2` với `count = 1`
- THEN giá trị `10` chuyển xuống A3, ghi chú chuyển xuống A4, công thức ở B4 cập nhật thành `=A3*2`
- AND Ctrl+Z một lần khôi phục toàn bộ vị trí, ghi chú và công thức ban đầu

#### Scenario: Delete referenced column turns broken references into reference error
- GIVEN ô A1 có `5`, ô B1 có `7` và ô C1 có công thức `=A1+B1`
- WHEN người dùng gọi `column.delete` tại cột `B` với `count = 1`
- THEN C1 dịch về B1 với công thức chứa lỗi tham chiếu `#REF!`
- AND các công thức không tham chiếu cột B vẫn tính đúng sau dịch chuyển

#### Scenario: Out-of-bounds insert or delete count is rejected in Vietnamese
- GIVEN một trang tính đang mở
- WHEN người dùng gọi `row.insert` với `at = 0` hoặc `count = 0`
- THEN lệnh bị từ chối với thông báo lỗi bằng tiếng Việt và dữ liệu trang tính không đổi
