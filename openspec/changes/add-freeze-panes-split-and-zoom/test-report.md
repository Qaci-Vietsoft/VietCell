# Báo cáo kiểm thử RED — `add-freeze-panes-split-and-zoom`

- **Trạng thái kiểm thử**: RED (trước cài đặt, chạy sau G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T14:54:49Z
- **Lệnh đã chạy**: `cargo test -p vietcell-ui --test checkbox_dropdown_scenarios --test freeze_zoom_scenarios`
- **Mã thoát**: `1`
- **File test**: `crates/ui/tests/freeze_zoom_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-freeze-panes-split-and-zoom/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| View options, freeze panes, split and zoom are registered commands with Vietnamese UI | Freeze top row keeps row 1 visible while scrolling down | `scenario_freeze_top_row_keeps_row_1_visible_while_scrolling_down` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |
| View options, freeze panes, split and zoom are registered commands with Vietnamese UI | Toggle gridlines and headings updates display per sheet | `scenario_toggle_gridlines_and_headings_updates_display_per_sheet` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |
| View options, freeze panes, split and zoom are registered commands with Vietnamese UI | Zoom scales within 10 to 400 percent and rejects invalid values | `scenario_zoom_scales_within_10_to_400_percent_and_rejects_invalid_values` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Crate `vietcell-ui` không biên dịch được do lỗi sẵn có trong `crates/ui/src/grid/geometry.rs:93:72`**
   - **Bước tái hiện**: Chạy `cargo test -p vietcell-ui --test checkbox_dropdown_scenarios --test freeze_zoom_scenarios`.
   - **Mong đợi**: `vietcell-ui` biên dịch được để chạy các scenario test (và thất bại do các lệnh `view.*` chưa cài đặt).
   - **Thực tế**: Biên dịch dừng ở `error[E0063]: missing field default_style in initializer of LineInfo` tại `crates\ui\src\grid\geometry.rs:93:72`.
   - **Mức đề nghị**: Chặn.

## Trường hợp ngoài spec & Cần người xem

- Ở pha GREEN cần kiểm tra thêm: `view.freezeFirstColumn`, `view.freezePanes`, `view.split`, `view.zoom100`, `Ctrl+Wheel` zoom biên 10% và 400%, và giữ trạng thái riêng theo từng trang tính.
- Cần người xem: kiểm tra hiển thị 4 góc phần tư khi freeze/split, đường phân cách đóng băng, và nhãn tiếng Việt trong tab Hiển thị & thanh trạng thái.
