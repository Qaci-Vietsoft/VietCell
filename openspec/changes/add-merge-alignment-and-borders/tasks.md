# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-merge-alignment-and-borders --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho gộp/bỏ gộp ô, căn dọc, thụt lề, thu nhỏ vừa ô, xoay chữ, gạch chân đôi/gạch ngang và mẫu viền từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Gắn `merges: Merges` vào `Sheet` (`crates/model/src/sheet/mod.rs`) và đồng bộ khi lưu/đọc XLSX nếu cần trong `crates/io/src/spreadsheet.rs`.
- [ ] 2.2 Cài đặt `home.mergeCells`, `home.mergeAcross`, `home.mergeCenter`, `home.unmergeCells`, `home.alignTop/Middle/Bottom`, `home.increaseIndent`, `home.decreaseIndent`, `home.shrinkToFit`, `home.orientation`, `home.doubleUnderline`, `home.strikethrough` và mở rộng `home.borders` trong `crates/engine/src/cmd/`, kèm unit test và undo một bước.
- [ ] 2.3 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft (`4e8fe95d`) vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Vẽ ô gộp, chữ xoay, thụt lề, thu nhỏ vừa ô, gạch chân đôi và viền đầy đủ trong `crates/ui/src/grid.rs`; cập nhật điều hướng bàn phím qua vùng gộp và menu ribbon Home (`crates/ui/src/gridcraft/ribbon.rs`, `crates/ui/src/commands/bindings.rs`).
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
- [ ] 3.3 Cập nhật bằng chứng CEL-02.2 trong `docs/process/wbs.csv` và các sổ theo dõi `docs/process/`.
