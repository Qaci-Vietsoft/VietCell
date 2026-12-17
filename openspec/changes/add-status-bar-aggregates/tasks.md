# Tasks

## 1. Kiểm thử scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [x] 1.1 Agent kiểm thử độc lập viết test cho sáu scenario của hai requirement mới
  (`crates/ui/tests/it/status.rs`); ghi `test-report.md`. Agent triển khai không sửa các test này.

## 2. Cài đặt

- [x] 2.1 Hàm tính tổng hợp vùng chọn, chỉ duyệt phần có dữ liệu (`crates/ui/src/shell.rs`
  hoặc module mới `crates/ui/src/shell/status.rs`); kiểm bằng unit test và test 1.1.
- [x] 2.2 Hiển thị trên thanh trạng thái theo locale; menu chuột phải bật/tắt; lưu trong cài
  đặt ứng dụng; kiểm bằng test 1.1.
- [x] 2.3 Chuỗi tiếng Việt; tên test UI mới ghi trong `docs/interface-testing.md`.

## 3. Xác minh

- [ ] 3.1 `cargo xtask ci --no-skips`; cập nhật `docs/process/tests.csv`.
- [ ] 3.2 Agent kiểm thử độc lập xác minh bản build; người duyệt ký nghiệm thu trước merge.
