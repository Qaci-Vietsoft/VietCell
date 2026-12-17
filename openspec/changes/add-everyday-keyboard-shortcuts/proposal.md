# Proposal

## Why

Người dùng Excel làm việc chủ yếu bằng bàn phím. VietCell đã có Ctrl+O/S/N/Z/Y/F/H/K/B/I/U/D/R,
Ctrl+`, Ctrl+Shift+L, F2, F9, mũi tên, Ctrl+mũi tên và Shift+mũi tên. Một số phím rất hay dùng
vẫn chưa có. Riêng Ctrl+9/0, Ctrl+Shift+9/0, Ctrl+Plus/Minus đã được viết trong commit
`dd95501` của PR #45, nhưng commit này không vào được `main` khi PR được merge.

Requirement "Keyboard navigation covers the documented movement set" (`ui/grid-view`) đã yêu
cầu chuyển trang tính bằng bàn phím và có bảng phím tắt được tài liệu hóa, khớp với phím đã cài.
Hiện cả hai điều này đều chưa có.

App: VietCell. CEL-02.6 (WBS 2.3 Home — Editing) và CEL-10.2 (WBS 2.11 View). Đợt: MVP.
PIC: HuyNV99. Nhánh: `add-everyday-keyboard-shortcuts`.

## What Changes

- Ẩn/hiện hàng, cột và chèn/xóa hàng, cột: Ctrl+9, Ctrl+0, Ctrl+Shift+9, Ctrl+Shift+0,
  Ctrl+Plus, Ctrl+Minus (lấy lại `dd95501`).
- Nhập nhanh: Ctrl+; (ngày hôm nay), Ctrl+Shift+; (giờ hiện tại), Alt+Enter (xuống dòng trong
  ô khi đang sửa), F4 (luân phiên `A1` → `$A$1` → `A$1` → `$A1` cho tham chiếu tại con trỏ
  khi đang sửa công thức).
- Chọn: Ctrl+A (vùng dữ liệu hiện tại, nhấn lần hai chọn cả trang tính), Ctrl+Space (cả cột),
  Shift+Space (cả hàng).
- Trang tính: Ctrl+PageDown / Ctrl+PageUp (trang tính kế tiếp / trước đó, bỏ qua trang ẩn).
- Lệnh: Alt+= (AutoSum), Ctrl+T (tạo bảng), Ctrl+Shift+4 (định dạng tiền tệ), Ctrl+Shift+5
  (định dạng phần trăm).
- Tài liệu `docs/keyboard-shortcuts.md` liệt kê mọi phím tắt, kèm một test đối chiếu bảng
  này với các phím đã cài.

**Ngoài phạm vi**: Ctrl+1 (hộp thoại Định dạng ô — cần hộp thoại mới, change riêng);
Ctrl+Alt+V (thuộc `add-paste-special`); Ctrl+G/F5 (thuộc `add-go-to-special`); phím tắt Alt
theo ribbon (KeyTips); tùy biến phím tắt.

## Capabilities

### New Capabilities

### Modified Capabilities
- `ui/grid-view`: thêm requirement cho nhóm phím nhập nhanh khi sửa ô, nhóm phím chọn/trang
  tính và nhóm phím lệnh; requirement điều hướng bàn phím hiện có giữ nguyên.

## Impact

- `crates/ui/src/shell.rs` (hàm `keyboard`), `crates/ui/src/editor.rs` (Alt+Enter, F4),
  `crates/ui/src/grid/selection.rs` (Ctrl+A vùng dữ liệu hiện tại).
- Chỉ gọi lệnh đã đăng ký: `row.format`, `column.format`, `row.insert`, `row.delete`,
  `column.insert`, `column.delete`, `cell.set`, `selection.set`, `sheet.activate`,
  `home.autoSum`, `insert.table`, `home.currency`, `home.percent`. Không thêm lệnh engine mới.
- Tài liệu mới `docs/keyboard-shortcuts.md`.
