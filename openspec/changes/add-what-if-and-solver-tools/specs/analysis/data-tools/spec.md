## ADDED Requirements

### Requirement: Descriptive statistics command summarises numeric ranges

`analysis.describe` SHALL tạo bảng gồm số lượng, trung bình, độ lệch chuẩn mẫu, nhỏ nhất và lớn nhất cho mỗi cột số, bỏ qua ô trống và chữ.

#### Scenario: Describe a numeric column
- GIVEN A2:A5 chứa 2, 4, 4, 6
- WHEN người dùng chạy `analysis.describe` trên A2:A5
- THEN bảng kết quả có số lượng 4, trung bình 4, nhỏ nhất 2, lớn nhất 6 và undo xoá bảng

#### Scenario: Range without numbers is rejected
- GIVEN A2:A5 chỉ chứa chữ
- WHEN người dùng chạy `analysis.describe`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Vùng dữ liệu không có giá trị số"`

#### Scenario: Single value has no sample deviation
- GIVEN A2 chứa duy nhất giá trị 5
- WHEN người dùng chạy `analysis.describe` trên A2
- THEN độ lệch chuẩn mẫu là ô trống hoặc `#DIV/0!` theo quy ước lỗi của engine và các thống kê khác vẫn được điền

### Requirement: Consolidate command can keep live links to sources

`data.consolidate` SHALL hỗ trợ tuỳ chọn tạo công thức liên kết tới vùng nguồn để kết quả cập nhật khi nguồn đổi.

#### Scenario: Linked consolidation updates with source
- GIVEN hai vùng nguồn cùng nhãn và consolidate theo nhãn với tổng và liên kết
- WHEN một ô nguồn đổi từ 10 thành 15
- THEN ô kết quả tương ứng tăng 5 mà không chạy lại lệnh

#### Scenario: No source ranges provided
- GIVEN danh sách vùng nguồn rỗng
- WHEN người dùng chạy `data.consolidate`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Chưa chọn vùng nguồn để hợp nhất"`

### Requirement: Table relationship declares one key between two tables

`data.relationship` SHALL khai báo quan hệ một-nhiều giữa một cột khoá của hai Table; cột khoá bên "một" có giá trị trùng SHALL bị từ chối.

#### Scenario: Create a valid relationship
- GIVEN Table `"KhachHang"` có khoá `"Mã"` duy nhất và Table `"DonHang"` có cột `"MãKH"`
- WHEN người dùng chạy `data.relationship` nối `"DonHang[MãKH]"` với `"KhachHang[Mã]"`
- THEN quan hệ được lưu và undo gỡ quan hệ

#### Scenario: Duplicate key on the one side
- GIVEN `"KhachHang[Mã]"` có giá trị trùng `"KH01"`
- WHEN người dùng chạy `data.relationship`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Cột khoá bên một phải có giá trị duy nhất"`
