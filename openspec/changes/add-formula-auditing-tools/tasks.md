# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-formula-auditing-tools --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `formulas.tracePrecedents`, `formulas.traceDependents`, `formulas.showFormulas`, `formulas.errorChecking`, `formulas.evaluateFormula`, `formulas.watchWindow` từ delta spec đã duyệt và lưu lượt RED.

## 2. Tính toán và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Mở rộng truy vấn tiền lệ/phụ thuộc/chuỗi lỗi trong `crates/engine/src/calculation.rs` và cài đặt `formulas.tracePrecedents`, `formulas.traceDependents`, `formulas.traceError`, `formulas.selectPrecedents`, `formulas.selectDependents`, `formulas.removeArrows` trong `crates/engine/src/cmd/formula.rs`.
- [ ] 2.2 Cài đặt `formulas.showFormulas`, `formulas.errorChecking` (kèm giải thích tiếng Việt) và `formulas.evaluateFormula` từng bước trong `crates/engine/src/cmd/formula.rs`; kiểm tra bằng `cargo test -p vietcell-engine`.
- [ ] 2.3 Cài đặt `formulas.watchWindow` (thêm, xóa, liệt kê không undo) trong `crates/engine/src/cmd/formula.rs` và hỗ trợ CLI/MCP trong `apps/vietcell-cli/`.
- [ ] 2.4 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` và `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Vẽ mũi tên truy vết và chế độ hiển thị công thức trên lưới trong `crates/ui/src/grid.rs`; thêm nhóm Auditing trên ribbon, hộp thoại Kiểm tra lỗi, Đánh giá công thức và ngăn Cửa sổ theo dõi trong `crates/ui/src/`.
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
