# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-tables-and-design-tab --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `insert.table`, `table.*`, hộp thoại Định dạng thành bảng và tab Thiết kế bảng từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Hoàn thiện `crates/model/src/table.rs` và `crates/model/src/sheet/mod.rs`: tên duy nhất, vùng, cột, hàm tổng và tùy chọn kiểu dáng; kiểm tra bằng `cargo test -p vietcell-model`.
- [ ] 2.2 Cài đặt `insert.table`, `home.formatAsTable`, `table.rename`, `table.resize`, `table.convertToRange`, `table.totalRow`, `table.headerRow`, `table.bandedRows`, `table.bandedColumns`, `table.firstColumn`, `table.lastColumn`, `table.style`, `table.totalFunction` trong `crates/engine/src/cmd/`, kèm unit test và undo một bước.
- [ ] 2.3 Cài đặt phân giải tham chiếu có cấu trúc trong `crates/engine/src/calculation.rs` và khứ hồi XLSX `xl/tables/table*.xml` trong `crates/io/`; kiểm tra bằng `cargo test -p vietcell-engine -p vietcell-io`.
- [ ] 2.4 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` và `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Thêm hộp thoại Định dạng thành bảng, tab ngữ cảnh Thiết kế bảng, render kiểu bảng/nút lọc trong `crates/ui/src/` và lệnh CLI/MCP tương ứng trong `apps/vietcell-cli/`.
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
