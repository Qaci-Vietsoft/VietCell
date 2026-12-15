# Báo cáo kiểm thử RED — `add-charts-and-sparklines`

- **Trạng thái kiểm thử**: RED (trước khi cài đặt tính năng, viết từ `proposal.md` và delta spec đã duyệt G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T17:33:33Z
- **Lệnh đã chạy**: `cargo test -p vietcell-engine --test charts_sparklines_scenarios`
- **Mã thoát**: `101` (0 đạt, 14 không đạt)
- **File test**: `crates/engine/tests/charts_sparklines_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-charts-and-sparklines/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Chart insertion infers series from the selected range | Insert a column chart from a labelled range | `scenario_insert_a_column_chart_from_a_labelled_range` | Không đạt (RED) | `evidence/qa-red.txt` |
| Chart insertion infers series from the selected range | Single numeric column becomes one series | `scenario_single_numeric_column_becomes_one_series` | Không đạt (RED) | `evidence/qa-red.txt` |
| Chart insertion infers series from the selected range | Range with no numeric data is rejected in Vietnamese | `scenario_range_with_no_numeric_data_is_rejected_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Chart insertion supports the declared basic types | Pie chart uses a single series | `scenario_pie_chart_uses_a_single_series` | Không đạt (RED) | `evidence/qa-red.txt` |
| Chart insertion supports the declared basic types | Pie chart with several numeric columns warns in Vietnamese | `scenario_pie_chart_with_several_numeric_columns_warns_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Chart insertion supports the declared basic types | Unsupported type is refused | `scenario_unsupported_chart_type_is_refused` | Không đạt (RED) | `evidence/qa-red.txt` |
| Charts update and delete as single undoable commands | Update series range then undo | `scenario_update_series_range_then_undo` | Không đạt (RED) | `evidence/qa-red.txt` |
| Charts update and delete as single undoable commands | Delete a missing chart | `scenario_delete_a_missing_chart` | Không đạt (RED) | `evidence/qa-red.txt` |
| Chart survives an XLSX round trip | Save and reopen keeps the chart definition | `scenario_save_and_reopen_keeps_the_chart_definition` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sparkline group insertion validates source and destination shapes | One sparkline per source row | `scenario_one_sparkline_per_source_row` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sparkline group insertion validates source and destination shapes | Mismatched shapes are rejected in Vietnamese | `scenario_mismatched_sparkline_shapes_are_rejected_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sparkline group insertion validates source and destination shapes | Destination overlapping the source is rejected | `scenario_sparkline_destination_overlapping_source_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sparkline clear removes only the selected group cells | Clear leaves cell values intact | `scenario_sparkline_clear_leaves_cell_values_intact` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sparkline clear removes only the selected group cells | Clear on a cell without sparkline is a no-op | `scenario_sparkline_clear_on_empty_cell_is_noop` | Không đạt (RED) | `evidence/qa-red.txt` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Các lệnh biểu đồ chưa được đăng ký (`chart.insert`, `chart.update`, `chart.delete`)**
   - **Bước tái hiện**: Gọi `Session::execute("chart.insert", ...)` trên vùng `A1:C4`.
   - **Mong đợi theo spec**: Tạo biểu đồ cột/đường/tròn/kết hợp/phân tán có thể hoàn tác một bước, lưu/nạp XLSX và trả thông báo lỗi/cảnh báo tiếng Việt đúng quy định.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand("chart.insert")` (tương tự với `chart.update`, `chart.delete`).
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

2. **Các lệnh sparkline chưa được đăng ký (`sparkline.insert`, `sparkline.clear`)**
   - **Bước tái hiện**: Gọi `Session::execute("sparkline.insert", ...)` với vùng nguồn `B2:G4` và đích `H2:H4`.
   - **Mong đợi theo spec**: Tạo nhóm sparkline theo hàng/cột khớp kích thước, từ chối đích lệch/chồng lấn bằng tiếng Việt, và xoá giữ nguyên giá trị ô.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand("sparkline.insert")` (tương tự với `sparkline.clear`).
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

## Trường hợp ngoài spec & Cần người xem

- Ở pha GREEN cần kiểm tra thêm: chuỗi nhãn tiếng Việt có dấu dài trên trục biểu đồ, dữ liệu chứa ô trống/lỗi (`#DIV/0!`), biểu đồ kết hợp/phân tán, và sparkline thắng/thua với giá trị âm/dương.
- **Cần người xem**: kiểm tra hộp thoại và ngăn chỉnh sửa biểu đồ/sparkline trên giao diện tiếng Việt, độ tương phản màu chuỗi dữ liệu và cảm nhận hiển thị trực quan khi cài đặt xong.
