## ADDED Requirements

### Requirement: Trace precedents and dependents

Hệ thống SHALL trả về vùng tiền lệ trực tiếp qua `formulas.tracePrecedents`, ô phụ thuộc trực tiếp qua `formulas.traceDependents` và chuỗi lỗi qua `formulas.traceError`, không đổi dữ liệu hay undo và báo thông báo tiếng Việt khi không có liên kết.

#### Scenario: Precedents of a formula
- GIVEN C1 chứa `=A1+B1`
- WHEN chạy `formulas.tracePrecedents` trên C1
- THEN kết quả gồm A1 và B1

#### Scenario: Dependents of a value
- GIVEN A1 là giá trị, C1 là `=A1+B1`, D1 là `=A1*2`
- WHEN chạy `formulas.traceDependents` trên A1
- THEN kết quả gồm C1 và D1

#### Scenario: Cell without links
- GIVEN F9 là giá trị không được tham chiếu
- WHEN chạy `formulas.traceDependents` trên F9
- THEN kết quả rỗng và thông báo tiếng Việt `"Ô không có ô phụ thuộc."`

#### Scenario: Cross-sheet precedents
- GIVEN C1 chứa `='Số liệu'!A1+1`
- WHEN chạy `formulas.tracePrecedents` trên C1
- THEN kết quả gồm `'Số liệu'!A1` kèm tên trang tính tiếng Việt

### Requirement: Show Formulas mode

Hệ thống SHALL hiển thị chuỗi công thức theo cú pháp locale đang chọn (`;` và `,` dưới `vi-VN`) thay cho giá trị khi `formulas.showFormulas` bật, mà không làm đổi giá trị tính toán.

#### Scenario: Toggle on under vi-VN
- GIVEN C1 chứa công thức `=SUM(A1;B1)` dưới locale `vi-VN` có giá trị 3
- WHEN bật `formulas.showFormulas`
- THEN C1 hiển thị `=SUM(A1;B1)` và giá trị tính toán vẫn là 3

#### Scenario: Toggle off restores values
- GIVEN Show Formulas đang bật
- WHEN tắt `formulas.showFormulas`
- THEN C1 hiển thị lại 3

### Requirement: Error checking

Hệ thống SHALL liệt kê các ô lỗi và tham chiếu vòng qua `formulas.errorChecking` theo thứ tự hàng rồi cột, kèm giải thích tiếng Việt cho từng mã lỗi.

#### Scenario: Divide by zero explanation
- GIVEN A1 chứa `=1/0`
- WHEN chạy `formulas.errorChecking`
- THEN kết quả có A1 với mã `#DIV/0!` và giải thích tiếng Việt `"Công thức chia cho 0 hoặc ô trống."`

#### Scenario: Sheet without errors
- GIVEN trang tính không có ô lỗi
- WHEN chạy `formulas.errorChecking`
- THEN kết quả rỗng và báo `"Không tìm thấy lỗi."`

### Requirement: Evaluate formula step by step

Hệ thống SHALL đánh giá từng biểu thức con qua `formulas.evaluateFormula` theo thứ tự tính toán không tác dụng phụ, hiển thị công thức theo locale và báo lỗi tiếng Việt khi ô không chứa công thức.

#### Scenario: Two-step evaluation
- GIVEN C1 chứa `=(A1+B1)*2` với A1 = 1, B1 = 2
- WHEN chạy `formulas.evaluateFormula` trên C1
- THEN các bước lần lượt là `=(1+2)*2`, `=3*2`, `6`

#### Scenario: Cell without formula
- GIVEN A1 là giá trị 5
- WHEN chạy `formulas.evaluateFormula` trên A1
- THEN lệnh báo lỗi tiếng Việt `"Ô không chứa công thức."`

### Requirement: Watch window

Hệ thống SHALL thêm, xóa và liệt kê ô theo dõi qua `formulas.watchWindow` (kể cả trang tính tên tiếng Việt), tự cập nhật giá trị hiển thị theo locale sau mỗi lần tính lại mà không tạo bước undo.

#### Scenario: Watched value updates
- GIVEN ô `'Số liệu'!B2` đang được theo dõi với giá trị 5
- WHEN B2 đổi thành 8
- THEN `formulas.watchWindow` trả về giá trị 8

#### Scenario: Remove watch
- GIVEN B2 đang được theo dõi
- WHEN chạy `formulas.watchWindow` với `remove` cho B2
- THEN B2 biến mất khỏi danh sách

#### Scenario: Duplicate watch
- GIVEN B2 đã được theo dõi
- WHEN chạy `formulas.watchWindow` với `add` cho B2
- THEN danh sách không thêm bản trùng
