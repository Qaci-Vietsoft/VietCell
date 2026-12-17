# Proposal

## Why

Excel có Ctrl+G/F5 (Đi tới) để nhảy tới một ô, vùng hoặc tên vùng, và "Đi tới mục đặc biệt"
(Go To Special) để chọn mọi ô trống, mọi ô có công thức hoặc mọi ô là hằng số. Người dùng hay
dùng thao tác này để điền ô trống hoặc soát công thức. VietCell chưa có cả hai. Requirement
điều hướng bàn phím của `ui/grid-view` đã yêu cầu "going to a named cell or range" nhưng chưa
cài đặt, còn nhóm Find & Select ở Home mới có Tìm và Thay thế.

App: VietCell. CEL-02.6 (WBS 2.3 Home — Editing: Find & Select). Đợt: MVP. PIC: HuyNV99.
Nhánh: `add-go-to-special`.

## What Changes

- Lệnh `edit.goTo` nhận tham chiếu ô, vùng (kể cả `Trang!A1`) hoặc tên vùng đã đặt, chọn nó và
  kích hoạt trang tính tương ứng; Ctrl+G và F5 mở hộp thoại nhập.
- Lệnh `edit.goToSpecial` chọn trong vùng chọn hiện tại (hoặc vùng đã dùng của trang tính nếu
  vùng chọn chỉ là một ô): ô trống, hằng số, công thức, ô lỗi, ô có ghi chú, vùng dữ liệu hiện
  tại, ô cuối cùng đã dùng. Kết quả là vùng chọn nhiều vùng con.
- Nhóm Find & Select ở tab Home có "Đi tới..." và "Đi tới mục đặc biệt...".

**Ngoài phạm vi**: các loại Go To Special ít dùng (khác biệt hàng/cột, ô phụ thuộc/tiền đề —
đã có ở Formula Auditing, đối tượng, định dạng có điều kiện, kiểm tra dữ liệu); danh sách các
vị trí đã đi tới gần đây.

## Capabilities

### New Capabilities

### Modified Capabilities
- `engine/editing-operations`: thêm requirement cho Đi tới và Đi tới mục đặc biệt.

## Impact

- Module lệnh mới `crates/engine/src/cmd/goto.rs` (đăng ký trong registry), dùng
  `SheetCells::within_used` để không duyệt cả trang tính.
- `crates/ui/src/` (hộp thoại, Ctrl+G/F5, nút ribbon), `crates/i18n/locales/vi-VN.toml`.
