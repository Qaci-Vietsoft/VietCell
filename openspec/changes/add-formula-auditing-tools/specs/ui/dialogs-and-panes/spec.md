## ADDED Requirements

### Requirement: Auditing dialogs and Watch Window in Vietnamese

Giao diện SHALL cung cấp hộp thoại "Kiểm tra lỗi", "Đánh giá công thức" và ngăn "Cửa sổ theo dõi" bằng tiếng Việt, đạt chuẩn AccessKit, thao tác bằng bàn phím và chỉ gọi lớp lệnh đã đăng ký.

#### Scenario: Error Checking navigates to next error
- GIVEN A1 và C3 chứa công thức lỗi
- WHEN mở "Kiểm tra lỗi" và nhấn "Lỗi tiếp theo"
- THEN ô đang chọn chuyển sang lỗi kế và hiển thị giải thích tiếng Việt

#### Scenario: Evaluate Formula dialog steps
- GIVEN C1 chứa `=(A1+B1)*2`
- WHEN mở "Đánh giá công thức" và nhấn "Đánh giá" hai lần
- THEN biểu thức hiển thị lần lượt `=(1+2)*2` rồi `=3*2`

#### Scenario: Watch Window add from selection
- GIVEN ô B2 đang được chọn
- WHEN nhấn "Thêm ô theo dõi"
- THEN B2 xuất hiện trong ngăn qua `formulas.watchWindow` với trang tính, địa chỉ, giá trị và công thức

#### Scenario: Close dialog with Escape
- GIVEN hộp thoại "Kiểm tra lỗi" đang mở
- WHEN nhấn `Escape`
- THEN hộp thoại đóng và dữ liệu không đổi
