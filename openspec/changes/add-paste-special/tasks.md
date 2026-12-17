# Tasks

## 1. Kiểm thử scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [x] 1.1 Agent kiểm thử độc lập viết test cho mọi scenario của requirement "Paste special
  selects what is pasted" và hai requirement mới (`crates/engine/tests/paste_special_scenarios.rs`,
  `crates/ui/tests/it/`); ghi `test-report.md`. Agent triển khai không sửa các test này.

## 2. Lệnh

- [x] 2.1 `edit.pasteSpecial` với tham số `what`, `operation`, `transpose`, `skipBlanks`
  (`crates/engine/src/cmd/clipboard.rs`); kiểm bằng test 1.1.
- [x] 2.2 Biến thể định dạng, định dạng số, kiểm tra dữ liệu, độ rộng cột, trừ viền, liên kết
  (`crates/engine/src/cmd/clipboard.rs`); kiểm bằng test 1.1.
- [x] 2.3 Nguồn văn bản hệ thống chỉ nhận "Giá trị", các biến thể khác trả `Unsupported` có lý do.

## 3. Giao diện

- [x] 3.1 Hộp thoại Dán đặc biệt, Ctrl+Alt+V, menu chuột phải, nút ribbon (`crates/ui/src/`);
  thêm vào `docs/interface-testing.md`; kiểm bằng test UI 1.1.
- [x] 3.2 Chuỗi tiếng Việt (`crates/i18n/locales/vi-VN.toml`); `cargo xtask i18n-report` không tăng.

## 4. Xác minh

- [ ] 4.1 `cargo xtask ci --no-skips` trên nhánh; cập nhật `docs/process/tests.csv`.
- [ ] 4.2 Agent kiểm thử độc lập xác minh bản build và cập nhật `test-report.md`; người duyệt
  ký nghiệm thu trước merge.
