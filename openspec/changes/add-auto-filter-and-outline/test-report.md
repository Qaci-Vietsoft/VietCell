# Báo cáo kiểm thử (QA RED Baseline) — `add-auto-filter-and-outline`

- **Trạng thái hiện tại:** **RED (Pha Việc 1 — trước khi cài đặt)**
- **Bản build đã kiểm (commit):** `2fa5fda2b2a71e358defe17d752a320a0b34d998`
- **Hệ điều hành:** Windows (`x86_64-pc-windows-msvc`, PowerShell 5.1 + MSVC BuildTools 2022)
- **Thời điểm chạy:** `2026-12-15 00:34:52 +07:00` (`2026-12-14T17:34:52Z`)
- **File test theo scenario:** `crates/engine/tests/filter_outline_scenarios.rs`
- **Lệnh đã chạy:**
  `cmd /c "\"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat\" >nul && cargo test -p vietcell-engine --test filter_outline_scenarios"`
- **Mã thoát:** `1` (`0 passed; 12 failed`) — các lệnh `data.filter`, `data.filterBy`, `data.clearFilter`, `data.reapply`, `data.advancedFilter`, `data.group`, `data.ungroup`, `data.hideDetail`, `data.showDetail`, `data.showLevels`, `data.outlineSettings`, `data.subtotal` chưa được đăng ký (và kịch bản cắt ngang bảng cũng dùng `home.formatAsTable` trong Batch A).

## Bảng truy vết scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| AutoFilter toggles on a region and filters rows while preserving hand-hidden lines | Filter Vietnamese values and preserve hand-hidden rows | `scenario_filter_vietnamese_values_and_preserve_hand_hidden_rows` | Không đạt (RED: thiếu `data.filter`) | `evidence/qa-red.txt` |
| AutoFilter toggles on a region and filters rows while preserving hand-hidden lines | Diacritic-sensitive Vietnamese filtering distinguishes tones | `scenario_diacritic_sensitive_vietnamese_filtering_distinguishes_tones` | Không đạt (RED: thiếu `data.filter`) | `evidence/qa-red.txt` |
| AutoFilter toggles on a region and filters rows while preserving hand-hidden lines | Filter overlapping part of a table is rejected in Vietnamese | `scenario_filter_overlapping_part_of_a_table_is_rejected_in_vietnamese` | Không đạt (RED: thiếu `home.formatAsTable`/`data.filter`) | `evidence/qa-red.txt` |
| Advanced Filter filters in place or copies matching rows by criteria range | Advanced Filter copies unique matching rows to destination | `scenario_advanced_filter_copies_unique_matching_rows_to_destination` | Không đạt (RED: thiếu `data.advancedFilter`) | `evidence/qa-red.txt` |
| Advanced Filter filters in place or copies matching rows by criteria range | Advanced Filter with invalid destination overlap is rejected in Vietnamese | `scenario_advanced_filter_with_invalid_destination_overlap_is_rejected_in_vietnamese` | Không đạt (RED: thiếu `data.advancedFilter`) | `evidence/qa-red.txt` |
| Subtotal inserts aggregate rows and nested outline groups in one undo step | Subtotal creates Vietnamese aggregate rows and outline levels | `scenario_subtotal_creates_vietnamese_aggregate_rows_and_outline_levels` | Không đạt (RED: thiếu `data.subtotal`) | `evidence/qa-red.txt` |
| Subtotal inserts aggregate rows and nested outline groups in one undo step | Subtotal warns when grouping column is unsorted | `scenario_subtotal_warns_when_grouping_column_is_unsorted` | Không đạt (RED: thiếu `data.subtotal`) | `evidence/qa-red.txt` |
| Outline group and ungroup commands manage row and column hierarchy up to depth eight | Group rows and refuse exceeding depth limit in Vietnamese | `scenario_group_rows_and_refuse_exceeding_depth_limit_in_vietnamese` | Không đạt (RED: thiếu `data.group`) | `evidence/qa-red.txt` |
| Outline group and ungroup commands manage row and column hierarchy up to depth eight | Ungroup reveals group-hidden lines while preserving hand-hidden lines | `scenario_ungroup_reveals_group_hidden_lines_while_preserving_hand_hidden_lines` | Không đạt (RED: thiếu `data.group`) | `evidence/qa-red.txt` |
| Detail collapse, expand, level visibility and outline settings preserve hidden state | Expanding an outer group keeps an independently collapsed inner group hidden | `scenario_expanding_an_outer_group_keeps_an_independently_collapsed_inner_group_hidden` | Không đạt (RED: thiếu `data.group`) | `evidence/qa-red.txt` |
| Detail collapse, expand, level visibility and outline settings preserve hidden state | Show outline levels displays only up to chosen depth | `scenario_show_outline_levels_displays_only_up_to_chosen_depth` | Không đạt (RED: thiếu `data.group`) | `evidence/qa-red.txt` |
| Detail collapse, expand, level visibility and outline settings preserve hidden state | Invalid outline level is rejected in Vietnamese | `scenario_invalid_outline_level_is_rejected_in_vietnamese` | Không đạt (RED: thiếu `data.showLevels`) | `evidence/qa-red.txt` |
| Grid renders AutoFilter header buttons and Vietnamese filter popup | Clicking filter arrow opens Vietnamese checklist and applies filter | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Grid renders outline margin bars, level buttons and Data ribbon controls in Vietnamese | Clicking collapse button in outline gutter hides detail rows | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Grid renders outline margin bars, level buttons and Data ribbon controls in Vietnamese | Outline level button switches visible hierarchy depth | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |

## Trường hợp ngoài spec sẽ kiểm ở Pha 2
- Lọc ký tự đại diện (`*`, `?`), trống/không trống, Top N/%, trên/dưới trung bình, và lọc lại (`data.reapply`) sau khi sửa dữ liệu.
- Nhóm/hủy nhóm theo cột (`cols`) đến giới hạn 8 tầng và thiết lập `summaryBelow = false` / `summaryRight = false` kèm hoàn tác.
- Lưu/mở lại XLSX với AutoFilter và Outlines.

## Cần người xem (sau khi có bản build UI)
- Hiển thị nút mũi tên lọc ở tiêu đề, thứ tự danh sách tiếng Việt + mục `(Trống)` trong popup lọc.
- Thanh lề outline (gutter), nút cấp `1..8`, nút `-`/`+` và nhãn AccessKit tiếng Việt trên ribbon Data.
