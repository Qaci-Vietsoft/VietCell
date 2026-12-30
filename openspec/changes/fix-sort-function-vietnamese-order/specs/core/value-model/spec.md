## MODIFIED Requirements

### Requirement: Comparison and ordering across kinds

Comparing values of different kinds SHALL order them blank-equivalent, then numbers, then text,
then logicals, so sorting and lookup are total and deterministic. Text comparison SHALL be
case-insensitive for equality and SHALL use the active locale collation for ordering.

Hàm sắp xếp trong công thức, phép so sánh thứ tự và tra cứu gần đúng SHALL dùng cùng collation với
lệnh Sắp xếp của cùng locale.

#### Scenario: Number sorts before text

- **WHEN** the number 10 and the text for the digit 2 are compared
- **THEN** the number sorts before the text

#### Scenario: Case-insensitive equality

- **WHEN** a Vietnamese place name is compared for equality with the same name in lower case
- **THEN** they are equal

#### Scenario: Vietnamese ordering uses locale collation

- **WHEN** the place names Da Nang, Can Tho and Dak Lak, written with their Vietnamese
  diacritics, are ordered under vi-VN collation
- **THEN** Can Tho comes first and the two names beginning with the Vietnamese letter D-with-stroke
  follow it, that letter ordering after plain D as Vietnamese alphabetical order requires

#### Scenario: SORT xếp theo bảng chữ cái tiếng Việt

- **WHEN** locale dữ liệu là vi-VN, A1:A3 chứa `Ân`, `Dê`, `Ăn` và B1 nhập `=SORT(A1:A3)`, C1 nhập
  `=SORT(A1:A3;1;-1)`
- **THEN** B1:B3 là `Ăn`, `Ân`, `Dê` và C1:C3 là `Dê`, `Ân`, `Ăn`

#### Scenario: SORT xếp Đ sau D và dấu thanh theo thứ tự từ điển

- **WHEN** locale dữ liệu là vi-VN và ô nhập `=SORT({"Em";"Đức";"Dũng"})` và
  `=SORT({"Bạ";"Bá";"Bã";"Bả";"Bà";"Ba"})`
- **THEN** kết quả lần lượt là `Dũng`, `Đức`, `Em` và `Ba`, `Bà`, `Bả`, `Bã`, `Bá`, `Bạ`

#### Scenario: SORTBY và lệnh Sắp xếp cho cùng thứ tự với SORT

- **WHEN** locale dữ liệu là vi-VN, A1:A6 chứa `Ôn`, `Ơn`, `An`, `Ân`, `Ăn`, `Ánh`; B1 nhập
  `=SORTBY(A1:A6;A1:A6)`; một bản sao của A1:A6 ở D1:D6 được xếp tăng bằng lệnh `data.sort`
- **THEN** B1:B6 và D1:D6 đều là `An`, `Ánh`, `Ăn`, `Ân`, `Ôn`, `Ơn`

#### Scenario: Phép so sánh văn bản theo bảng chữ cái tiếng Việt

- **WHEN** locale dữ liệu là vi-VN, A1:A3 chứa `Ân`, `Dê`, `Ăn` và các ô nhập `="Ân">"Ăn"`,
  `="Đà"<"Em"`, `=SUMPRODUCT(--(A1:A3>"D"))`
- **THEN** kết quả lần lượt là TRUE, TRUE, 1

#### Scenario: Phép bằng vẫn bỏ qua hoa thường, giữ dấu

- **WHEN** locale dữ liệu là vi-VN và các ô nhập `="Đà Nẵng"="đà nẵng"` và `="Đà Nẵng"="Da Nang"`
- **THEN** kết quả lần lượt là TRUE và FALSE

#### Scenario: Tra cứu gần đúng trên danh sách đã xếp

- **WHEN** locale dữ liệu là vi-VN, A1:A3 chứa `Ăn`, `Ân`, `Dê` và ô nhập `=MATCH("Âu";A1:A3;1)`
- **THEN** kết quả là 2

#### Scenario: en-US giữ thứ tự hiện nay

- **WHEN** locale dữ liệu là en-US và ô nhập `=SORT({"b";"C";"a"})` và `="Ân">"Ăn"`
- **THEN** kết quả lần lượt là `a`, `b`, `C` và FALSE, như trước change này
