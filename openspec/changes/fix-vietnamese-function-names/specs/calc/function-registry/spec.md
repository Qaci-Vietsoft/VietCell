## MODIFIED Requirements

### Requirement: Every function is declared in one registry

A function SHALL be declared with its interchange name, its category, its argument list, its
return shape, whether it is volatile, and a translatable description with per-argument help. The
registry SHALL be enumerable at run time and SHALL be the only source the interface, the command
line and the agent interface read.

#### Scenario: Registry is enumerable

- **WHEN** the catalogue is listed at run time
- **THEN** every function is reported with its name, category, arguments and description

#### Scenario: Duplicate declarations are rejected

- **WHEN** two declarations share a function name
- **THEN** a test fails naming the duplicate, rather than one silently winning

#### Scenario: One catalogue for every surface

- **WHEN** the interface, the command line and the agent interface each list functions
- **THEN** all three report the same set, which a test asserts

#### Scenario: Danh sách Hàm Việt Nam lấy từ danh mục hàm

- **WHEN** lệnh Hàm Việt Nam (`formulas.vnFunction`) chạy không tham số qua dòng lệnh hoặc giao diện tác
  tử, hoặc người dùng mở menu Công thức → Hàm Việt Nam
- **THEN** danh sách gồm đúng `VN.WORDS`, `VN.NAME`, `VN.LUNAR`, `VN.SOLAR`, mỗi hàm có cú pháp và mô tả
  tiếng Việt khi ngôn ngữ giao diện là tiếng Việt, và không có `DOCSO`, `BODAU`, `TACHTEN`, `TACHHO` hay
  `THUETNCN`

#### Scenario: Lệnh Hàm Việt Nam nhận tên không phân biệt hoa thường và từ chối tên ngoài danh mục

- **WHEN** `formulas.vnFunction function=vn.words` chạy
- **THEN** kết quả thành công, nêu `VN.WORDS` với cú pháp và mô tả của nó, và không ô nào thay đổi
- **WHEN** `formulas.vnFunction function=DOCSO` chạy
- **THEN** lệnh bị từ chối, thông báo nêu `VN.WORDS`, `VN.NAME`, `VN.LUNAR` và `VN.SOLAR`, không ô nào
  thay đổi và không thêm bước hoàn tác

#### Scenario: Chọn một hàm trong menu Hàm Việt Nam chèn đúng hàm đó

- **WHEN** A1 là ô hiện hành và người dùng chọn `VN.WORDS` trong menu Công thức → Hàm Việt Nam
- **THEN** hộp thoại Chèn hàm mở với ô công thức có sẵn `VN.WORDS()`
- **WHEN** người dùng sửa thành `VN.WORDS(1250000)` và xác nhận
- **THEN** A1 giữ công thức `=VN.WORDS(1250000)` và hiển thị `Một triệu hai trăm năm mươi nghìn`, và một
  lần hoàn tác làm A1 trống lại
