# Proposal

## Why

`CEL-02.5` mới có định dạng kích thước/ẩn hiện hàng cột, còn chèn/xóa hàng, cột và ô dịch chuyển dữ liệu vẫn đang thiếu ở lớp lệnh và giao diện. Tái sử dụng thiết kế dịch chuyển cấu trúc từ GridCraft để hoàn thiện thao tác bảng tính cốt lõi và đồng bộ phần model/engine đang viết dở.

App: VietCell. CEL-02.5 (WBS 2.3 Home: Cells — Insert, Delete). PIC: HuyNV99. Nhánh đề nghị: `add-row-column-insert-delete`.

## What Changes

- Bổ sung các lệnh đã đăng ký `row.insert`, `row.delete`, `column.insert`, `column.delete` (và hỗ trợ dịch ô/hàng/cột trong `home.insertCells` / `home.deleteCells`) qua `Session::execute`.
- Dịch chuyển toàn bộ dữ liệu ô, siêu liên kết, ghi chú, kích thước/ẩn hiện hàng cột (`Axis`), vùng validation/conditional formatting và viết lại tham chiếu công thức bị ảnh hưởng (`#REF!` cho ô bị xóa trực tiếp).
- Thêm lối gọi từ ribbon Home / CLI / MCP với nhãn và thông báo lỗi tiếng Việt, hoàn tác một bước.
- Ghi nhận nguồn tham chiếu GridCraft (`crates/engine/src/cmd/extra/cells.rs`, `crates/model/src/sheet.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `engine/editing-operations`: bổ sung kịch bản và hợp đồng lệnh chèn/xóa hàng và cột toàn phần có điều chỉnh công thức và hoàn tác một bước.

## Impact

`crates/model/src/cells/sheet_cells.rs`, `crates/model/src/lines.rs`, `crates/model/src/lines/index.rs`, `crates/engine/src/cmd/`, `crates/ui/src/gridcraft/ribbon.rs`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`.

## Out of scope

- Chưa bao gồm chèn/xóa ảnh hưởng tới PivotTable hoặc biểu đồ nâng cao (thuộc `CEL-03.1`, `CEL-03.4`).
- Không tự đánh dấu `CEL-02.5` hoàn tất trên WBS khi chưa có QA độc lập và human acceptance.
