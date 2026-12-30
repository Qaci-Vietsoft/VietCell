## MODIFIED Requirements

### Requirement: Coercion to text

When an operation requires text, a number SHALL coerce using its general numeric form rather
than its displayed number format, a logical SHALL coerce to its interchange literal, and blank
SHALL coerce to the empty string. The logical literals SHALL NOT be translated when used as
text, so a formula result does not change meaning with the interface language.

Dạng chung đó SHALL dùng dấu thập phân của locale dữ liệu.

#### Scenario: Number coerces without its cell format

- **WHEN** a cell displaying an amount under a Vietnamese currency format is joined to text
- **THEN** the joined text contains the number general form, without the currency symbol or
  grouping the cell displays

#### Scenario: Logical coerces to an untranslated literal

- **WHEN** a logical true is used where text is required and the interface language is Vietnamese
- **THEN** the text is the untranslated interchange literal for true

#### Scenario: Số nối vào văn bản dùng dấu phẩy thập phân ở vi-VN

- **WHEN** locale dữ liệu là vi-VN và các ô nhập `="x"&1,5`, `=CONCAT("Số: ";1,5)`,
  `=TEXTJOIN("-";TRUE;1,5;2)`, `=""&1234567,5`
- **THEN** kết quả lần lượt là văn bản `x1,5`, `Số: 1,5`, `1,5-2`, `1234567,5`

#### Scenario: Văn bản do công thức tạo ép ngược thành số

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=(""&1,5)+0`
- **THEN** kết quả là số 1,5

#### Scenario: en-US giữ dấu chấm thập phân

- **WHEN** locale dữ liệu là en-US và ô nhập `="x"&1.5`
- **THEN** kết quả là văn bản `x1.5`

#### Scenario: Công thức lưu không đổi theo locale

- **WHEN** ở vi-VN ô A1 nhập `="x"&1,5`, sổ được lưu XLSX rồi mở lại
- **THEN** công thức trong tệp là `"x"&1.5` và A1 sau khi mở lại vẫn là `x1,5`
