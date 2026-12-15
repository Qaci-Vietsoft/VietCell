# Design

## Context

VietCell đã có Notes (`crates/engine/src/cmd/annotation.rs`, `crates/io/src/notes.rs`), `CommentThread`/`CommentEntry` sơ khai (`crates/model/src/annotation/thread.rs`), cờ `protect_sheet` trong `crates/model/src/sheet/mod.rs`, cờ `protect_workbook` trong `crates/model/src/workbook.rs`, và nút `"review.comment"`, `"review.protectSheet"` trên ribbon `crates/ui/src/gridcraft/ribbon.rs`. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) đã cài đặt đầy đủ `Comment` (`crates/model/src/features.rs`), `SheetProtection`/`EditRange` (`crates/model/src/features/print.rs`), lệnh bình luận (`crates/engine/src/cmd/insert/links.rs`), lệnh bảo vệ & điều hướng (`crates/engine/src/cmd/review.rs`), kiểm tra khóa tại commit (`crates/engine/src/cmd.rs`), ngăn Bình luận (`crates/ui-egui/src/panes.rs`), ribbon Review (`crates/ui-egui/src/ribbon/review.rs`) và khứ hồi XLSX (`crates/xlsx/src/sheet_read.rs`, `crates/xlsx/src/sheet_write.rs`, `crates/xlsx/src/sheet_write/parts.rs`).

## Decisions

- **Bình luận theo luồng**: lưu ở `Sheet.threads` (`BTreeMap<CellAddr, CommentThread>`) tách biệt hoàn toàn với `Sheet.notes`, nên một ô có thể mang đồng thời cả Note và bình luận theo luồng; mỗi phần tử có `author`, `timestamp` (ISO 8601 từ lịch `chrono`, không tự tính tay) và `text`, cùng cờ `resolved`.
- **Bảo vệ chống sửa vô ý**: mở rộng `SheetProtection` (băm mật khẩu tùy chọn, quyền `selectLockedCells`, `selectUnlockedCells`, `formatCells`, `insertRows`, `deleteRows`, `sort`, `autofilter`…) và `Vec<EditRange>`. Kiểm tra tại một điểm duy nhất trong lớp commit/lệnh (`crates/engine/src/cmd/context.rs` / `session/execute.rs`) trước khi ghi, đảm bảo UI/CLI/MCP bị chặn đồng nhất.
- **Mật khẩu**: dùng băm tương thích XLSX (SHA-512 có salt / legacy hash) và không ghi tham số mật khẩu vào journal; giao diện nêu rõ bảo vệ chỉ chống sửa vô ý chứ không phải mã hóa bảo mật tệp.
- **Cờ khóa ô**: `locked` nằm trong `StyleTable` (mặc định `true`), chỉ có hiệu lực khi `Sheet` đang bật bảo vệ.
- **Bản địa hóa & truy cập**: toàn bộ nhãn, thông báo lỗi dùng `t!(cat, ...)` trong `crates/i18n/locales/vi-VN.toml`, thao tác được bằng bàn phím và gắn nhãn AccessKit tiếng Việt.
- **Ghi nhận nguồn**: cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng file tham chiếu.

## Risks / Trade-offs

- Mọi lệnh thay đổi cấu trúc hoặc ghi ô (dán, sắp xếp, xóa trùng, chèn/xóa hàng cột) phải đi qua điểm kiểm tra bảo vệ để không lọt quyền ghi vào ô khóa.
- Khi nhập tệp XLSX cũ không có `persons.xml`, hệ thống tạo định danh tác giả mặc định mà không thu thập dữ liệu cá nhân ngoài tên người dùng trong cài đặt.
