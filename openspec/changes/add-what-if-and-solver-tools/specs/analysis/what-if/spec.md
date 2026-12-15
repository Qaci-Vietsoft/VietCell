## ADDED Requirements

### Requirement: Goal Seek command restores inputs when it fails

`whatif.goalSeek` SHALL đổi một ô đầu vào để ô công thức đạt giá trị đích; nếu không hội tụ trong giới hạn, lệnh SHALL khôi phục giá trị gốc và báo lỗi.

#### Scenario: Goal seek converges
- GIVEN B1 = 10, B2 = `=B1*2` và đích B2 = 50
- WHEN người dùng chạy `whatif.goalSeek` với ô đặt B2, giá trị 50, ô thay đổi B1
- THEN B1 = 25, B2 = 50 và undo trả B1 về 10 trong một bước

#### Scenario: Unreachable target restores the input
- GIVEN B1 = 10, B2 = `=ABS(B1)` và đích B2 = -5
- WHEN người dùng chạy `whatif.goalSeek`
- THEN lệnh thất bại với lỗi tiếng Việt `"Goal Seek không tìm được nghiệm"` và B1 vẫn là 10

#### Scenario: Target cell is not a formula
- GIVEN B2 chứa hằng số 7
- WHEN người dùng chạy `whatif.goalSeek` với ô đặt B2
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Ô đặt phải chứa công thức"`

### Requirement: Data table command fills a grid of results

`whatif.dataTable` SHALL điền bảng kết quả của một công thức theo một hoặc hai ô đầu vào, và từ chối khi kích thước vượt giới hạn.

#### Scenario: One-variable table
- GIVEN công thức `=B1*1,1` và cột giá trị đầu vào 100, 200, 300
- WHEN người dùng chạy `whatif.dataTable` theo ô đầu vào B1
- THEN cột kết quả là 110, 220, 330

#### Scenario: Table exceeding the limit is rejected
- GIVEN bảng yêu cầu nhiều ô hơn giới hạn đã quy định
- WHEN người dùng chạy `whatif.dataTable`
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu giới hạn và sổ làm việc không đổi

### Requirement: Scenario commands save, apply and delete named input sets

`whatif.scenarioSave`, `whatif.scenarioApply` và `whatif.scenarioDelete` SHALL quản lý kịch bản theo tên duy nhất trong sheet; tên trùng hoặc không tồn tại SHALL bị từ chối.

#### Scenario: Apply a saved scenario
- GIVEN kịch bản `"Lạc quan"` lưu B1 = 120 và B2 = 0,1
- WHEN người dùng chạy `whatif.scenarioApply` với `"Lạc quan"`
- THEN B1 = 120, B2 = 0,1 và undo khôi phục giá trị trước đó

#### Scenario: Duplicate scenario name
- GIVEN kịch bản `"Lạc quan"` đã tồn tại
- WHEN người dùng chạy `whatif.scenarioSave` với cùng tên
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Tên kịch bản đã tồn tại"`

#### Scenario: Apply a missing scenario
- GIVEN không có kịch bản `"Bi quan"`
- WHEN người dùng chạy `whatif.scenarioApply` với `"Bi quan"`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Không tìm thấy kịch bản"`

### Requirement: Solver command reports its stopping reason

`solver.run` SHALL tối ưu mục tiêu dưới ràng buộc, kết thúc bằng một trong các trạng thái đã khai báo (tối ưu, vô nghiệm, không bị chặn, hết giới hạn) và khôi phục giá trị gốc khi không thành công.

#### Scenario: Feasible linear problem
- GIVEN mục tiêu cực đại hoá `=3*B1+2*B2` với ràng buộc `B1+B2<=4`, `B1<=3`, B1, B2 >= 0
- WHEN người dùng chạy `solver.run`
- THEN B1 = 3, B2 = 1 và báo cáo nêu trạng thái `tối ưu`

#### Scenario: Infeasible constraints
- GIVEN ràng buộc `B1>=5` và `B1<=2`
- WHEN người dùng chạy `solver.run`
- THEN lệnh báo lỗi tiếng Việt `"Các ràng buộc mâu thuẫn, không có nghiệm"` và giá trị ô giữ nguyên

#### Scenario: Time limit reached
- GIVEN bài toán đủ lớn để vượt giới hạn thời gian
- WHEN người dùng chạy `solver.run`
- THEN lệnh dừng với trạng thái `hết giới hạn`, khôi phục giá trị gốc và báo thông điệp tiếng Việt
