# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [x] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và delta `spec.md`; chạy `openspec validate add-row-column-insert-delete --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `row.insert`, `row.delete`, `column.insert`, `column.delete` từ delta spec và lưu lượt RED.

## 2. Hoàn thiện model và engine
- [ ] 2.1 Sửa lỗi khởi tạo `LineInfo { default_style, .. }` trong `crates/model/src/lines/index.rs` và hoàn thiện hàm dịch chuyển ô/ghi chú/siêu liên kết/axis.
- [ ] 2.2 Hoàn thiện `crates/engine/src/cmd/row_col_ops.rs` với viết lại công thức cấu trúc (`#REF!` khi xóa ô được tham chiếu) và giao dịch undo một bước.
- [ ] 2.3 Bổ sung bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml`, nối điều khiển ribbon Home trong `crates/ui/src/gridcraft/ribbon.rs`, ghi nhận GridCraft vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Xác minh
- [ ] 3.1 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
