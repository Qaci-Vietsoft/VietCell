# Proposal

## Why

Nhấn đúp vào đường biên tiêu đề cột để cột vừa khít nội dung là thao tác Excel rất hay dùng.
Spec `ui/grid-view` đã yêu cầu tự động vừa khít (autofit) bằng chuột và bàn phím, và mô hình đã
có `autofit_col`. Tuy nhiên chưa có lệnh nào gọi nó: `column.format` chỉ nhận `size`,
`resetSize` và `visibility`, nhấn đúp biên tiêu đề không làm gì, ribbon cũng không có mục
AutoFit.

App: VietCell. CEL-02.5 (WBS 2.3 Home — Cells: Format độ rộng). Đợt: MVP. PIC: HuyNV99.
Nhánh: `add-autofit-rows-columns`.

## What Changes

- `column.format` và `row.format` nhận thêm tham số `autofit`, áp cho mọi cột hoặc hàng được chọn.
- Nhấn đúp vào đường biên bên phải tiêu đề cột (hoặc đường biên dưới tiêu đề hàng) sẽ tự động
  vừa khít cột hoặc hàng đó; nếu cột hoặc hàng đó nằm trong vùng chọn thì áp cho cả vùng chọn.
- Ribbon Home > Định dạng có "Tự động vừa khít độ rộng cột" và "Tự động vừa khít chiều cao hàng".
- Độ rộng đo theo văn bản đã hiển thị (sau định dạng số và font), kể cả chữ tiếng Việt có dấu
  chồng; cột trống trở về độ rộng chuẩn; giới hạn bởi độ rộng tối đa đã có.
- Một lần vừa khít là một bước hoàn tác.

**Ngoài phạm vi**: tự động vừa khít khi đang gõ (Excel tự giãn chiều cao hàng khi ngắt dòng —
change khác); vừa khít theo một vùng ô con thay vì cả cột.

## Capabilities

### New Capabilities

### Modified Capabilities
- `ui/grid-view`: thêm requirement cụ thể cho nhấn đúp biên tiêu đề và cách đo; requirement
  "Rows and columns can be resized, autofitted and hidden by pointer and keyboard" giữ nguyên.

## Impact

- `crates/engine/src/cmd/` (lệnh `column.format`/`row.format`), `crates/model/src/sheet/dimensions.rs`
  (dùng `autofit_col`, thêm tương ứng cho hàng nếu chưa có).
- `crates/ui/src/grid.rs` (đo văn bản hiển thị, nhấn đúp biên), `crates/ui/src/gridcraft/ribbon.rs`.
