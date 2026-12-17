# Delta cho ui/grid-view

## ADDED Requirements

### Requirement: Nhấn đúp biên tiêu đề để vừa khít cột hoặc hàng

Hệ thống SHALL đặt độ rộng cột vừa khít văn bản dài nhất đang hiển thị trong cột khi người dùng
nhấn đúp vào đường biên phải của tiêu đề cột, và SHALL đặt chiều cao hàng vừa khít nội dung cao
nhất khi nhấn đúp vào đường biên dưới của tiêu đề hàng. Nếu cột hoặc hàng đó nằm trong vùng chọn
thì hệ thống SHALL áp cho mọi cột hoặc hàng được chọn. Mỗi lần vừa khít SHALL là một bước hoàn tác.

#### Scenario: Cột vừa khít chữ dài nhất
- GIVEN cột B có B1 "Hà Nội" và B2 "Thành phố Hồ Chí Minh"
- WHEN người dùng nhấn đúp biên phải tiêu đề cột B
- THEN cột B đủ rộng để B2 hiện trọn mà không bị cắt hay tràn sang C

#### Scenario: Áp cho nhiều cột được chọn
- GIVEN người dùng chọn tiêu đề cột A đến C, mỗi cột có chữ dài khác nhau
- WHEN người dùng nhấn đúp biên phải tiêu đề cột B
- THEN cả ba cột đều vừa khít nội dung của riêng cột đó

#### Scenario: Cột trống trở về độ rộng chuẩn
- GIVEN cột D không có dữ liệu và đang rộng gấp ba độ rộng chuẩn
- WHEN người dùng nhấn đúp biên phải tiêu đề cột D
- THEN cột D có độ rộng chuẩn

#### Scenario: Văn bản cực dài bị giới hạn
- GIVEN E1 chứa một chuỗi 5000 ký tự
- WHEN người dùng tự động vừa khít cột E
- THEN cột E có đúng độ rộng tối đa cho phép và không báo lỗi

#### Scenario: Hàng vừa khít chữ ngắt dòng có dấu
- GIVEN A1 bật ngắt dòng và chứa ba dòng chữ tiếng Việt có dấu chồng như "Ở", "Ặ"
- WHEN người dùng nhấn đúp biên dưới tiêu đề hàng 1
- THEN hàng 1 đủ cao để cả ba dòng và các dấu hiện trọn

### Requirement: Tự động vừa khít có lối vào từ ribbon và lệnh

Ribbon Home > Định dạng SHALL có "Tự động vừa khít độ rộng cột" và "Tự động vừa khít chiều cao
hàng", và các lệnh `column.format` và `row.format` SHALL nhận tham số `autofit` để thao tác này
chạy được từ bàn phím, dòng lệnh và tự động hóa.

#### Scenario: Vừa khít từ dòng lệnh
- GIVEN một sổ tính có cột A chứa "Nguyễn Thị Minh Khai"
- WHEN tự động hóa chạy `column.format range=A:A autofit=true`
- THEN cột A rộng hơn độ rộng chuẩn và lệnh báo thành công

#### Scenario: Hoàn tác vừa khít
- GIVEN cột A vừa được tự động vừa khít từ ribbon
- WHEN người dùng hoàn tác một lần
- THEN cột A trở lại độ rộng trước đó
