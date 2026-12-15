# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-threaded-comments-and-sheet-protection --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `review.*Comment`, `review.protectSheet`, `review.protectWorkbook`, `review.allowEditRanges` từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Hoàn thiện `crates/model/src/annotation/thread.rs`, `crates/model/src/sheet/mod.rs` và `crates/model/src/workbook.rs` cho luồng bình luận, `SheetProtection`, `EditRange` và băm mật khẩu; kiểm tra bằng `cargo test -p vietcell-model`.
- [ ] 2.2 Cài đặt `review.newComment`, `review.replyComment`, `review.resolveComment`, `review.deleteComment`, `review.previousComment`, `review.nextComment`, `review.showComments`, `review.convertToComments` trong `crates/engine/src/cmd/annotation.rs` kèm unit test và undo một bước.
- [ ] 2.3 Cài đặt `review.protectSheet`, `review.unprotectSheet`, `review.protectWorkbook`, `review.allowEditRanges` và điểm chặn ghi duy nhất trong `crates/engine/src/cmd/` và `crates/engine/src/session/`; kiểm tra bằng `cargo test -p vietcell-engine`.
- [ ] 2.4 Cài đặt khứ hồi XLSX (`threadedComments`, `persons`, `sheetProtection`, `protectedRanges`, `workbookProtection`) trong `crates/io/`; kiểm tra bằng `cargo test -p vietcell-io`.
- [ ] 2.5 Cập nhật bản dịch tiếng Việt trong `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` và `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Thêm ngăn Bình luận, hộp thoại Bảo vệ trang tính/Cho phép sửa vùng, dấu chỉ thị ô trong `crates/ui/src/` và lệnh CLI/MCP trong `apps/vietcell-cli/`.
- [ ] 3.2 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
