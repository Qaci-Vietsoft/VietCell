## ADDED Requirements

### Requirement: Pivot creation reads a range or table and places the result

Lệnh `pivot.create` SHALL tạo PivotTable từ vùng hoặc Table có hàng tiêu đề, đặt kết quả tại ô đích, và ghi một bước undo; tiêu đề trống hoặc trùng SHALL bị từ chối.

#### Scenario: Create a pivot summing sales by region
- GIVEN vùng A1:C100 có tiêu đề `"Khu vực"`, `"Sản phẩm"`, `"Doanh thu"`
- WHEN người dùng chạy `pivot.create` với Rows là `"Khu vực"` và Values là tổng `"Doanh thu"`, đích F1
- THEN F1 trở đi hiển thị mỗi khu vực một dòng cùng tổng doanh thu và dòng tổng cộng, và undo xoá toàn bộ kết quả trong một bước

#### Scenario: Blank header is rejected in Vietnamese
- GIVEN vùng A1:C100 có ô B1 trống
- WHEN người dùng chạy `pivot.create` trên vùng này
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Hàng tiêu đề có ô trống hoặc trùng tên"` và sổ làm việc không đổi

#### Scenario: Output would overwrite existing data
- GIVEN F1:F5 chứa dữ liệu mà kết quả pivot sẽ đè lên
- WHEN người dùng chạy `pivot.create` với đích F1
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu vùng xung đột và dữ liệu F1:F5 giữ nguyên

### Requirement: Pivot refresh recomputes from the source on demand only

`pivot.refresh` SHALL đọc lại vùng nguồn và dựng lại kết quả; thay đổi ô nguồn SHALL NOT tự đổi kết quả pivot trước khi lệnh này chạy.

#### Scenario: Source edit is not visible until refresh
- GIVEN một pivot tổng doanh thu và ô nguồn C2 đổi từ 100 thành 150
- WHEN chưa chạy `pivot.refresh`
- THEN kết quả pivot vẫn dùng giá trị 100

#### Scenario: Refresh picks up the new value
- GIVEN tình huống trên
- WHEN người dùng chạy `pivot.refresh`
- THEN tổng tương ứng tăng 50 và undo trả về kết quả cũ

#### Scenario: Refresh after the source was deleted
- GIVEN vùng nguồn của pivot đã bị xoá khỏi sổ làm việc
- WHEN người dùng chạy `pivot.refresh`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Không tìm thấy vùng dữ liệu nguồn"` và kết quả cũ giữ nguyên

### Requirement: Recommended pivots are deterministic and bounded

`pivot.recommend` SHALL trả về tối đa 5 bố cục theo luật cố định dựa trên kiểu dữ liệu cột, với thứ tự ổn định giữa các lần chạy.

#### Scenario: Text and numeric columns produce a recommendation
- GIVEN vùng có cột văn bản `"Khu vực"` ít giá trị khác nhau và cột số `"Doanh thu"`
- WHEN người dùng chạy `pivot.recommend`
- THEN kết quả có bố cục đầu tiên đặt `"Khu vực"` vào Rows và tổng `"Doanh thu"` vào Values, và hai lần chạy liên tiếp cho cùng thứ tự

#### Scenario: Source without numeric columns
- GIVEN vùng chỉ chứa cột văn bản
- WHEN người dùng chạy `pivot.recommend`
- THEN kết quả chỉ gồm bố cục đếm số dòng hoặc rỗng kèm thông báo tiếng Việt `"Không có cột số để gợi ý tổng hợp"`

### Requirement: Pivot chart is bound to pivot results

`pivot.insertChart` SHALL tạo biểu đồ có nguồn là vùng kết quả của PivotTable và cập nhật khi pivot được làm mới.

#### Scenario: Chart follows refresh
- GIVEN PivotChart tạo từ pivot có 3 khu vực
- WHEN nguồn thêm khu vực thứ 4 và người dùng chạy `pivot.refresh`
- THEN PivotChart có 4 hạng mục

#### Scenario: Chart for a deleted pivot
- GIVEN pivot `pivot1` đã bị xoá bằng `pivot.delete`
- WHEN người dùng chạy `pivot.insertChart` với `pivot1`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Không tìm thấy PivotTable"`

### Requirement: Pivot Fields pane is keyboard operable and Vietnamese

Ngăn Pivot Fields SHALL cho phép thêm, xoá và đổi thứ tự trường giữa bốn khu vực chỉ bằng bàn phím, với nhãn tiếng Việt và vai trò/trạng thái AccessKit.

#### Scenario: Add a field to Rows by keyboard
- GIVEN ngăn Pivot Fields đang mở và trường `"Khu vực"` được lấy tiêu điểm
- WHEN người dùng chọn lệnh `"Thêm vào Hàng"` bằng bàn phím
- THEN `"Khu vực"` xuất hiện trong khu vực Rows qua `pivot.update` và công nghệ hỗ trợ thông báo thay đổi
