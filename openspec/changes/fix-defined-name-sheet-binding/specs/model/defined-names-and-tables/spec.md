## ADDED Requirements

### Requirement: Tham chiếu không kèm trang trong định nghĩa gõ vào được gắn trang

Khi một tên được định nghĩa hoặc thay định nghĩa bằng văn bản người dùng gõ, mỗi tham chiếu ô hoặc
vùng không kèm tên trang trong định nghĩa SHALL được gắn tên trang trước khi lưu: trang đang hoạt động
với tên phạm vi sổ tính, chính trang phạm vi với tên phạm vi một trang. Tham chiếu đã kèm trang, hằng
số, tên khác và tham số LAMBDA SHALL NOT bị đổi.

#### Scenario: Tên phạm vi sổ tính gắn trang đang hoạt động và dùng được ở trang khác

- **WHEN** `Trang 1` đang hoạt động, A1:A3 của `Trang 1` chứa 1, 2, 3, lệnh
  `formula.defineName name=Unq definition="=$A$1:$A$3"` chạy, rồi trang `S2` được thêm và ô A1 của `S2`
  nhập `=SUM(Unq)`
- **THEN** `formulas.listNames` hiện định nghĩa `='Trang 1'!$A$1:$A$3`, ô A1 của `S2` là 6, và XLSX lưu
  ra có `<definedName name="Unq">'Trang 1'!$A$1:$A$3</definedName>`

#### Scenario: Tên đã gắn trang dời theo khi chèn hàng

- **WHEN** A1:A10 của `Trang 1` chứa 1, 2, 4, …, 512, tên `Unq` được định nghĩa `=$A$3:$A$6` khi
  `Trang 1` đang hoạt động, E1 là `=SUM(Unq)`, rồi lệnh `row.insert at=4 count=2` chạy trên `Trang 1`
- **THEN** định nghĩa của `Unq` là `='Trang 1'!$A$3:$A$8` và E1 vẫn là 60

#### Scenario: Tên đã gắn trang đi theo khi cắt dán

- **WHEN** A1 của `Trang 1` chứa 1, tên `Ten` được định nghĩa `=$A$1`, C1 là `=SUM(Ten)`, rồi A1 được cắt
  (`edit.cut`) và dán vào E5 (`edit.paste`)
- **THEN** định nghĩa của `Ten` là `='Trang 1'!$E$5` và C1 vẫn là 1

#### Scenario: Tên phạm vi một trang gắn trang phạm vi

- **WHEN** sổ có `Trang 1` và `Trang 2`, `Trang 1` đang hoạt động và lệnh
  `formula.defineName name=UnqT2 scope="Trang 2"
  definition="=$A$3:$A$6"` chạy
- **THEN** định nghĩa của `UnqT2` là `='Trang 2'!$A$3:$A$6`

#### Scenario: Biểu thức trộn chỉ gắn trang cho tham chiếu không kèm trang

- **WHEN** `Trang 1` đang hoạt động và tên `Hon` được định nghĩa
  `=SUM($A$1:$A$2;S2!$B$1)+0,5`, tên `Gap` được định nghĩa `=LAMBDA(x;x*2)`
- **THEN** định nghĩa của `Hon` là `=SUM('Trang 1'!$A$1:$A$2,S2!$B$1)+0.5` ở dạng lưu, và định nghĩa của
  `Gap` không có tên trang nào
