# Design

## Context

`crates/model/src/cells/sheet_cells.rs` và `crates/model/src/lines.rs` đã có nền tảng `SheetCells` thưa và `Axis` theo `LineInfo`, nhưng chưa hoàn chỉnh phần `default_style` trong `LineInfo` ở `lines/index.rs` và phần viết lại tham chiếu công thức khi chèn/xóa hàng cột.

## Decisions

- **Dịch chuyển thưa theo `BTreeMap` / `SheetCells`**: Dùng `shift_cells_down/up/right/left` và `Axis::shift_insert/shift_delete` để chỉ chạm các ô/dòng có dữ liệu thực tế, không duyệt 1 triệu dòng.
- **Viết lại công thức**: Tận dụng bộ điều chỉnh tham chiếu cấu trúc (`vietcell-formula` / `structural`) cho toàn bộ sheet trong workbook khi chèn/xóa hàng/cột, giữ nguyên `history` trong một transaction để undo một bước.
- **Khớp `LineInfo::default_style`**: Hoàn thiện đầy đủ trường `default_style` tại mọi nơi khởi tạo `LineInfo` (kể cả unit test trong `crates/model/src/lines/index.rs`).
- **Reachability**: Đăng ký các lệnh trong command registry và nối nút thao tác trong ribbon Home (`Cells > Insert/Delete`) + CLI/MCP.

## Validation

- Agent kiểm thử độc lập viết scenario test (chèn, xóa, `#REF!`, undo, lỗi biên tiếng Việt) trước khi hoàn thiện code.
- Chạy `cargo xtask ci --no-skips` và `openspec validate add-row-column-insert-delete --strict`.
