# Báo cáo kiểm thử RED — `add-checkbox-and-dropdown`

- **Trạng thái kiểm thử**: RED (trước cài đặt, chạy sau G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T14:54:49Z
- **Lệnh đã chạy**: `cargo test -p vietcell-ui --test checkbox_dropdown_scenarios --test freeze_zoom_scenarios`
- **Mã thoát**: `1`
- **File test**: `crates/ui/tests/checkbox_dropdown_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-checkbox-and-dropdown/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Checkbox cells store and toggle boolean state through registered commands | Insert checkbox on empty and populated cells | `scenario_insert_checkbox_on_empty_and_populated_cells` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |
| Checkbox cells store and toggle boolean state through registered commands | Toggle checkbox updates value and recalculates formulas | `scenario_toggle_checkbox_updates_value_and_recalculates_formulas` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |
| Checkbox cells store and toggle boolean state through registered commands | Checkbox on formula cell refuses direct toggle overwrite | `scenario_checkbox_on_formula_cell_refuses_direct_toggle_overwrite` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |
| Grid renders and operates checkbox and dropdown list cells in Vietnamese | Clicking a checkbox cell toggles state via command layer | `scenario_clicking_a_checkbox_cell_toggles_state_via_command_layer` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |
| Grid renders and operates checkbox and dropdown list cells in Vietnamese | Selecting an item from a list dropdown writes Vietnamese text | `scenario_selecting_an_item_from_a_list_dropdown_writes_vietnamese_text` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |
| Grid renders and operates checkbox and dropdown list cells in Vietnamese | Invalid manual entry on blocking list rule is rejected in Vietnamese | `scenario_invalid_manual_entry_on_blocking_list_rule_is_rejected_in_vietnamese` | Không đạt (RED - build `vietcell-ui` lỗi sẵn có) | `evidence/qa-red.txt` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Crate `vietcell-ui` không biên dịch được do lỗi sẵn có trong `crates/ui/src/grid/geometry.rs:93:72`**
   - **Bước tái hiện**: Chạy `cargo test -p vietcell-ui --test checkbox_dropdown_scenarios --test freeze_zoom_scenarios`.
   - **Mong đợi**: `vietcell-ui` biên dịch được để chạy các scenario test (và thất bại do lệnh `insert.checkbox`, `cell.toggleCheckbox`, `data.validation` chưa cài đặt).
   - **Thực tế**: Biên dịch dừng ở `error[E0063]: missing field default_style in initializer of LineInfo` tại `crates\ui\src\grid\geometry.rs:93:72`.
   - **Mức đề nghị**: Chặn.

## Trường hợp ngoài spec & Cần người xem

- Ở pha GREEN cần kiểm tra thêm: phím `Space` trên ô checkbox, chuỗi tiếng Việt có dấu trong danh sách dropdown, hoàn tác/làm lại nhiều bước.
- Cần người xem: kiểm tra độ tương phản hiển thị checkbox, nhãn AccessKit tiếng Việt, và thông báo lỗi tiếng Việt khi nhập sai quy tắc danh sách chặn.
