## ADDED Requirements

### Requirement: Cell styles apply built-in and custom styles while preserving number format conventions

`home.cellStyle` SHALL áp dụng kiểu dựng sẵn hoặc kiểu tự tạo trong `Workbook::cell_styles` lên vùng chọn; `home.newCellStyle` SHALL lưu kiểu mới từ ô nguồn. Các kiểu chỉ định dạng số (`Comma`, `Currency`, `Percent`) chỉ đổi `num_fmt`; các kiểu khác giữ `num_fmt` hiện có nếu kiểu mẫu dùng `General`. Tên kiểu không tồn tại MUST bị từ chối bằng tiếng Việt.

#### Scenario: Apply a built-in style without overwriting custom number format
- GIVEN ô B2 đang có `num_fmt = "0.00%"`
- WHEN người dùng chạy `home.cellStyle` với tên `"Good"`
- THEN B2 nhận màu nền xanh và chữ xanh của `"Good"` nhưng vẫn giữ `num_fmt = "0.00%"`, và Ctrl+Z hoàn tác một bước

#### Scenario: Create and reuse a custom cell style
- GIVEN ô A1 có chữ đậm cỡ 14 và nền vàng
- WHEN người dùng chạy `home.newCellStyle` đặt tên `"Tiêu đề phụ"` từ A1 rồi áp dụng cho C1:D1 bằng `home.cellStyle`
- THEN C1:D1 nhận đúng kiểu của A1 và có thể hoàn tác một bước

#### Scenario: Unknown cell style name is rejected in Vietnamese
- GIVEN một trang tính đang mở
- WHEN người dùng chạy `home.cellStyle` với tên `"KhongTonTai"`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Không tìm thấy kiểu ô \"KhongTonTai\"."` và ô không đổi

### Requirement: Format as Table applies table styles and preserves explicit cell formatting

`home.formatAsTable` SHALL đổi kiểu cho bảng hiện có nếu vùng chọn nằm trong bảng, hoặc tạo bảng mới kèm sọc hàng và kiểu `TableStyleLight/Medium/Dark` trên vùng chọn. Kiểu ô rõ ràng của người dùng MUST được ưu tiên trên kiểu bảng, và tạo bảng đè lên bảng khác hoặc mảng nhiều ô MUST bị từ chối bằng tiếng Việt.

#### Scenario: Format a range as a banded table then restyle it
- GIVEN vùng A1:C4 chứa tiêu đề và 3 dòng dữ liệu
- WHEN người dùng chạy `home.formatAsTable` với `style = "TableStyleMedium2"` rồi đổi sang `"TableStyleDark1"`
- THEN lần đầu tạo bảng có hàng tiêu đề và sọc xen kẽ, lần sau chỉ đổi kiểu bảng mà không tạo bảng thứ hai

#### Scenario: Explicit cell fill survives table banding
- GIVEN ô B3 nằm trong bảng có sọc xen kẽ và được tô nền cam riêng
- WHEN phân giải kiểu hiển thị cho bảng
- THEN B3 giữ nền cam riêng trong khi các ô khác vẫn theo sọc của kiểu bảng

#### Scenario: Overlapping table creation is rejected in Vietnamese
- GIVEN A1:C4 đã là một bảng
- WHEN người dùng chạy `home.formatAsTable` trên B2:D5
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Bảng mới không được chồng lấn lên bảng đã có."` và bảng cũ giữ nguyên
