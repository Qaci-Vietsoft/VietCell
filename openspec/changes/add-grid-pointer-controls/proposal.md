# Proposal

## Why

Bản exe đã có lệnh chỉnh hàng/cột và điền công thức nhưng chưa có thao tác kéo chuột,
nên không demo được luồng bảng tính quen thuộc. PIC yêu cầu sửa gấp để demo.

App: VietCell. CEL-02.5 (WBS 2.3 Home), CEL-02.6 (WBS 2.3 Home),
CEL-06.1 (WBS 2.7 Formulas). PIC: HuyNV99. Nhánh: add-grid-pointer-controls.

## What Changes

- Kéo mép phải tiêu đề cột / mép dưới tiêu đề hàng để đổi độ rộng / chiều cao;
  có con trỏ và đường xem trước, thả chuột mới ghi thay đổi, Ctrl+Z hoàn tác một lần.
- Có nút vuông tại góc phải dưới ô hoặc vùng một hàng đang chọn; kéo xuống để sao chép
  công thức, định dạng và giá trị xuống vùng đích. Tham chiếu tương đối đổi theo hàng;
  tham chiếu tuyệt đối và hỗn hợp giữ đúng quy tắc. Ghi đè vùng đích theo thao tác kéo.
- Kéo gần đáy vùng nhìn tự cuộn; Escape hủy, không sửa ô khi chỉ đang kéo xem trước.
- Nhấp đúp nút vuông để điền xuống cuối vùng dữ liệu liên tục ở cột liền kề.
- Dùng lại lệnh engine hiện có, giữ phiên bản tiếng Việt và một bước undo cho mỗi thao tác.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `ui/grid-view`: bổ sung tiêu chí thao tác kéo hàng/cột và nút kéo công thức xuống.

## Impact

`crates/ui/src/grid/`, xử lý action trong shell, test pointer độc lập, bản dịch nếu cần,
tài liệu thao tác, provenance GridCraft và binary demo. Reuse `row.format`,
`column.format`, `selection.set` và `home.fillDown`; không thay engine tính toán.

## Out of scope

Không hứa đầy đủ mọi thao tác của Excel. Đợt demo ưu tiên kéo xuống từ một ô/vùng một
hàng; điền ngang/lên trên, di chuyển ô, resize object, bảng/pivot và menu kiểu autofill
khác không nằm trong change này. Lệnh định dạng chính xác hiện có tiếp tục dùng được.
Không đánh dấu các dòng MVP broad hoàn tất. G1 và review PR cần bằng chứng người thật.

## Duyệt G1

Trạng thái: G1 được người dùng xác nhận trong hội thoại sau khi được hướng dẫn duyệt
proposal/delta của change tại commit `ae0261e`. Xem `approval.md` để biết chính xác
lời xác nhận và giới hạn phạm vi. Phê duyệt PR và QA sau build vẫn là các cổng riêng.
