## ADDED Requirements

### Requirement: Chart insertion infers series from the selected range

Lệnh `chart.insert` SHALL tạo biểu đồ từ vùng chọn, coi hàng/cột đầu chứa chữ là nhãn và phần còn lại là chuỗi số, rồi ghi biểu đồ có thể hoàn tác một bước.

#### Scenario: Insert a column chart from a labelled range
- GIVEN vùng A1:C4 có tiêu đề `"Tháng"`, `"Doanh thu"`, `"Chi phí"` ở hàng 1 và 3 dòng số liệu
- WHEN người dùng chạy `chart.insert` kiểu cột trên A1:C4
- THEN biểu đồ có 2 chuỗi tên `"Doanh thu"` và `"Chi phí"`, nhãn trục lấy từ A2:A4 và lịch sử undo tăng 1 bước

#### Scenario: Single numeric column becomes one series
- GIVEN vùng B2:B6 chỉ chứa số
- WHEN người dùng chạy `chart.insert` kiểu đường trên B2:B6
- THEN biểu đồ có 1 chuỗi và nhãn trục là chỉ số thứ tự 1 đến 5

#### Scenario: Range with no numeric data is rejected in Vietnamese
- GIVEN vùng A1:A3 chỉ chứa chữ
- WHEN người dùng chạy `chart.insert` trên A1:A3
- THEN lệnh bị từ chối, không tạo biểu đồ và hiển thị lỗi tiếng Việt `"Vùng dữ liệu không có giá trị số để vẽ biểu đồ"`

### Requirement: Chart insertion supports the declared basic types

`chart.insert` SHALL chấp nhận các kiểu cột, đường, tròn, kết hợp và phân tán; kiểu khác SHALL bị từ chối theo danh mục kiểu đã khai báo.

#### Scenario: Pie chart uses a single series
- GIVEN vùng A1:B5 gồm nhãn và một cột số
- WHEN người dùng chạy `chart.insert` kiểu tròn
- THEN biểu đồ chỉ có một chuỗi và mỗi lát tương ứng một dòng dữ liệu

#### Scenario: Pie chart with several numeric columns warns in Vietnamese
- GIVEN vùng A1:C5 có hai cột số
- WHEN người dùng chạy `chart.insert` kiểu tròn
- THEN biểu đồ chỉ dùng cột số đầu tiên và hiển thị cảnh báo tiếng Việt `"Biểu đồ tròn chỉ dùng một chuỗi dữ liệu"`

#### Scenario: Unsupported type is refused
- GIVEN một vùng dữ liệu hợp lệ
- WHEN người dùng chạy `chart.insert` với kiểu `"bản đồ"`
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu danh sách kiểu được hỗ trợ và sổ làm việc không đổi

### Requirement: Charts update and delete as single undoable commands

`chart.update` và `chart.delete` SHALL sửa hoặc xoá biểu đồ đã có theo mã định danh; mã không tồn tại SHALL bị từ chối mà không đổi sổ làm việc.

#### Scenario: Update series range then undo
- GIVEN biểu đồ `chart1` dùng B2:B5
- WHEN người dùng chạy `chart.update` đổi chuỗi sang B2:B9 rồi undo
- THEN sau update biểu đồ vẽ 8 điểm và sau undo trở lại 4 điểm

#### Scenario: Delete a missing chart
- GIVEN sổ làm việc không có biểu đồ `chart9`
- WHEN người dùng chạy `chart.delete` với `chart9`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Không tìm thấy biểu đồ"` và lịch sử undo không đổi

### Requirement: Chart survives an XLSX round trip

Biểu đồ được tạo bằng `chart.insert` SHALL được lưu và nạp lại qua XLSX với cùng kiểu, chuỗi, vùng nguồn và tiêu đề, mà không đổi giá trị hay công thức của ô.

#### Scenario: Save and reopen keeps the chart definition
- GIVEN một biểu đồ cột có tiêu đề `"Doanh thu 2025"`
- WHEN sổ làm việc được lưu thành XLSX rồi mở lại
- THEN biểu đồ có cùng kiểu, vùng nguồn và tiêu đề, và mọi ô giữ nguyên giá trị và công thức
