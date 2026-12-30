## MODIFIED Requirements

### Requirement: Named cell styles apply and track

A workbook SHALL hold named cell styles, including a documented set of built-ins. Applying a
named style SHALL set the attributes that style defines and leave the others. Editing a named
style SHALL update every cell using it.

#### Scenario: Editing a style updates its users

- **WHEN** a named style's font size is changed and fifty cells use that style
- **THEN** all fifty display at the new size without being individually edited

#### Scenario: Applying a style is partial by design

- **WHEN** a style that defines only a fill is applied to a cell with a custom font
- **THEN** the fill changes and the font is kept

#### Scenario: Built-in style names are translated

- **WHEN** the style gallery is listed with the interface language set to Vietnamese
- **THEN** each built-in style's displayed name is Vietnamese while its stored identity is
  unchanged

#### Scenario: Định nghĩa lại kiểu tự đặt cập nhật mọi ô đang dùng

- **GIVEN** A1 đậm; `home.newCellStyle name="Kiểu Việt" source=A1`; `home.cellStyle name="Kiểu Việt"`
  được áp cho B1:B50 trên trang 1 và cho C1 trên trang 2; D1 nghiêng, cỡ chữ 14, không đậm
- **WHEN** `home.newCellStyle name="Kiểu Việt" source=D1` được chạy
- **THEN** lệnh thành công; mọi ô B1:B50 trang 1 và C1 trang 2 nghiêng, cỡ chữ 14, không đậm
- **AND** A1 (ô nguồn, chưa được áp kiểu) vẫn đậm, không nghiêng, cỡ chữ không đổi

#### Scenario: Phần ô đã sửa riêng được giữ khi định nghĩa lại

- **GIVEN** kiểu "Kiểu Việt" định nghĩa từ ô đậm, không màu nền; B1 được áp kiểu này, sau đó B1 được
  tô nền vàng
- **WHEN** "Kiểu Việt" được định nghĩa lại từ một ô nghiêng, không đậm, không màu nền
- **THEN** B1 nghiêng, không đậm và vẫn nền vàng

#### Scenario: Ô không áp kiểu không đổi khi định nghĩa lại

- **GIVEN** kiểu "Kiểu Việt" định nghĩa từ ô đậm; E1 được đặt đậm trực tiếp, chưa từng áp kiểu
- **WHEN** "Kiểu Việt" được định nghĩa lại từ một ô nghiêng, không đậm
- **THEN** E1 vẫn đậm, không nghiêng

#### Scenario: Hoàn tác định nghĩa lại

- **GIVEN** B1:B50 dùng "Kiểu Việt" (đậm) và kiểu vừa được định nghĩa lại thành nghiêng
- **WHEN** hoàn tác một lần
- **THEN** B1:B50 trở lại đậm, không nghiêng; áp "Kiểu Việt" cho ô F1 làm F1 đậm

#### Scenario: Kiểu tự đặt còn sau khi lưu XLSX và mở lại

- **GIVEN** A1 đậm; `home.newCellStyle name="Kiểu Việt" source=A1`; sổ được lưu bằng `file.saveAs`
  thành `.xlsx`
- **WHEN** tệp được mở lại bằng `file.open` trong phiên mới, rồi `home.cellStyle name="Kiểu Việt"` được
  áp cho C1
- **THEN** lệnh thành công và C1 đậm
- **AND** tên kiểu giữ nguyên dấu tiếng Việt `Kiểu Việt`

#### Scenario: Ô đã áp kiểu trước khi lưu vẫn theo kiểu sau khi mở lại

- **GIVEN** B1:B50 được áp "Kiểu Việt" (đậm); sổ được lưu thành `.xlsx` rồi mở lại
- **WHEN** "Kiểu Việt" được định nghĩa lại từ một ô nghiêng, không đậm
- **THEN** mọi ô B1:B50 nghiêng, không đậm

#### Scenario: Định dạng ô đã áp kiểu vẫn hiển thị đúng trong tệp đã lưu

- **GIVEN** B1 được áp "Kiểu Việt" (đậm) và sổ được lưu thành `.xlsx`
- **WHEN** đọc định dạng của B1 từ `xl/styles.xml` và `xl/worksheets/sheet1.xml` của tệp
- **THEN** định dạng ô của B1 có phông đậm
