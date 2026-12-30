## MODIFIED Requirements

### Requirement: Coercion to number

When an operation requires a number, a logical SHALL coerce with true as 1 and false as 0; text
that parses as a number in the active locale SHALL coerce to that number; blank SHALL coerce to
0; and text that does not parse SHALL yield the wrong-value-type error.

Văn bản ngày, giờ viết theo locale dữ liệu đang dùng SHALL ép thành số sê-ri như văn bản số. Ngày
dạng `yyyy-mm-dd` SHALL đọc được ở mọi locale. Văn bản chỉ đọc được theo quy ước của locale khác
SHALL NOT được ép thành số.

#### Scenario: Vietnamese decimal text coerces

- **WHEN** the active locale is vi-VN and text written with a dot thousands separator and a comma
  decimal separator is used where a number is required
- **THEN** it coerces to the number that Vietnamese convention writes that way

#### Scenario: Non-numeric text fails

- **WHEN** the Vietnamese text for a greeting is used where a number is required
- **THEN** the result is the wrong-value-type error

#### Scenario: Blank counts as zero in arithmetic

- **WHEN** a blank cell is added to the number 5
- **THEN** the result is 5

#### Scenario: Chuỗi số kiểu Việt trong công thức được ép ở vi-VN

- **WHEN** locale dữ liệu là vi-VN, ô A3 chứa văn bản `8,5` (nhập là `'8,5`), và các ô khác nhập
  `=VALUE("8,5")`, `="8,5"+1`, `=VALUE("1.234,5")`, `=A3+0`
- **THEN** kết quả lần lượt là 8,5; 9,5; 1234,5; 8,5, không ô nào là `#VALUE!`

#### Scenario: Dấu chấm ba chữ số là nhóm, không phải thập phân, ở vi-VN

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=VALUE("1,234")` và `=VALUE("1.234")`
- **THEN** kết quả lần lượt là 1,234 và 1234

#### Scenario: Chuỗi số kiểu Mỹ không được ép ở vi-VN

- **WHEN** locale dữ liệu là vi-VN và ô nhập `="8.5"+1` và `=VALUE("1,234.5")`
- **THEN** cả hai ô là `#VALUE!`

#### Scenario: Ngày dạng văn bản đọc theo ngày/tháng/năm ở vi-VN

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=DATEVALUE("17/02/2026")`, `=YEAR("17/02/2026")`,
  `="17/02/2026"+0`, `=WEEKDAY("17/02/2026")`, `=MONTH("03/04/2026")`
- **THEN** kết quả lần lượt là 46070; 2026; 46070; 3; 4

#### Scenario: Ngày ISO đọc được ở mọi locale

- **WHEN** ô nhập `=DATEVALUE("2026-02-17")`, lần lượt dưới locale dữ liệu vi-VN và en-US
- **THEN** cả hai lần kết quả là 46070

#### Scenario: en-US vẫn đọc theo quy ước Mỹ

- **WHEN** locale dữ liệu là en-US và ô nhập `=VALUE("8.5")`, `=VALUE("8,5")`,
  `=MONTH("03/04/2026")`, `=VALUE("1,234.5")`
- **THEN** kết quả lần lượt là 8.5; `#VALUE!`; 3; 1234.5

#### Scenario: Điều kiện COUNTIF đọc số theo locale

- **WHEN** locale dữ liệu là vi-VN, A1:A3 chứa các số 8,5; 9; 7 và ô nhập `=COUNTIF(A1:A3;">8,4")`
- **THEN** kết quả là 2

#### Scenario: Đổi locale dữ liệu thì công thức tính lại theo locale mới

- **WHEN** locale dữ liệu là vi-VN, A1 chứa văn bản `8,5`, B1 là `=A1+0` (hiện 8,5), rồi lệnh
  `data.setLocale locale=en-US` chạy
- **THEN** B1 là `#VALUE!` ngay sau lệnh, không cần tính lại bằng tay; A1 vẫn là văn bản `8,5`
