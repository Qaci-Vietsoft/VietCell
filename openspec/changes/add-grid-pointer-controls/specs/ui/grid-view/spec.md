## ADDED Requirements

### Requirement: Pointer resize commits once on release

Giao diện SHALL cho kéo mép phải tiêu đề cột và mép dưới tiêu đề hàng, đổi con trỏ khi
trỏ vào mép, hiển thị xem trước trong lúc kéo, và chỉ ghi kích thước bằng lệnh đã đăng ký
khi thả chuột. Kích thước phải theo giới hạn lệnh hiện có. Nội dung ô và vùng chọn được
giữ nguyên; mọi nhãn/thông báo mới có tiếng Việt. Escape hủy thao tác đang kéo.

#### Scenario: Resize a column
- GIVEN A1 có chữ Việt và cột A rộng mặc định
- WHEN kéo mép A/B sang phải 40 pixel rồi thả
- THEN độ rộng cột A tăng 40 pixel qua column.format, chữ trong A1 và vùng chọn không đổi
- AND Ctrl+Z một lần khôi phục độ rộng ban đầu

#### Scenario: Resize a row and cancel a second drag
- GIVEN hàng 2 đang hiển thị
- WHEN kéo mép dưới hàng 2 xuống 20 pixel rồi thả
- THEN chiều cao tăng 20 pixel qua row.format
- WHEN bắt đầu kéo lần nữa rồi nhấn Escape và thả chuột
- THEN chiều cao và nội dung giữ như trước lần kéo bị hủy, không thêm bước undo

### Requirement: Fill handle copies a source row down through registered commands

Giao diện SHALL có nút vuông ở góc phải dưới ô/vùng chọn một hàng. Kéo nút xuống SHALL
xem trước vùng đích, tự cuộn khi tới đáy viewport, và khi thả SHALL điền toàn bộ các cột
của hàng nguồn tới hàng đích qua lệnh engine. Công thức tương đối/tuyệt đối/hỗn hợp,
định dạng, ghi đè và một bước undo dùng đúng hợp đồng home.fillDown. Chỉ một vùng liên
tục được hỗ trợ; không hiện nút thao tác sai cho nhiều vùng hoặc nhiều hàng nguồn.

#### Scenario: Fill relative and fixed references
- GIVEN B2 có =A2*$D$1 và A2:A6 có dữ liệu, B3:B6 đang rỗng
- WHEN kéo nút góc B2 xuống B6 rồi thả
- THEN B3 có =A3*$D$1 tới B6 có =A6*$D$1 và các kết quả được tính đúng
- AND Ctrl+Z một lần xóa các nội dung vừa điền, không đổi B2 hoặc cột A

#### Scenario: Fill a row of formulas over existing destinations
- GIVEN B2:C2 có công thức và định dạng, B3:C5 có giá trị cũ
- WHEN kéo góc vùng B2:C2 xuống hàng 5 rồi thả
- THEN B3:C5 được ghi đè bằng công thức điều chỉnh và định dạng từ hàng nguồn
- AND Ctrl+Z một lần khôi phục toàn bộ các giá trị cũ

#### Scenario: Preview and Escape preserve the workbook
- GIVEN B2 đang chọn
- WHEN giữ kéo nút xuống hàng 8, chưa thả
- THEN chỉ vùng xem trước thay đổi, nội dung và undo của workbook không đổi
- WHEN nhấn Escape và thả chuột
- THEN không ô nào được điền

#### Scenario: Double click fills to adjacent data end
- GIVEN A2:A20 có dữ liệu liên tục, A21 trống và B2 có công thức
- WHEN nhấp đúp nút kéo tại B2
- THEN B3:B20 được điền, B21 giữ nguyên và có thể hoàn tác một lần

#### Scenario: Auto scroll and bounded failure
- GIVEN hàng đích nằm dưới viewport hiện tại
- WHEN giữ kéo nút gần đáy viewport
- THEN viewport cuộn để chọn được hàng dưới, dừng ở giới hạn bảng tính
- AND yêu cầu vượt giới hạn engine bị từ chối có thông báo tiếng Việt và không sửa dữ liệu
