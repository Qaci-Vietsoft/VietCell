## ADDED Requirements

### Requirement: Text to Columns by delimiter

Hệ thống SHALL tách văn bản của một cột thành nhiều cột qua `data.textToColumns` theo ký tự phân tách đã chọn, giữ nguyên chữ tiếng Việt có dấu, hoàn tác một bước và báo lỗi tiếng Việt khi ghi đè ô đích chưa xác nhận.

#### Scenario: Split full name by comma
- GIVEN A1:A2 chứa `"Nguyễn, Văn An"` và `"Trần, Thị Bình"`
- WHEN chạy `data.textToColumns` với dấu phân tách `,` và ô đích B1
- THEN B1:C2 chứa `"Nguyễn"`, `" Văn An"`, `"Trần"`, `" Thị Bình"` và undo tăng 1 bước

#### Scenario: Quoted delimiter is kept
- GIVEN A1 chứa `"Hà Nội","Việt Nam, VN"` và dấu nháy văn bản là `"`
- WHEN tách theo dấu phẩy
- THEN kết quả có 2 cột `Hà Nội` và `Việt Nam, VN`

#### Scenario: Destination overwrite is rejected
- GIVEN B1 đã có dữ liệu và `overwrite` chưa bật
- WHEN chạy `data.textToColumns` từ A1 sang B1
- THEN lệnh bị từ chối, dữ liệu giữ nguyên và báo lỗi tiếng Việt `"Vùng đích đã có dữ liệu."`

### Requirement: Text to Columns fixed width

Hệ thống SHALL hỗ trợ `data.textToColumns` theo vị trí cắt cố định tính theo ký tự Unicode (giữ nguyên dấu tiếng Việt), từ chối thứ tự không tăng dần bằng thông báo tiếng Việt.

#### Scenario: Fixed width split on Vietnamese text
- GIVEN A1 chứa `"HN2024Hà Nội"` và vị trí cắt là `[2, 6]`
- WHEN chạy `data.textToColumns` chế độ độ rộng cố định
- THEN kết quả gồm `"HN"`, `"2024"`, `"Hà Nội"`

#### Scenario: Invalid break positions
- GIVEN vị trí cắt là `[6, 2]`
- WHEN chạy lệnh
- THEN lệnh bị từ chối với thông báo tiếng Việt `"Vị trí cắt phải tăng dần."`

### Requirement: Text to Columns type detection

Hệ thống SHALL nhận dạng số và ngày theo locale `vi-VN` khi tách qua `data.textToColumns`, trừ khi người dùng chọn giữ dạng văn bản, và báo kết quả nhất quán giữa GUI và CLI.

#### Scenario: Numbers detected under vi-VN
- GIVEN A1 chứa `"10;2,5"` và dấu phân tách `;` dưới locale `vi-VN`
- WHEN tách
- THEN B1 là số 10 và C1 là số 2,5

#### Scenario: Keep as text
- GIVEN A1 chứa `"007;2"` và tùy chọn giữ văn bản
- WHEN tách
- THEN B1 là văn bản `"007"`

### Requirement: Flash Fill from examples

Hệ thống SHALL điền các ô còn lại của cột qua `data.flashFill` khi mẫu suy ra từ các ví dụ là nhất quán (giữ dấu tiếng Việt chuẩn NFC), hoàn tác một bước và báo lỗi tiếng Việt khi thiếu hoặc mâu thuẫn ví dụ.

#### Scenario: Extract given name
- GIVEN A2:A4 là `"Nguyễn Văn An"`, `"Trần Thị Bình"`, `"Lê Hoàng Cường"` và B2 là ví dụ `"An"`
- WHEN chạy `data.flashFill` trên B2:B4
- THEN B3 là `"Bình"` và B4 là `"Cường"`

#### Scenario: Inconsistent examples refuse to fill
- GIVEN hai ví dụ mâu thuẫn không có mẫu chung
- WHEN chạy `data.flashFill`
- THEN không ô nào bị ghi và báo lỗi tiếng Việt `"Không tìm thấy mẫu nhất quán để điền."`

#### Scenario: No examples
- GIVEN cột đích chưa có ví dụ nào
- WHEN chạy `data.flashFill`
- THEN lệnh bị từ chối với thông báo tiếng Việt `"Cần nhập ít nhất một ví dụ."`

#### Scenario: Case transform keeps diacritics
- GIVEN A2 `"nguyễn văn an"` và B2 ví dụ `"NGUYỄN VĂN AN"`
- WHEN chạy `data.flashFill` trên B2:B3
- THEN B3 là chữ hoa đầy đủ giữ dấu tiếng Việt
