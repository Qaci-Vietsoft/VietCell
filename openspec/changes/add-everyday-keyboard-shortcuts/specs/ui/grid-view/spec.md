# Delta cho ui/grid-view

## ADDED Requirements

### Requirement: Phím nhập nhanh khi ở ô hoặc đang sửa ô

Hệ thống SHALL nhập ngày hôm nay bằng Ctrl+; và giờ hiện tại bằng Ctrl+Shift+; theo định dạng của
locale đang dùng. Khi đang sửa ô, Alt+Enter SHALL chèn một dấu xuống dòng tại con trỏ thay vì
xác nhận ô, và F4 SHALL luân phiên tham chiếu tại con trỏ qua `A1`, `$A$1`, `A$1`, `$A1`.

#### Scenario: Ctrl+; nhập ngày theo vi-VN
- GIVEN locale vi-VN, ngày hệ thống là 17/12/2026 và A1 đang được chọn
- WHEN người dùng nhấn Ctrl+;
- THEN ô đang sửa có "17/12/2026", và sau khi nhấn Enter, A1 là một giá trị ngày hiển thị 17/12/2026

#### Scenario: Alt+Enter xuống dòng trong ô
- GIVEN người dùng đang sửa A1 và đã gõ "Họ tên"
- WHEN người dùng nhấn Alt+Enter, gõ "Lớp", rồi nhấn Enter
- THEN A1 chứa "Họ tên" và "Lớp" trên hai dòng, và vùng chọn chuyển xuống A2

#### Scenario: F4 luân phiên tham chiếu
- GIVEN người dùng đang sửa `=SUM(B2:B5)` và con trỏ nằm trong `B2`
- WHEN người dùng nhấn F4 hai lần
- THEN công thức đang sửa là `=SUM(B$2:B5)`

#### Scenario: F4 ngoài tham chiếu không đổi gì
- GIVEN người dùng đang sửa văn bản "abc" không phải công thức
- WHEN người dùng nhấn F4
- THEN nội dung đang sửa vẫn là "abc"

### Requirement: Phím chọn vùng và chuyển trang tính

Ctrl+A SHALL chọn vùng dữ liệu liền kề quanh ô hiện tại; nhấn Ctrl+A lần nữa, hoặc nhấn khi ô
hiện tại không thuộc vùng dữ liệu nào, SHALL chọn cả trang tính. Ctrl+Space SHALL chọn cả cột
và Shift+Space SHALL chọn cả hàng của vùng chọn. Ctrl+PageDown và Ctrl+PageUp SHALL kích hoạt
trang tính hiện được kế tiếp và trước đó, và SHALL dừng ở trang tính đầu và cuối.

#### Scenario: Ctrl+A chọn vùng dữ liệu rồi cả trang tính
- GIVEN A1:C4 có dữ liệu liền nhau và ô hiện tại là B2
- WHEN người dùng nhấn Ctrl+A một lần, rồi thêm lần nữa
- THEN lần đầu vùng chọn là A1:C4, lần sau vùng chọn là cả trang tính

#### Scenario: Ctrl+PageDown bỏ qua trang tính ẩn
- GIVEN sổ tính có các trang "Tháng 1", "Tháng 2" (ẩn), "Tháng 3" và đang ở "Tháng 1"
- WHEN người dùng nhấn Ctrl+PageDown
- THEN trang tính đang mở là "Tháng 3"

#### Scenario: Ctrl+PageDown ở trang cuối
- GIVEN đang ở trang tính cuối cùng
- WHEN người dùng nhấn Ctrl+PageDown
- THEN vẫn ở trang tính đó và không báo lỗi

### Requirement: Phím tắt lệnh chạy lệnh đã đăng ký

Mỗi phím tắt sau SHALL chạy đúng lệnh đã đăng ký trên vùng chọn: Ctrl+9 và Ctrl+0 ẩn hàng và
cột; Ctrl+Shift+9 và Ctrl+Shift+0 hiện lại; Ctrl+Plus và Ctrl+Minus chèn và xóa hàng hoặc cột khi
vùng chọn là trọn hàng hoặc trọn cột; Alt+= chạy AutoSum; Ctrl+T tạo bảng; Ctrl+Shift+4 và
Ctrl+Shift+5 áp định dạng tiền tệ và phần trăm. Mọi phím tắt SHALL được liệt kê trong
`docs/keyboard-shortcuts.md`.

#### Scenario: Ctrl+9 ẩn hàng đang chọn
- GIVEN hàng 3 đến 4 đang được chọn
- WHEN người dùng nhấn Ctrl+9
- THEN hàng 3 và 4 bị ẩn, và hoàn tác một lần hiện lại cả hai

#### Scenario: Ctrl+Minus trên vùng không trọn hàng
- GIVEN vùng chọn là B2:C3
- WHEN người dùng nhấn Ctrl+Minus
- THEN không hàng hay cột nào bị xóa và hệ thống báo cần chọn trọn hàng hoặc trọn cột

#### Scenario: Alt+= tính tổng phía trên
- GIVEN A1:A3 chứa 1, 2, 3 và ô hiện tại là A4
- WHEN người dùng nhấn Alt+= rồi Enter
- THEN A4 chứa `=SUM(A1:A3)` và hiển thị 6

#### Scenario: Bảng phím tắt khớp với phím đã cài
- GIVEN `docs/keyboard-shortcuts.md`
- WHEN test đối chiếu bảng này với các phím tắt mà giao diện xử lý
- THEN mọi phím trong tài liệu đều được xử lý và mọi phím được xử lý đều có trong tài liệu
