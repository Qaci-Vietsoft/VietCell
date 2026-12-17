# Delta cho engine/editing-operations

## ADDED Requirements

### Requirement: Đi tới một ô, vùng hoặc tên vùng

Lệnh `edit.goTo` SHALL nhận một tham chiếu ô, một vùng, một vùng có tên trang tính hoặc một tên
vùng đã đặt, SHALL kích hoạt trang tính chứa nó và chọn đúng ô hoặc vùng đó. Ctrl+G và F5 SHALL
mở hộp thoại nhập. Một đích không hợp lệ SHALL bị từ chối và vùng chọn giữ nguyên.

#### Scenario: Đi tới tên vùng trên trang tính khác
- GIVEN tên vùng DoanhThu trỏ tới 'Tổng hợp'!B2:B13 và đang ở trang tính "Dữ liệu"
- WHEN người dùng nhấn Ctrl+G, gõ "DoanhThu" và xác nhận
- THEN trang tính "Tổng hợp" được kích hoạt và vùng chọn là B2:B13

#### Scenario: Đi tới ô bằng F5
- GIVEN một trang tính bất kỳ
- WHEN người dùng nhấn F5, gõ "X200" và xác nhận
- THEN ô hiện tại là X200 và lưới cuộn để thấy ô đó

#### Scenario: Đích không tồn tại
- GIVEN không có tên vùng "KhongCo"
- WHEN người dùng đi tới "KhongCo"
- THEN vùng chọn không đổi và hệ thống báo tham chiếu hoặc tên không hợp lệ

### Requirement: Đi tới mục đặc biệt chọn các ô theo loại

Lệnh `edit.goToSpecial` SHALL chọn, trong vùng chọn hiện tại hoặc trong vùng đã dùng của trang
tính khi vùng chọn chỉ là một ô, mọi ô thuộc loại được chọn: ô trống, hằng số, công thức, ô lỗi,
ô có ghi chú. Lệnh SHALL cũng chọn được vùng dữ liệu hiện tại và ô cuối cùng đã dùng. Khi không
có ô nào khớp, lệnh SHALL giữ nguyên vùng chọn và báo không tìm thấy ô nào.

#### Scenario: Chọn mọi ô trống trong bảng
- GIVEN A1:B4 có dữ liệu trừ A3 và B2 trống, và vùng chọn là A1:B4
- WHEN người dùng chọn "Đi tới mục đặc biệt" > "Ô trống"
- THEN vùng chọn gồm đúng hai ô A3 và B2

#### Scenario: Chọn ô công thức trên cả trang tính
- GIVEN C5 và D9 có công thức, các ô khác là hằng số, và vùng chọn là một ô
- WHEN người dùng chọn "Công thức"
- THEN vùng chọn gồm đúng C5 và D9

#### Scenario: Không có ô nào khớp
- GIVEN vùng chọn A1:A3 chỉ chứa hằng số
- WHEN người dùng chọn "Ô lỗi"
- THEN vùng chọn không đổi và hệ thống báo không tìm thấy ô nào

#### Scenario: Ô cuối cùng đã dùng
- GIVEN dữ liệu xa nhất nằm ở hàng 40 và cột F
- WHEN người dùng chọn "Ô cuối cùng"
- THEN ô hiện tại là F40

#### Scenario: Chạy từ tự động hóa
- GIVEN một sổ tính mở qua dòng lệnh
- WHEN tự động hóa chạy `edit.goToSpecial kind=blanks`
- THEN kết quả trả về danh sách vùng đã chọn giống như khi thao tác trên giao diện
