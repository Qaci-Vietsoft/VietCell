# Proposal

## Why

Tính năng Remove Duplicates đã được triển khai nhưng Text to Columns và điền theo mẫu (Flash Fill) còn thiếu, khiến việc tách cột hoặc biến đổi văn bản tiếng Việt phải làm thủ công. Cần tái sử dụng thiết kế/mã nguồn MIT từ GridCraft để hoàn thiện trọn vẹn dòng WBS này.

App: VietCell. CEL-07.3 (WBS 2.8 Data: Text to Columns, Flash Fill, Remove Duplicates — phần Text to Columns và Flash Fill). PIC: HuyNV99. Nhánh đề nghị: `add-flash-fill-and-text-to-columns`.

## What Changes

- Bổ sung lệnh `data.textToColumns` tách một cột theo ký tự phân tách (tab, dấu phẩy, chấm phẩy, khoảng trắng, ký tự tùy chọn) hoặc độ rộng cố định; hỗ trợ dấu nháy văn bản, gộp dấu phân tách liên tiếp, chọn ô đích và kiểm tra ghi đè.
- Bổ sung lệnh `data.flashFill` (và bí danh `edit.flashFill`) suy ra quy luật biến đổi chuỗi xác định từ các ví dụ đã nhập cùng cột (trích từ, ghép, chữ cái đầu, đổi hoa/thường tiếng Việt chuẩn NFC) và chỉ điền khi mẫu nhất quán.
- Bổ sung hộp thoại "Chuyển văn bản thành cột" và phím tắt `Ctrl+E` cho điền theo mẫu kèm xem trước.
- Mọi thao tác giữ nguyên chữ tiếng Việt có dấu, nhận dạng số/ngày theo `vi-VN` (trừ khi giữ văn bản), hoàn tác một bước và có CLI/MCP tương ứng.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft (`crates/engine/src/cmd/data.rs`, `crates/engine/src/cmd/data/tools.rs`, `crates/engine/src/fill.rs`, `crates/engine/src/cmd/edit.rs`, `crates/ui-egui/src/ribbon/data.rs`, `crates/ui-egui/src/dialogs/data.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `analysis/data-tools`: bổ sung hành vi lệnh `data.textToColumns` và `data.flashFill` với quy tắc `vi-VN` và thông báo lỗi tiếng Việt.
- `ui/dialogs-and-panes`: bổ sung hộp thoại "Chuyển văn bản thành cột" và xem trước điền theo mẫu bằng tiếng Việt.

## Impact

`crates/engine/src/cmd/` (cạnh `remove_duplicates.rs`, `row_tools.rs`), `crates/ui/src/`, `apps/vietcell-cli/`, `crates/i18n/locales/vi-VN.toml`, `docs/editing-tools.md`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`.

## Out of scope

- Remove Duplicates (`CEL-07.3` phần đã hoàn thành ở `crates/engine/src/cmd/remove_duplicates.rs`).
- Data Validation (`CEL-07.4`, thuộc `add-checkbox-and-dropdown` và mở rộng riêng), Data cleanup (`CEL-08.1`), và suy luận Flash Fill bằng mô hình học máy/AI đám mây.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
