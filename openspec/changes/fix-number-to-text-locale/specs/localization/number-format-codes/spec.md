## ADDED Requirements

### Requirement: FIXED, DOLLAR và TEXT định dạng theo locale dữ liệu

Hàm `FIXED`, `DOLLAR` và `TEXT` SHALL in số bằng dấu thập phân và dấu nhóm của locale dữ liệu đang
dùng. `DOLLAR` SHALL dùng ký hiệu và vị trí tiền tệ của locale đó. `TEXT` SHALL đọc mã định dạng
theo quy ước của locale dữ liệu, như bảng tính phổ biến làm cùng locale; phần ngày, giờ của mã SHALL
NOT bị đổi.

#### Scenario: FIXED nhóm bằng dấu chấm ở vi-VN

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=FIXED(1234,567;1)` và `=FIXED(1234,567;1;TRUE)`
- **THEN** kết quả lần lượt là văn bản `1.234,6` và `1234,6`

#### Scenario: DOLLAR dùng tiền đồng ở vi-VN

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=DOLLAR(1234,5)` và `=DOLLAR(-1234,5)`
- **THEN** kết quả lần lượt là văn bản `1.234,50 ₫` và `-1.234,50 ₫`

#### Scenario: TEXT đọc mã theo quy ước Việt

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=TEXT(1234567,891;"#.##0,00")`,
  `=TEXT(0,075;"0,0%")`, `=TEXT(3,14159;"0,00")`
- **THEN** kết quả lần lượt là `1.234.567,89`, `7,5%`, `3,14`

#### Scenario: TEXT không đổi dấu trong mã ngày và chữ trong ngoặc kép

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=TEXT(46070;"dd.mm.yyyy")` và
  `=TEXT(2,5;"0,0"" v.1""")`
- **THEN** kết quả lần lượt là `17.02.2026` và `2,5 v.1`

#### Scenario: en-US giữ kết quả hiện nay

- **WHEN** locale dữ liệu là en-US và ô nhập `=FIXED(1234.567,1)`, `=DOLLAR(1234.5)`,
  `=TEXT(1234567.891,"#,##0.00")`, `=TEXT(0.075,"0.0%")`
- **THEN** kết quả lần lượt là `1,234.6`, `$1,234.50`, `1,234,567.89`, `7.5%`
