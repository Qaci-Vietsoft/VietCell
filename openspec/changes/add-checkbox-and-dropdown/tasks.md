# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [x] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-checkbox-and-dropdown --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `insert.checkbox`, `cell.toggleCheckbox` và dropdown `data.validation` từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Hoàn thiện `crates/model/src/validation.rs` và `Sheet` để lưu/truy vấn quy tắc danh sách và nhận diện checkbox.
- [ ] 2.2 Cài đặt `insert.checkbox`, `cell.toggleCheckbox`, `data.validation`, `data.validate` trong `crates/engine/src/cmd/`, kèm unit test và undo một bước.
- [ ] 2.3 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Thêm vẽ/tương tác checkbox và nút dropdown danh sách trong `crates/ui/src/grid/` và `crates/ui/src/shell.rs`; thêm điều khiển ribbon/CLI reachability.
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
