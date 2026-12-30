## MODIFIED Requirements

### Requirement: Range and table conversion preserves content

Converting a range to a table SHALL create a table over it, detecting a header row with the
detection reported. Converting a table back to a range SHALL keep the values, the resolved
formatting and the formulas, replacing structured references with equivalent range references and
reporting the rewrite.

#### Scenario: Header detection is reported

- **WHEN** a range is converted to a table
- **THEN** whether a header row was detected is reported and can be overridden before confirming

#### Scenario: Structured references are rewritten on conversion back

- **WHEN** a table referenced by structured references is converted to a range
- **THEN** those formulas are rewritten to equivalent range references in one undo step, and the
  result reports how many were rewritten

#### Scenario: Formatting is preserved as resolved formats

- **WHEN** a banded table is converted to a range
- **THEN** the resulting cells keep their appearance as ordinary formatting

#### Scenario: Chuyển bảng về vùng thường báo số công thức đã viết lại

- **GIVEN** bảng `BangHang` phạm vi A1:B3; E1 là `=SUM(BangHang[Số lượng])`
- **WHEN** `table.convertToRange table=BangHang` được chạy
- **THEN** E1 thành `=SUM($B$2:$B$3)` và vẫn ra 8
- **AND** kết quả lệnh là thành công kèm thông báo bằng ngôn ngữ giao diện nêu đã viết lại 1 công thức

#### Scenario: Chuyển bảng không có công thức tham chiếu cũng báo số công thức

- **GIVEN** bảng `BangHang` không được công thức nào tham chiếu
- **WHEN** `table.convertToRange table=BangHang` được chạy
- **THEN** kết quả lệnh nêu đã viết lại 0 công thức
