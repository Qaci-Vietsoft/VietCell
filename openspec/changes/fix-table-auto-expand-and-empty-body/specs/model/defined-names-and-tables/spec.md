## MODIFIED Requirements

### Requirement: A table is a named range with a header row

A table SHALL have a name following the defined-name rules, a data range, an optional header row
whose labels name its columns, and an optional totals row. Column labels SHALL be unique within
the table and SHALL be made unique automatically when data arrives with duplicates.

#### Scenario: Duplicate headers are disambiguated

- **WHEN** a table is created over data whose header row repeats a label
- **THEN** the repeated label is made unique, and the result reports which labels were changed

#### Scenario: Vietnamese column labels work

- **WHEN** a table's header row holds Vietnamese labels with diacritics and spaces
- **THEN** the labels are stored as typed and are usable as column names in structured references

#### Scenario: Totals row aggregates per column

- **WHEN** a totals row is enabled and a column is set to sum
- **THEN** that column's total cell holds an aggregate over the table's data rows, and it updates
  when rows are added

#### Scenario: Tạo bảng có tiêu đề trùng báo nhãn đã đổi

- **GIVEN** A1 `Số lượng`, B1 `Số lượng`, A2 1, B2 2
- **WHEN** `insert.table range=A1:B2 name=Bang` được chạy
- **THEN** bảng được tạo, B1 thành `Số lượng2`
- **AND** kết quả lệnh là thành công kèm thông báo bằng ngôn ngữ giao diện nêu nhãn cũ `Số lượng` và
  nhãn mới `Số lượng2`, không phải `done` trơn

#### Scenario: Tiêu đề không trùng thì không báo đổi nhãn

- **GIVEN** A1 `Họ và tên`, B1 `Số lượng`, A2 `An`, B2 3
- **WHEN** `insert.table range=A1:B2 name=Bang` được chạy
- **THEN** kết quả lệnh không có thông báo đổi nhãn và A1, B1 giữ nguyên

### Requirement: A table grows when data is typed next to it

Typing in the row immediately below a table, or the column immediately right of it, SHALL extend
the table to include it, carrying the table's formatting and its column formulas. The extension
SHALL be undoable as part of the edit and SHALL be refusable by the user.

#### Scenario: Typing below extends the table

- **WHEN** a value is typed in the first cell of the row below a table
- **THEN** the table's range grows by one row, the new row takes the table's banding, and any
  column formulas are filled into it

#### Scenario: Extension is one undo step with the edit

- **WHEN** the user undoes after that edit
- **THEN** both the typed value and the table extension are reverted together

#### Scenario: The user can stop automatic extension

- **WHEN** the user declines the extension through the offered control
- **THEN** the table's range is unchanged and the typed value stays as an ordinary cell

#### Scenario: Gõ vào hàng ngay dưới bảng mở rộng bảng và công thức tham chiếu bảng

- **GIVEN** bảng `BangHang` phạm vi A1:B3, tiêu đề `Họ và tên`, `Số lượng`, dữ liệu `An` 3, `Bình` 5;
  E1 là `=SUM(BangHang[Số lượng])` và đang ra 8
- **WHEN** `cell.set cell=A4 text=Cường` rồi `cell.set cell=B4 text=7` được chạy
- **THEN** sau lệnh đầu, phạm vi bảng là A1:B4; sau lệnh thứ hai, E1 ra 15

#### Scenario: Gõ vào cột khác của hàng ngay dưới cũng mở rộng bảng

- **GIVEN** bảng `BangHang` phạm vi A1:B3 như trên
- **WHEN** `cell.set cell=B4 text=7` được chạy (A4 vẫn trống)
- **THEN** phạm vi bảng là A1:B4 và E1 ra 15

#### Scenario: Công thức cột được điền vào hàng mới

- **GIVEN** bảng phạm vi A1:C3, tiêu đề `Tên`, `SL`, `Gấp đôi`; C2 là `=B2*2`, C3 là `=B3*2`
- **WHEN** `cell.set cell=A4 text=Cường` được chạy
- **THEN** phạm vi bảng là A1:C4 và C4 chứa công thức `=B4*2`

