# Design

## Context

`openspec/specs/ui/grid-view/spec.md` đã định nghĩa requirement nền về Frozen panes, Split và Zoom. GridCraft đã cài đặt mô hình `Panes` và `view.*` commands cùng render 4 góc phần tư (`quadrant.rs`).

## Decisions

- **Model**: Lưu cấu hình đóng băng/chia khung (`freeze_row`, `freeze_col`, `split`, `show_gridlines`, `show_headings`) theo từng `Sheet` trong `crates/model/src/sheet/panes.rs` (sẽ giữ đồng bộ với XLSX `sheetViews` ở bước interchange). Zoom lưu ở trạng thái phiên/cửa sổ (`Shell`).
- **Engine**: Thêm `crates/engine/src/cmd/view.rs` đăng ký các lệnh `view.*`, kiểm tra biên `10..=400` cho zoom và trả lỗi tiếng Việt rõ ràng.
- **UI**: Adapt chia 4 vùng (top-left frozen, top-right, bottom-left, main scrollable) từ GridCraft `panes.rs` / `quadrant.rs` vào `crates/ui/src/grid/` trên nền `Geometry` và `LineIndex` của VietCell, đảm bảo AccessKit vẫn đọc được các ô hiển thị và không tạo focus trap.
- **Ghi nhận nguồn**: Cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`.

## Validation

- Agent kiểm thử độc lập viết scenario tests từ delta spec và ghi lượt RED trước khi cài đặt.
- Chạy `cargo xtask ci --no-skips` và `openspec validate add-freeze-panes-split-and-zoom --strict`.
