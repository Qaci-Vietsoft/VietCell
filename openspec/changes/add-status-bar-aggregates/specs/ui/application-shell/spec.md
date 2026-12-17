# Delta cho ui/application-shell

## ADDED Requirements

### Requirement: Tập tổng hợp trên thanh trạng thái có mặc định và bật thêm được

Mặc định thanh trạng thái SHALL hiện Trung bình, Đếm và Tổng của vùng chọn. Người dùng SHALL bật
hoặc tắt từng phép trong tập Trung bình, Đếm, Đếm số, Nhỏ nhất, Lớn nhất, Tổng bằng menu chuột
phải trên thanh trạng thái, và lựa chọn SHALL được giữ giữa các lần mở ứng dụng.

#### Scenario: Bật thêm Lớn nhất và giữ sau khi mở lại
- GIVEN người dùng bật "Lớn nhất" từ menu chuột phải của thanh trạng thái
- WHEN ứng dụng được đóng, mở lại, rồi người dùng chọn A1:A2 chứa 3 và 8
- THEN thanh trạng thái hiện "Lớn nhất: 8"

#### Scenario: Tắt Tổng
- GIVEN người dùng tắt "Tổng"
- WHEN người dùng chọn một vùng số
- THEN thanh trạng thái không hiện Tổng nhưng vẫn hiện Trung bình và Đếm

### Requirement: Tổng hợp tính theo loại ô và theo locale

Đếm SHALL tính mọi ô không trống trong vùng chọn; các phép còn lại SHALL chỉ tính ô có giá trị
số. Một phép không có ô số nào SHALL bị ẩn thay vì hiện 0. Vùng chọn chỉ một ô SHALL không hiện
tổng hợp. Số SHALL được định dạng theo locale đang dùng.

#### Scenario: Vùng có cả số và chữ theo vi-VN
- GIVEN locale vi-VN và A1:A3 chứa 1000, 234,5 và chữ "ghi chú"
- WHEN người dùng chọn A1:A3
- THEN thanh trạng thái hiện "Trung bình: 617,25", "Đếm: 3" và "Tổng: 1.234,5"

#### Scenario: Chỉ có chữ thì chỉ hiện Đếm
- GIVEN B1:B2 chỉ chứa chữ
- WHEN người dùng chọn B1:B2
- THEN thanh trạng thái hiện "Đếm: 2" và không hiện Tổng hay Trung bình

#### Scenario: Một ô thì không hiện tổng hợp
- GIVEN A1 chứa 5
- WHEN người dùng chọn riêng A1
- THEN không có giá trị tổng hợp nào được hiện

#### Scenario: Chọn cả cột
- GIVEN cột A có 5 số ở A1:A5 và phần còn lại của cột trống
- WHEN người dùng bấm tiêu đề cột A
- THEN thanh trạng thái hiện tổng của 5 số đó, tính trong dưới 50 ms
