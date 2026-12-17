# Delta cho engine/editing-operations

## ADDED Requirements

### Requirement: Hộp thoại Dán đặc biệt mở được từ bàn phím, menu và ribbon

Hệ thống SHALL mở hộp thoại Dán đặc biệt bằng Ctrl+Alt+V, bằng menu chuột phải của lưới và
bằng nút ở nhóm Clipboard của tab Home. Mỗi lựa chọn trong hộp thoại SHALL chạy lệnh
`edit.pasteSpecial` với đúng tham số đã chọn, và một lần dán SHALL là một bước hoàn tác.

#### Scenario: Dán chỉ giá trị bằng bàn phím
- GIVEN A1 chứa `=1+1` và người dùng đã sao chép A1
- WHEN người dùng chọn C1, nhấn Ctrl+Alt+V, chọn "Giá trị" và xác nhận
- THEN C1 chứa số 2 và không có công thức

#### Scenario: Hoàn tác một lần trả lại toàn bộ vùng
- GIVEN người dùng dán đặc biệt kiểu "Nhân" một vùng 3 x 3 lên ô có số
- WHEN người dùng hoàn tác một lần
- THEN cả 9 ô trở về giá trị trước khi dán

#### Scenario: Chưa sao chép gì
- GIVEN clipboard nội bộ và clipboard hệ thống đều trống
- WHEN người dùng nhấn Ctrl+Alt+V
- THEN hệ thống không thay đổi ô nào và báo chưa có nội dung để dán

### Requirement: Nguồn văn bản từ ứng dụng khác chỉ dán được giá trị

Khi nội dung dán chỉ là văn bản lấy từ clipboard hệ thống, hệ thống SHALL chỉ cho chọn biến
thể "Giá trị" (có thể kèm đổi chiều và bỏ qua ô trống), và SHALL hiện các biến thể còn lại ở
trạng thái không khả dụng kèm lý do.

#### Scenario: Văn bản từ ứng dụng khác
- GIVEN clipboard hệ thống chứa văn bản "1\t2" và clipboard nội bộ trống
- WHEN người dùng mở hộp thoại Dán đặc biệt
- THEN chỉ "Giá trị" chọn được, và "Định dạng" hiện bị khóa với lý do nguồn không có định dạng
