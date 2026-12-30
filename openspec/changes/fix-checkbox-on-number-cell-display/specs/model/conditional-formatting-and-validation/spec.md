## ADDED Requirements

### Requirement: Ô chọn giữ giá trị không phải TRUE/FALSE hiển thị đúng giá trị đó

Dấu hiệu ô chọn (checkbox) SHALL NOT được đọc như một mã định dạng số. Một ô chọn đang giữ giá trị không
phải `TRUE` hoặc `FALSE` (số, văn bản, ngày, lỗi) SHALL hiển thị giá trị đó như định dạng General ở mọi
nơi hiển thị giá trị ô: lưới, xuất CSV và văn bản, sao chép, in. Lưới SHALL chỉ vẽ hộp kiểm, và chỉ báo
trạng thái chọn cho trình đọc màn hình, khi ô chọn giữ `TRUE`, `FALSE` hoặc trống.

#### Scenario: Ô chọn trên ô có số và văn bản xuất ra đúng giá trị

- **WHEN** A1 = `10`, A2 = `Hà`, A3 trống; vùng A1:A3 được đặt ô chọn (`insert.checkbox`) rồi xuất CSV
- **THEN** CSV ghi A1 là `10`, A2 là `Hà`, A3 là `FALSE`, và không ô nào chứa chuỗi `checkbox` hay
  `c0eckbox`

#### Scenario: Ô chọn trên ô có số thập phân và số âm hiển thị theo General

- **WHEN** B1 = `1234,5` và B2 = `-3` trong sổ tính vi-VN; B1:B2 được đặt ô chọn rồi xuất CSV
- **THEN** CSV ghi B1 và B2 giống hệt khi xuất hai ô đó với định dạng General, không có ô chọn

#### Scenario: Ô chọn giữ TRUE/FALSE không đổi cách hiển thị

- **WHEN** C1 trống được đặt ô chọn, chuyển trạng thái một lần (`cell.toggleCheckbox`), rồi xuất CSV và
  xem trên lưới
- **THEN** CSV ghi C1 là `TRUE`, và lưới vẽ C1 là hộp kiểm đã chọn với trạng thái "đã chọn" cho trình đọc
  màn hình

#### Scenario: Lưới hiện số thay cho hộp kiểm trên ô chọn có số

- **WHEN** A1 = `10` được đặt ô chọn và lưới được vẽ
- **THEN** ô A1 hiện chữ `10`, không vẽ hộp kiểm và không báo cho trình đọc màn hình là ô chọn
