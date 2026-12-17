# Proposal

## Why

Dán đặc biệt (Paste Special) là thao tác Excel dùng hằng ngày: dán chỉ giá trị để bỏ công
thức, dán định dạng, đổi hàng thành cột. Spec `engine/editing-operations` đã có requirement
"Paste special selects what is pasted" nhưng chưa cài đặt: lệnh `edit.paste` hiện chỉ nhận
`text` và `useInternal`, không có biến thể nào, và giao diện không có lối vào.

App: VietCell. CEL-02.1 (WBS 2.3 Home — Clipboard, Format Painter). Đợt: MVP. PIC: HuyNV99.
Nhánh: `add-paste-special`.

## What Changes

- Lệnh `edit.pasteSpecial` cài đặt requirement đã có: chỉ giá trị, chỉ công thức, chỉ định
  dạng, chỉ định dạng số, chỉ kiểm tra dữ liệu, chỉ độ rộng cột, tất cả trừ viền, dán liên kết;
  kèm đổi chiều (transpose), phép cộng/trừ/nhân/chia với ô đích và bỏ qua ô trống.
- Hộp thoại Dán đặc biệt mở bằng Ctrl+Alt+V, menu chuột phải của lưới và nút mũi tên dưới Dán
  ở tab Home.
- Thao tác chỉ dùng clipboard nội bộ của VietCell; nội dung dán từ ứng dụng khác (chỉ có văn
  bản) chỉ có biến thể "chỉ giá trị", các biến thể khác báo không khả dụng.
- Một lần dán đặc biệt là một bước hoàn tác.

**Ngoài phạm vi**: dán ảnh/HTML từ ứng dụng khác (clipboard hệ điều hành ngoài văn bản);
dán đặc biệt nhiều vùng không liền kề.

## Capabilities

### New Capabilities

### Modified Capabilities
- `engine/editing-operations`: thêm requirement về lối vào hộp thoại và giới hạn khi nguồn là
  văn bản từ ứng dụng khác. Requirement "Paste special selects what is pasted" giữ nguyên.

## Impact

- `crates/engine/src/cmd/clipboard.rs` (lệnh mới, tái dùng snapshot clipboard nội bộ).
- `crates/ui/src/` (hộp thoại, Ctrl+Alt+V, menu chuột phải, ribbon Home).
- `crates/i18n/locales/vi-VN.toml` (chuỗi giao diện).
- Không thêm phụ thuộc mới.
