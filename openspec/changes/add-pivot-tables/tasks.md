# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-pivot-tables --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `pivot.*` từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Hoàn thiện mô hình PivotTable và bộ nhớ đệm nguồn trong `crates/model/`.
- [ ] 2.2 Cài đặt `pivot.create`, `pivot.update`, `pivot.refresh`, `pivot.delete` trong `crates/engine/src/cmd/`, kèm unit test và undo một bước.
- [ ] 2.3 Cài đặt `pivot.recommend` và `pivot.insertChart`.
- [ ] 2.4 Bổ sung round trip XLSX cho PivotTable trong `crates/io/`.
- [ ] 2.5 Cập nhật `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Thêm hộp thoại tạo pivot, ngăn Pivot Fields, điều khiển ribbon và CLI reachability trong `crates/ui/`.
- [ ] 3.2 Cập nhật `docs/process/wbs.csv` (CEL-03.1; ghi chú CEL-03.6 vẫn planned) chỉ sau khi có bằng chứng.
- [ ] 3.3 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
