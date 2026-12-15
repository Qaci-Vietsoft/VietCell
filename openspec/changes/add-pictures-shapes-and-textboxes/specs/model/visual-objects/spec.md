## ADDED Requirements

### Requirement: Image insertion validates file format by signature

`object.insertImage` SHALL chấp nhận PNG, JPEG và GIF được nhận diện bằng chữ ký tệp, lưu byte gốc và neo ảnh tại ô chỉ định; định dạng khác SHALL bị từ chối.

#### Scenario: Insert a PNG at a cell
- GIVEN tệp PNG hợp lệ `logo.png` và ô B2 được chọn
- WHEN người dùng chạy `object.insertImage` với `logo.png`
- THEN ảnh được neo tại B2 với kích thước gốc, undo tăng 1 bước và byte ảnh không bị mã hoá lại

#### Scenario: File with image extension but wrong content is rejected
- GIVEN tệp `anh.png` thực chất là văn bản
- WHEN người dùng chạy `object.insertImage` với `anh.png`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Tệp không phải ảnh hợp lệ (PNG, JPEG hoặc GIF)"` và sổ làm việc không đổi

#### Scenario: Oversized image exceeds the declared limit
- GIVEN tệp ảnh có kích thước lớn hơn giới hạn đối tượng đã quy định
- WHEN người dùng chạy `object.insertImage`
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu giới hạn và sổ làm việc không đổi

### Requirement: Shapes and text boxes are inserted with default geometry

`object.insertShape` và `object.insertTextBox` SHALL tạo đối tượng có hình học mặc định, tại vị trí chỉ định, với văn bản Unicode tiếng Việt được giữ nguyên.

#### Scenario: Insert a text box with Vietnamese text
- GIVEN ô D4 được chọn
- WHEN người dùng chạy `object.insertTextBox` với nội dung `"Ghi chú quan trọng"`
- THEN hộp văn bản neo tại D4 chứa đúng chuỗi trên và undo xoá hộp trong một bước

#### Scenario: Unknown shape kind is refused
- GIVEN danh mục hình khối được hỗ trợ
- WHEN người dùng chạy `object.insertShape` với loại `"ngôi sao 99 cánh"`
- THEN lệnh bị từ chối với lỗi tiếng Việt và không tạo đối tượng

### Requirement: Object update and delete address objects by identifier

`object.update` và `object.delete` SHALL thao tác theo mã đối tượng; mã không tồn tại SHALL bị từ chối mà không đổi sổ làm việc.

#### Scenario: Move and resize then undo
- GIVEN hình `shape1` có kích thước 100x50 tại B2
- WHEN người dùng chạy `object.update` đổi kích thước thành 200x80 rồi undo
- THEN sau update hình có kích thước 200x80 và sau undo trở lại 100x50

#### Scenario: Update a missing object
- GIVEN sổ làm việc không có đối tượng `obj9`
- WHEN người dùng chạy `object.update` với `obj9`
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Không tìm thấy đối tượng"`

### Requirement: Header and footer use field codes in three sections

`page.setHeaderFooter` SHALL đặt đầu/chân trang với phần trái, giữa, phải và hỗ trợ mã trường số trang, tổng số trang, ngày và tên sheet.

#### Scenario: Footer with page number field
- GIVEN sheet `"Báo cáo"`
- WHEN người dùng đặt chân trang phần giữa là `"Trang &[Trang]/&[Tổng]"`
- THEN bản in/PDF của trang 2 trên tổng 5 trang hiển thị `"Trang 2/5"` và đầu/chân trang được lưu lại qua XLSX

#### Scenario: Unknown field code is rejected
- GIVEN một sheet bất kỳ
- WHEN người dùng đặt đầu trang chứa `"&[Khong co]"`
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu mã trường hợp lệ và cấu hình cũ giữ nguyên

### Requirement: Equation insertion stores a linear text expression

`insert.equation` SHALL lưu phương trình dạng văn bản tuyến tính trong hộp văn bản và từ chối chuỗi rỗng.

#### Scenario: Insert a linear equation
- GIVEN ô F2 được chọn
- WHEN người dùng chạy `insert.equation` với `"x = (-b ± √(b²-4ac)) / 2a"`
- THEN hộp văn bản tại F2 chứa đúng chuỗi trên và undo xoá hộp

#### Scenario: Empty equation is rejected
- GIVEN ô F2 được chọn
- WHEN người dùng chạy `insert.equation` với chuỗi rỗng
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Phương trình không được để trống"`
