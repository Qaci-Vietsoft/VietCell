# Tasks

## 1. Kiểm thử scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [x] 1.1 Agent kiểm thử độc lập viết test cho tám scenario (`crates/engine/tests/goto_scenarios.rs`,
  `crates/ui/tests/it/editing_tools.rs`); ghi `test-report.md`. Agent triển khai không sửa các test này.

## 2. Cài đặt

- [x] 2.1 `edit.goTo` (ô, vùng, `Trang!vùng`, tên vùng) trong `crates/engine/src/cmd/goto.rs`;
  đăng ký trong registry; kiểm bằng test 1.1.
- [x] 2.2 `edit.goToSpecial` với `kind` = blanks, constants, formulas, errors, notes,
  currentRegion, lastCell; chỉ duyệt vùng đã dùng; kiểm bằng test 1.1.
- [x] 2.3 Hộp thoại, Ctrl+G/F5, nút ở Home > Find & Select (`crates/ui/src/`); chuỗi tiếng Việt;
  `cargo xtask reachability` có lối vào cho cả hai lệnh.

## 3. Xác minh

- [ ] 3.1 `cargo xtask ci --no-skips`; cập nhật `docs/process/tests.csv`.
- [ ] 3.2 Agent kiểm thử độc lập xác minh bản build; người duyệt ký nghiệm thu trước merge.