#### Scenario: Hoàn tác thu bảng về như cũ cùng giá trị vừa gõ

- **GIVEN** bảng A1:B3 vừa được mở rộng thành A1:B4 do `cell.set cell=A4 text=Cường`
- **WHEN** hoàn tác một lần
- **THEN** A4 trống và phạm vi bảng là A1:B3

#### Scenario: Gõ cách bảng một hàng không mở rộng bảng

- **GIVEN** bảng phạm vi A1:B3, hàng 4 trống
- **WHEN** `cell.set cell=A5 text=x` được chạy
- **THEN** phạm vi bảng vẫn là A1:B3

#### Scenario: Gõ ngay dưới bảng nhưng ngoài các cột của bảng không mở rộng bảng

- **GIVEN** bảng phạm vi A1:B3
- **WHEN** `cell.set cell=C4 text=x` được chạy
- **THEN** phạm vi bảng vẫn là A1:B3

#### Scenario: Bảng có hàng tổng không mở rộng khi gõ dưới hàng tổng

- **GIVEN** bảng phạm vi A1:B4 có hàng tổng ở hàng 4
- **WHEN** `cell.set cell=A5 text=x` được chạy
- **THEN** phạm vi bảng vẫn là A1:B4 và hàng tổng vẫn ở hàng 4

#### Scenario: Xoá nội dung ô dưới bảng không mở rộng bảng

- **GIVEN** bảng phạm vi A1:B3, A4 trống
- **WHEN** `cell.set cell=A4 text=""` được chạy
- **THEN** phạm vi bảng vẫn là A1:B3

### Requirement: Inserting and deleting rows inside a table adjusts it

Inserting or deleting rows or columns within a table's range SHALL adjust the table's range,
its column formulas and its totals, and SHALL NOT disturb data outside the table in the same
rows unless the operation was asked to shift the whole sheet.

#### Scenario: Insert inside a table shifts only the table

- **WHEN** a table row is inserted and data sits to the right of the table in the same rows
- **THEN** the table gains a row and the data to the right is not shifted

#### Scenario: Deleting the last data row keeps the table

- **WHEN** the only data row of a table is deleted
- **THEN** the table remains with an empty data area, rather than being removed

#### Scenario: Xoá hết hàng dữ liệu giữ bảng với một hàng dữ liệu trống

- **GIVEN** bảng `BangHang` phạm vi A1:B3 (tiêu đề và hai hàng dữ liệu), hàng 4 và hàng 5 trống;
  E1 là `=SUM(BangHang[Số lượng])`
- **WHEN** `row.delete at=2 count=2` được chạy
- **THEN** bảng `BangHang` vẫn còn, phạm vi A1:B2, A2 và B2 trống, E1 ra 0 (không phải `#REF!`)
- **AND** sau đó `cell.set cell=B2 text=4` làm E1 ra 4

#### Scenario: Dữ liệu ngay dưới bảng không bị kéo vào bảng khi xoá hết hàng dữ liệu

- **GIVEN** bảng phạm vi A1:B3 và A4 chứa `Ghi chú` (ngoài bảng)
- **WHEN** `row.delete at=2 count=2` được chạy
- **THEN** phạm vi bảng là A1:B2, A2 và B2 trống, và `Ghi chú` nằm ở A3, ngoài bảng

#### Scenario: Hàng tổng còn sau khi xoá hết hàng dữ liệu

- **GIVEN** bảng phạm vi A1:B4 có hàng tổng ở hàng 4 tính tổng cột `Số lượng`
- **WHEN** `row.delete at=2 count=2` được chạy
- **THEN** phạm vi bảng là A1:B3: hàng 2 là hàng dữ liệu trống, hàng 3 là hàng tổng và ô tổng cột
  `Số lượng` ra 0

#### Scenario: Hoàn tác xoá hết hàng dữ liệu khôi phục bảng

- **GIVEN** bảng A1:B3 vừa bị xoá hết hàng dữ liệu như scenario đầu
- **WHEN** hoàn tác một lần
- **THEN** phạm vi bảng là A1:B3 với dữ liệu cũ và E1 ra 8
