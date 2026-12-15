# Báo cáo kiểm thử (QA RED Baseline) — `add-conditional-formatting-and-styles`

- **Trạng thái hiện tại:** **RED (Pha Việc 1 — trước khi cài đặt)**
- **Bản build đã kiểm (commit):** `2fa5fda2b2a71e358defe17d752a320a0b34d998`
- **Hệ điều hành:** Windows (`x86_64-pc-windows-msvc`, PowerShell 5.1 + MSVC BuildTools 2022)
- **Thời điểm chạy:** `2026-12-15 00:33:59 +07:00` (`2026-12-14T17:33:59Z`)
- **File test theo scenario:** `crates/engine/tests/cf_styles_scenarios.rs`
- **Lệnh đã chạy:**
  `cmd /c "\"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat\" >nul && cargo test -p vietcell-engine --test cf_styles_scenarios"`
- **Mã thoát:** `1` (`0 passed; 13 failed`) — các lệnh `home.conditionalFormat`, `home.manageRules`, `home.clearRules`, `home.cellStyle`, `home.newCellStyle`, `home.formatAsTable` chưa được đăng ký.

## Bảng truy vết scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Conditional formatting command adds validated rules with single-step undo | Add a Vietnamese text containment rule and undo | `scenario_add_a_vietnamese_text_containment_rule_and_undo` | Không đạt (RED: thiếu `home.conditionalFormat`) | `evidence/qa-red.txt` |
| Conditional formatting command adds validated rules with single-step undo | Color scale validates stops and clamps percentages | `scenario_color_scale_validates_stops_and_clamps_percentages` | Không đạt (RED: thiếu `home.conditionalFormat`) | `evidence/qa-red.txt` |
| Conditional formatting command adds validated rules with single-step undo | Invalid formula rule is rejected in Vietnamese | `scenario_invalid_formula_rule_is_rejected_in_vietnamese` | Không đạt (RED: thiếu `home.conditionalFormat`) | `evidence/qa-red.txt` |
| Conditional formatting command adds validated rules with single-step undo | Malformed color scale stops are rejected in Vietnamese | `scenario_malformed_color_scale_stops_are_rejected_in_vietnamese` | Không đạt (RED: thiếu `home.conditionalFormat`) | `evidence/qa-red.txt` |
| Conditional rules are listed, reordered, edited, cleared and resolved without mutating cell styles | Reordering rules changes winning fill without modifying stored style | `scenario_reordering_rules_changes_winning_fill_without_modifying_stored_style` | Không đạt (RED: thiếu `home.conditionalFormat`) | `evidence/qa-red.txt` |
| Conditional rules are listed, reordered, edited, cleared and resolved without mutating cell styles | Stop-if-true halts lower-priority conditional rules | `scenario_stop_if_true_halts_lower_priority_conditional_rules` | Không đạt (RED: thiếu `home.conditionalFormat`) | `evidence/qa-red.txt` |
| Conditional rules are listed, reordered, edited, cleared and resolved without mutating cell styles | Out-of-range rule index is rejected in Vietnamese | `scenario_out_of_range_rule_index_is_rejected_in_vietnamese` | Không đạt (RED: thiếu `home.conditionalFormat`) | `evidence/qa-red.txt` |
| Cell styles apply built-in and custom styles while preserving number format conventions | Apply a built-in style without overwriting custom number format | `scenario_apply_a_built_in_style_without_overwriting_custom_number_format` | Không đạt (RED: thiếu `home.cellStyle`) | `evidence/qa-red.txt` |
| Cell styles apply built-in and custom styles while preserving number format conventions | Create and reuse a custom cell style | `scenario_create_and_reuse_a_custom_cell_style` | Không đạt (RED: thiếu `home.newCellStyle`) | `evidence/qa-red.txt` |
| Cell styles apply built-in and custom styles while preserving number format conventions | Unknown cell style name is rejected in Vietnamese | `scenario_unknown_cell_style_name_is_rejected_in_vietnamese` | Không đạt (RED: thiếu `home.cellStyle`) | `evidence/qa-red.txt` |
| Format as Table applies table styles and preserves explicit cell formatting | Format a range as a banded table then restyle it | `scenario_format_a_range_as_a_banded_table_then_restyle_it` | Không đạt (RED: thiếu `home.formatAsTable`) | `evidence/qa-red.txt` |
| Format as Table applies table styles and preserves explicit cell formatting | Explicit cell fill survives table banding | `scenario_explicit_cell_fill_survives_table_banding` | Không đạt (RED: thiếu `home.formatAsTable`) | `evidence/qa-red.txt` |
| Format as Table applies table styles and preserves explicit cell formatting | Overlapping table creation is rejected in Vietnamese | `scenario_overlapping_table_creation_is_rejected_in_vietnamese` | Không đạt (RED: thiếu `home.formatAsTable`) | `evidence/qa-red.txt` |
| Grid renders conditional formatting visuals and table banding in documented layer order | Data bar draws proportionally including negative axis | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Grid renders conditional formatting visuals and table banding in documented layer order | Table outer frame follows hidden or filtered rows | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Styles galleries and conditional formatting dialogs display Vietnamese labels while dispatching canonical keys | Selecting a Vietnamese-labelled cell style swatch dispatches canonical key | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Styles galleries and conditional formatting dialogs display Vietnamese labels while dispatching canonical keys | Creating a conditional rule with incomplete formula disables confirmation | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |

## Trường hợp ngoài spec sẽ kiểm ở Pha 2
- Quy tắc CF phủ vùng lớn và quy tắc công thức tương đối dịch chuyển theo từng ô, kết hợp `home.clearRules` trên vùng con so với toàn trang tính.
- Kiểu số thuần (`Comma`, `Currency`, `Percent`) chỉ cập nhật `num_fmt` mà không ghi đè phông chữ/nền hiện có.
- Lưu/mở lại XLSX với bảng định dạng, quy tắc CF (thang màu, thanh dữ liệu, bộ biểu tượng) và kiểu ô tự tạo.

## Cần người xem (sau khi có bản build UI)
- Thẩm định trực quan thanh dữ liệu (bao gồm trục âm), thang màu, bộ biểu tượng và sọc bảng trên văn bản tiếng Việt có dấu để bảo đảm số/chữ không bị che khuất.
- Nhãn tiếng Việt và chú giải AccessKit của thư viện Kiểu ô, Định dạng bảng và hộp thoại Quy tắc định dạng có điều kiện.
