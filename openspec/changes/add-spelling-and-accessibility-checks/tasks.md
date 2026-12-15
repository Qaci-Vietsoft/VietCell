# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-spelling-and-accessibility-checks --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `review.spelling`, `review.addToDictionary`, `review.changeSpelling`, `review.workbookStatistics` và `review.checkAccessibility` từ delta spec đã duyệt và lưu lượt RED.

## 2. Lệnh engine và từ điển người dùng (adapt từ GridCraft)
- [ ] 2.1 Bổ sung lưu trữ từ điển người dùng trong `crates/engine/src/settings/` và bộ nạp từ điển có giới hạn, hỗ trợ chuẩn hoá NFC và kiểm thử trên Windows/wasm32.
- [ ] 2.2 Cài đặt `review.spelling`, `review.addToDictionary` và `review.changeSpelling` trong `crates/engine/src/cmd/spelling.rs` (đăng ký trong `registry.rs`), kèm unit test và undo một bước.
- [ ] 2.3 Cài đặt `review.workbookStatistics` và `review.checkAccessibility` trong `crates/engine/src/cmd/review.rs`, kèm unit test bao phủ ảnh/hình/biểu đồ thiếu alt text, ô gộp và tên sheet mặc định.
- [ ] 2.4 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện, CLI/MCP và xác minh
- [ ] 3.1 Thêm hộp thoại Kiểm tra chính tả (`F7`), Thống kê sổ làm việc và Kiểm tra khả năng truy cập trong `crates/ui/`, gắn nút ribbon Review, điều hướng bàn phím + AccessKit và kiểm tra reachability CLI/MCP.
- [ ] 3.2 Cập nhật `docs/process/wbs.csv` (CEL-09.1, CEL-09.2) và các sổ theo dõi chỉ sau khi có bằng chứng.
- [ ] 3.3 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
