# Proposal

## Why

Notes cổ điển và liên kết đã có nhưng bình luận theo luồng (threaded comments) và bảo vệ trang tính/sổ làm việc/vùng cho phép sửa còn thiếu. Người dùng cần trao đổi phản hồi trực tiếp trên ô và chống sửa vô ý trên các vùng khóa; đồng thời tái sử dụng thiết kế/mã nguồn MIT từ GridCraft để đẩy nhanh tiến độ bàn giao local.

App: VietCell. CEL-03.7 (WBS 2.4 Link, Comment, Note — phần Comment), CEL-09.4 (WBS 2.10 Comments, Notes — phần Comments), CEL-09.5 (WBS 2.10 Protect Sheet, Protect Workbook, Allow Edit Ranges), CEL-08.2 (WBS 2.9 Protect sheets and ranges — phần bảo vệ trang tính và vùng). PIC: HuyNV99. Nhánh đề nghị: `add-threaded-comments-and-sheet-protection`.

## What Changes

- Bổ sung lệnh bình luận theo luồng `review.newComment`, `review.replyComment`, `review.resolveComment`, `review.deleteComment`, `review.previousComment`, `review.nextComment`, `review.showComments` và `review.convertToComments` qua `Session::execute`, hoàn tác một bước và giữ nguyên Notes cổ điển (`insert.note`).
- Bổ sung lệnh bảo vệ `review.protectSheet`, `review.unprotectSheet`, `review.protectWorkbook` và `review.allowEditRanges` với mật khẩu tùy chọn và danh sách quyền thao tác.
- Lớp lệnh từ chối sửa ô khóa hoặc thao tác không được phép trên trang tính/sổ làm việc đã bảo vệ bằng thông báo tiếng Việt; ô mở khóa và vùng `review.allowEditRanges` đã mở khóa vẫn sửa được.
- Bổ sung ngăn "Bình luận" (Comments pane) và các hộp thoại "Bảo vệ trang tính", "Cho phép sửa vùng" bằng tiếng Việt, kèm thông báo rõ đây là cơ chế chống sửa vô ý.
- Khứ hồi XLSX cho `threadedComments`, `persons`, `sheetProtection`, `protectedRanges`, `workbookProtection` và ghi nguồn tham chiếu cùng SHA-256 từ GridCraft (`crates/model/src/features.rs`, `crates/model/src/features/print.rs`, `crates/engine/src/cmd.rs`, `crates/engine/src/cmd/review.rs`, `crates/engine/src/cmd/insert/links.rs`, `crates/ui-egui/src/ribbon/review.rs`, `crates/ui-egui/src/panes.rs`, `crates/xlsx/src/sheet_read.rs`, `crates/xlsx/src/sheet_write/parts.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `model/annotations`: bổ sung luồng bình luận (`review.newComment`, `review.replyComment`, `review.resolveComment`, `review.deleteComment`, `review.convertToComments`), chung sống với Notes và khứ hồi XLSX.
- `model/workbook-structure`: bổ sung cấu hình bảo vệ trang tính, bảo vệ cấu trúc sổ làm việc, vùng cho phép sửa và khứ hồi XLSX.
- `engine/editing-operations`: bổ sung điểm chặn ghi thống nhất cho ô khóa, thao tác bị cấm và vùng cho phép sửa qua UI/CLI/MCP.
- `ui/dialogs-and-panes`: bổ sung ngăn Bình luận và hộp thoại Bảo vệ trang tính, Cho phép sửa vùng bằng tiếng Việt.

## Impact

`crates/model/src/annotation/thread.rs`, `crates/model/src/sheet/mod.rs`, `crates/model/src/workbook.rs`, `crates/engine/src/cmd/annotation.rs`, `crates/engine/src/cmd/`, `crates/io/`, `crates/ui/src/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`.

## Out of scope

- Link và Notes cổ điển (`CEL-03.7`/`CEL-09.4` phần đã hoàn thành ở `crates/engine/src/cmd/insert.rs` và `annotation.rs`).
- Named ranges (`CEL-06.3`), Filter views (`CEL-10.1` / `add-auto-filter-and-outline`), Named functions (`CEL-06.1`) trong dòng `CEL-08.2` thuộc các change riêng.
- Mã hóa tệp bằng mật khẩu (`MS-OFFCRYPTO`), chữ ký số, cộng tác thời gian thực (`CEL-14.1`) và @mention gửi thông báo.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
