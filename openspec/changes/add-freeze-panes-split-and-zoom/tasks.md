# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [x] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và delta `spec.md`; chạy `openspec validate add-freeze-panes-split-and-zoom --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `view.freezeTopRow`, `view.unfreezePanes`, `view.gridlines`, `view.headings`, `view.zoom` từ delta spec và lưu lượt RED.

## 2. Model và lệnh engine
- [ ] 2.1 Hoàn thiện `crates/model/src/sheet/panes.rs` và `Sheet` để lưu cấu hình đóng băng, chia khung và cờ hiển thị lưới/tiêu đề.
- [ ] 2.2 Tạo `crates/engine/src/cmd/view.rs` đăng ký các lệnh `view.*` với kiểm tra biên và undo/redo phù hợp.

## 3. Giao diện và xác minh
- [ ] 3.1 Adapt render 4 góc phần tư và scale zoom trong `crates/ui/src/grid/`, nối ribbon View trong `crates/ui/src/gridcraft/ribbon.rs`, bổ sung bản dịch `vi-VN.toml` và provenance GridCraft.
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
