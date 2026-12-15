# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-auto-filter-and-outline --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `data.filter`, `data.filterBy`, `data.clearFilter`, `data.reapply`, `data.advancedFilter`, `data.group`, `data.ungroup`, `data.hideDetail`, `data.showDetail`, `data.showLevels`, `data.outlineSettings` và `data.subtotal` từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Bổ sung cờ `summary_below`, `summary_right` và tiêu chí màu/tùy chỉnh cần thiết vào `crates/model/src/filter.rs` và `crates/model/src/sheet/outline.rs`; đồng bộ lưu/đọc XLSX nếu cần trong `crates/io/src/spreadsheet.rs`.
- [ ] 2.2 Cài đặt `data.filter`, `data.filterBy`, `data.clearFilter`, `data.reapply` và `data.advancedFilter` trong `crates/engine/src/cmd/`, bảo toàn `Hidden::ByHand`, kèm unit test và undo một bước.
- [ ] 2.3 Cài đặt `data.group`, `data.ungroup`, `data.hideDetail`, `data.showDetail`, `data.showLevels`, `data.outlineSettings` và `data.subtotal` trong `crates/engine/src/cmd/`, kèm cảnh báo dữ liệu chưa sắp xếp bằng tiếng Việt và undo một bước.
- [ ] 2.4 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft (`4e8fe95d`) vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Vẽ nút mũi tên AutoFilter, hộp lọc danh sách/điều kiện tiếng Việt và hộp thoại Advanced Filter; vẽ thanh lề outline, nút tầng `1..8` và `-`/`+` trong `crates/ui/src/grid.rs` và cập nhật ribbon Data (`crates/ui/src/gridcraft/ribbon.rs`, `crates/ui/src/commands/bindings.rs`).
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
- [ ] 3.3 Cập nhật bằng chứng CEL-07.2 và CEL-07.8 trong `docs/process/wbs.csv` cùng các sổ theo dõi `docs/process/`.
