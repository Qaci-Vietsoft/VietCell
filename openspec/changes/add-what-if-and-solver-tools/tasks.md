# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-what-if-and-solver-tools --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `whatif.*`, `solver.run`, `analysis.describe`, `data.consolidate`, `data.relationship` từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Cài đặt `whatif.goalSeek` và `whatif.dataTable` trong `crates/engine/src/cmd/`, kèm unit test và undo một bước.
- [ ] 2.2 Cài đặt `whatif.scenarioSave`, `whatif.scenarioApply`, `whatif.scenarioDelete` và lưu kịch bản cùng sổ làm việc.
- [ ] 2.3 Cài đặt `solver.run` với giới hạn vòng lặp/thời gian và báo cáo phương pháp.
- [ ] 2.4 Cài đặt `analysis.describe`, `data.consolidate` (có liên kết) và `data.relationship`.
- [ ] 2.5 Cập nhật `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Thêm hộp thoại Goal Seek, Scenario Manager, Data Table, Solver, Data Analysis, Consolidate và điều khiển ribbon/CLI reachability trong `crates/ui/`.
- [ ] 3.2 Cập nhật `docs/process/wbs.csv` (CEL-07.5, CEL-07.6) chỉ sau khi có bằng chứng.
- [ ] 3.3 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
