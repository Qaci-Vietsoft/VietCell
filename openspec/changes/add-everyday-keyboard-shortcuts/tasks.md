# Tasks

## 1. Kiểm thử scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử độc lập viết test cho mười một scenario (`crates/ui/tests/it/keyboard_shortcuts.rs`);
  ghi `test-report.md`. Agent triển khai không sửa các test này.

## 2. Cài đặt

- [ ] 2.1 Lấy lại `dd95501` (Ctrl+9/0, Ctrl+Shift+9/0, Ctrl+Plus/Minus) lên nhánh, giải xung đột
  (`crates/ui/src/shell.rs`); kiểm bằng test 1.1.
- [ ] 2.2 Ctrl+; và Ctrl+Shift+; theo locale; Alt+Enter và F4 trong trình sửa ô và thanh công
  thức (`crates/ui/src/editor.rs`, `crates/ui/src/shell.rs`).
- [ ] 2.3 Ctrl+A (vùng dữ liệu hiện tại), Ctrl+Space, Shift+Space (`crates/ui/src/grid/selection.rs`).
- [ ] 2.4 Ctrl+PageDown/PageUp, Alt+=, Ctrl+T, Ctrl+Shift+4/5 (`crates/ui/src/shell.rs`).
- [ ] 2.5 `docs/keyboard-shortcuts.md` và test đối chiếu; tên test UI ghi trong
  `docs/interface-testing.md`.

## 3. Xác minh

- [ ] 3.1 `cargo xtask ci --no-skips`; cập nhật `docs/process/tests.csv`.
- [ ] 3.2 Agent kiểm thử độc lập xác minh bản build; người duyệt ký nghiệm thu trước merge.
