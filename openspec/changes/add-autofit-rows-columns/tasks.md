# Tasks

## 1. Kiểm thử scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [x] 1.1 Agent kiểm thử độc lập viết test cho bảy scenario (`crates/engine/tests/` cho lệnh,
  `crates/ui/tests/it/axis_format.rs` cho nhấn đúp và ribbon); ghi `test-report.md`. Agent triển
  khai không sửa các test này.

## 2. Cài đặt

- [x] 2.1 Tham số `autofit` cho `column.format`/`row.format`, nhận độ đo từ giao diện hoặc ước
  lượng khi chạy không giao diện (`crates/engine/src/cmd/`); kiểm bằng test 1.1.
- [x] 2.2 Vừa khít chiều cao hàng trong mô hình nếu chưa có (`crates/model/src/sheet/dimensions.rs`).
  Không cần hàm mới: lệnh `row.format autofit=true` đặt chiều cao qua trục hàng sẵn có.
- [x] 2.3 Đo văn bản hiển thị và nhấn đúp biên tiêu đề (`crates/ui/src/grid.rs`); mục ribbon
  (`crates/ui/src/gridcraft/ribbon.rs`); test UI ghi trong `docs/interface-testing.md`.

## 3. Xác minh

- [ ] 3.1 `cargo xtask ci --no-skips`; cập nhật `docs/process/tests.csv`.
- [ ] 3.2 Agent kiểm thử độc lập xác minh bản build; người duyệt ký nghiệm thu trước merge.
