## ADDED Requirements

### Requirement: Merge commands combine cells into one range keeping only the top-left value

Hệ thống SHALL cung cấp `home.mergeCells`, `home.mergeAcross` và `home.unmergeCells` qua lệnh đã đăng ký. Chỉ ô góc trên-trái (hoặc ô đầu mỗi hàng với `mergeAcross`) giữ giá trị và công thức; cắt ngang một phần vùng gộp khác hoặc giao với bảng SHALL bị từ chối bằng tiếng Việt và mỗi thao tác hoàn tác một bước.

#### Scenario: Merge cells keeps only the top-left value
- GIVEN A1 chứa `"Báo cáo"` và B1 chứa `"Quý 1"`
- WHEN người dùng chạy `home.mergeCells` trên A1:C1
- THEN A1:C1 trở thành một vùng gộp, A1 giữ `"Báo cáo"`, B1 và C1 trống, và Ctrl+Z khôi phục cả `"Quý 1"` lẫn trạng thái chưa gộp

#### Scenario: Merge across creates one merged range per row
- GIVEN vùng A1:C2 có dữ liệu ở từng ô
- WHEN người dùng chạy `home.mergeAcross` trên A1:C2
- THEN hệ thống tạo hai vùng gộp A1:C1 và A2:C2, giữ giá trị tại A1 và A2

#### Scenario: Full containment absorbs existing merge
- GIVEN B2:C3 đã là vùng gộp
- WHEN người dùng chạy `home.mergeCells` trên A1:D4
- THEN vùng gộp hợp nhất thành A1:D4 và thông báo đã hấp thụ vùng gộp bên trong

#### Scenario: Partial overlap with existing merge is rejected in Vietnamese
- GIVEN A1:B2 là vùng gộp
- WHEN người dùng chạy `home.mergeCells` trên B2:C3
- THEN lệnh bị từ chối, vùng gộp không đổi và hiển thị thông báo tiếng Việt nêu vùng A1:B2 bị cắt ngang

#### Scenario: Single cell merge or unmerge is refused or no-op safely
- GIVEN người dùng chọn một ô đơn A1 không nằm trong vùng gộp
- WHEN chạy `home.mergeCells` hoặc `home.unmergeCells`
- THEN không tạo hoặc xóa vùng gộp nào và lịch sử undo không tăng sai

### Requirement: Merge and center toggles merge and horizontal center alignment

`home.mergeCenter` SHALL gộp vùng chọn và đặt căn ngang giữa trong cùng một bước hoàn tác. Nếu vùng chọn đã là vùng gộp, lệnh MUST bỏ gộp.

#### Scenario: Merge and center a title row
- GIVEN A1 chứa `"Bảng lương"` và vùng chọn là A1:D1
- WHEN chạy `home.mergeCenter`
- THEN A1:D1 là vùng gộp có căn ngang giữa và Ctrl+Z đưa về trạng thái ban đầu

#### Scenario: Merge and center unmerges when already merged
- GIVEN A1:D1 đã là vùng gộp
- WHEN chạy lại `home.mergeCenter` trên A1:D1
- THEN vùng gộp bị bỏ và nội dung A1 giữ nguyên

### Requirement: Alignment supports vertical alignment, indent, shrink to fit and text rotation

Hệ thống SHALL hỗ trợ `home.alignTop`, `home.alignMiddle`, `home.alignBottom`, `home.increaseIndent`, `home.decreaseIndent`, `home.shrinkToFit` và `home.orientation` (góc `-90..=90` hoặc xếp dọc). Góc xoay hoặc mức thụt lề không hợp lệ MUST bị xử lý an toàn hoặc từ chối bằng tiếng Việt, và mỗi lệnh hoàn tác một bước.

#### Scenario: Set vertical alignment and indent
- GIVEN ô B2 chứa `"Tổng hợp"`
- WHEN người dùng chạy `home.alignMiddle` và hai lần `home.increaseIndent`
- THEN B2 có căn dọc giữa, `indent = 2`, căn ngang chuyển trái nếu đang `General`, và mỗi bước hoàn tác được

#### Scenario: Indent is bounded between 0 and 250
- GIVEN ô B2 đang có `indent = 0`
- WHEN chạy `home.decreaseIndent`
- THEN `indent` giữ ở 0 và không tràn số âm

#### Scenario: Orientation accepts preset directions and numeric degrees
- GIVEN ô B2 chứa `"Tháng 12"`
- WHEN người dùng chạy `home.orientation` với góc `45` hoặc `"vertical"`
- THEN thuộc tính `rotation` được intern trong `StyleTable` và Ctrl+Z khôi phục góc cũ

#### Scenario: Invalid orientation value is rejected in Vietnamese
- GIVEN một trang tính đang mở
- WHEN chạy `home.orientation` với giá trị `"chéo"` ngoài danh mục cho phép
- THEN lệnh bị từ chối với thông báo lỗi tiếng Việt và kiểu ô không đổi

### Requirement: Double underline and strikethrough update interned font style

Hệ thống SHALL hỗ trợ `home.doubleUnderline` (gạch chân đôi) và `home.strikethrough` (gạch ngang) qua `StyleTable`, bảo toàn dấu tiếng Việt và hoàn tác một bước.

#### Scenario: Double underline replaces single underline
- GIVEN B2 đang có gạch chân đơn trên chữ `"Đã duyệt"`
- WHEN chạy `home.doubleUnderline`
- THEN B2 chuyển sang gạch chân đôi và Ctrl+Z đưa về gạch chân đơn

#### Scenario: Strikethrough toggles on Vietnamese text
- GIVEN B2 chứa `"Đã hủy"`
- WHEN chạy `home.strikethrough` hai lần
- THEN lần đầu bật gạch ngang, lần sau tắt gạch ngang và văn bản không đổi

### Requirement: Border presets apply computed edges, line styles and colours over the selection

`home.borders` SHALL hỗ trợ các mẫu `all`, `outside`, `thickOutside`, `inside`, `insideHorizontal`, `insideVertical`, `top`, `bottom`, `left`, `right`, `thickBottom`, `doubleBottom`, `topBottom`, `topThickBottom`, `topDoubleBottom`, `diagonalDown`, `diagonalUp` và `none`, kèm kiểu nét và màu, hoàn tác một bước.

#### Scenario: Outside preset formats only outer edges
- GIVEN vùng chọn B2:D4 chưa có viền
- WHEN chạy `home.borders` với mẫu `outside` và kiểu `medium`
- THEN chỉ các cạnh ngoài của B2:D4 có viền nét trung bình, các cạnh trong giữ trống

#### Scenario: None preset clears borders including shared neighbor edges
- GIVEN B2:D4 đang có viền và C1 có viền dưới tiếp giáp C2
- WHEN chạy `home.borders` mẫu `none` trên B2:D4
- THEN mọi viền của B2:D4 và cạnh kề tiếp giáp bị xóa sạch, và Ctrl+Z khôi phục lại

#### Scenario: Unknown border preset is rejected in Vietnamese
- GIVEN một trang tính đang mở
- WHEN chạy `home.borders` với mẫu `"zigZag"`
- THEN lệnh bị từ chối với thông báo lỗi tiếng Việt nêu mẫu viền không hợp lệ
