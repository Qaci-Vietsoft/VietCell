# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-conditional-formatting-and-styles --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `home.conditionalFormat`, `home.manageRules`, `home.clearRules`, `home.cellStyle`, `home.newCellStyle` và `home.formatAsTable` từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Bổ sung `cell_styles` vào `Workbook` (`crates/model/src/workbook.rs`) và hoàn thiện bộ phân giải kiểu bảng `Light`/`Medium`/`Dark` trong `crates/engine/`.
- [ ] 2.2 Cài đặt `home.conditionalFormat`, `home.manageRules`, `home.clearRules`, `home.cellStyle`, `home.newCellStyle` và `home.formatAsTable` trong `crates/engine/src/cmd/`, kèm kiểm tra công thức/ngưỡng tiếng Việt và undo một bước.
- [ ] 2.3 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft (`4e8fe95d`) vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Vẽ lớp phủ CF (màu, thanh dữ liệu, thang màu, bộ biểu tượng) và sọc bảng trong `crates/ui/src/grid.rs`; thêm menu CF, hộp thoại quản lý/tạo quy tắc và thư viện Cell Styles / Format as Table trên ribbon Home (`crates/ui/src/gridcraft/ribbon.rs`, `crates/ui/src/commands/bindings.rs`).
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
- [ ] 3.3 Cập nhật bằng chứng CEL-02.4 trong `docs/process/wbs.csv` và các sổ theo dõi `docs/process/`.
