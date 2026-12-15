# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-flash-fill-and-text-to-columns --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `data.textToColumns` và `data.flashFill` từ delta spec đã duyệt và lưu lượt RED.

## 2. Lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Cài đặt `data.textToColumns` (ký tự phân tách, độ rộng cố định theo ký tự Unicode, kiểm tra ghi đè, nhận dạng kiểu `vi-VN`) trong `crates/engine/src/cmd/` kèm unit test và undo một bước.
- [ ] 2.2 Cài đặt `data.flashFill` (và bí danh `edit.flashFill`) với tổng hợp mẫu xác định, chuẩn hóa NFC tiếng Việt và từ chối mẫu mâu thuẫn trong `crates/engine/src/cmd/` và `crates/engine/src/cmd/fill.rs`; kiểm tra bằng `cargo test -p vietcell-engine`.
- [ ] 2.3 Bổ sung lệnh CLI/MCP tương ứng trong `apps/vietcell-cli/` và cập nhật `docs/editing-tools.md`.
- [ ] 2.4 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` và `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Thêm hộp thoại Chuyển văn bản thành cột, nút/xem trước điền theo mẫu và phím `Ctrl+E` trong `crates/ui/src/`.
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
