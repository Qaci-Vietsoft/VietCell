# Báo cáo kiểm thử (QA RED Baseline) — `add-merge-alignment-and-borders`

- **Trạng thái hiện tại:** **RED (Pha Việc 1 — trước khi cài đặt)**
- **Bản build đã kiểm (commit):** `2fa5fda2b2a71e358defe17d752a320a0b34d998`
- **Hệ điều hành:** Windows (`x86_64-pc-windows-msvc`, PowerShell 5.1 + MSVC BuildTools 2022)
- **Thời điểm chạy:** `2026-12-15 00:33:19 +07:00` (`2026-12-14T17:33:19Z`)
- **File test theo scenario:** `crates/engine/tests/merge_borders_scenarios.rs`
- **Lệnh đã chạy:**
  `cmd /c "\"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat\" >nul && cargo test -p vietcell-engine --test merge_borders_scenarios"`
- **Mã thoát:** `1` (lỗi biên dịch do `Sheet::merges` chưa được gắn vào `Sheet`, đồng thời các lệnh `home.mergeCells`, `home.mergeAcross`, `home.unmergeCells`, `home.mergeCenter`, `home.alignTop`, `home.alignMiddle`, `home.alignBottom`, `home.increaseIndent`, `home.decreaseIndent`, `home.shrinkToFit`, `home.orientation`, `home.doubleUnderline`, `home.strikethrough` và tham số mở rộng của `home.borders` chưa được đăng ký).

## Bảng truy vết scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Merge commands combine cells into one range keeping only the top-left value | Merge cells keeps only the top-left value | `scenario_merge_cells_keeps_only_the_top_left_value` | Không đạt (RED: `Sheet::merges` chưa có) | `evidence/qa-red.txt` |
| Merge commands combine cells into one range keeping only the top-left value | Merge across creates one merged range per row | `scenario_merge_across_creates_one_merged_range_per_row` | Không đạt (RED: `Sheet::merges` chưa có) | `evidence/qa-red.txt` |
| Merge commands combine cells into one range keeping only the top-left value | Full containment absorbs existing merge | `scenario_full_containment_absorbs_existing_merge` | Không đạt (RED: `Sheet::merges` chưa có) | `evidence/qa-red.txt` |
| Merge commands combine cells into one range keeping only the top-left value | Partial overlap with existing merge is rejected in Vietnamese | `scenario_partial_overlap_with_existing_merge_is_rejected_in_vietnamese` | Không đạt (RED: `Sheet::merges` chưa có) | `evidence/qa-red.txt` |
| Merge commands combine cells into one range keeping only the top-left value | Single cell merge or unmerge is refused or no-op safely | `scenario_single_cell_merge_or_unmerge_is_refused_or_noop_safely` | Không đạt (RED: `Sheet::merges` chưa có) | `evidence/qa-red.txt` |
| Merge and center toggles merge and horizontal center alignment | Merge and center a title row | `scenario_merge_and_center_a_title_row` | Không đạt (RED: `Sheet::merges` chưa có) | `evidence/qa-red.txt` |
| Merge and center toggles merge and horizontal center alignment | Merge and center unmerges when already merged | `scenario_merge_and_center_unmerges_when_already_merged` | Không đạt (RED: `Sheet::merges` chưa có) | `evidence/qa-red.txt` |
| Alignment supports vertical alignment, indent, shrink to fit and text rotation | Set vertical alignment and indent | `scenario_set_vertical_alignment_and_indent` | Không đạt (RED: chưa biên dịch/lệnh chưa có) | `evidence/qa-red.txt` |
| Alignment supports vertical alignment, indent, shrink to fit and text rotation | Indent is bounded between 0 and 250 | `scenario_indent_is_bounded_between_0_and_250` | Không đạt (RED: chưa biên dịch/lệnh chưa có) | `evidence/qa-red.txt` |
| Alignment supports vertical alignment, indent, shrink to fit and text rotation | Orientation accepts preset directions and numeric degrees | `scenario_orientation_accepts_preset_directions_and_numeric_degrees` | Không đạt (RED: chưa biên dịch/lệnh chưa có) | `evidence/qa-red.txt` |
| Alignment supports vertical alignment, indent, shrink to fit and text rotation | Invalid orientation value is rejected in Vietnamese | `scenario_invalid_orientation_value_is_rejected_in_vietnamese` | Không đạt (RED: chưa biên dịch/lệnh chưa có) | `evidence/qa-red.txt` |
| Double underline and strikethrough update interned font style | Double underline replaces single underline | `scenario_double_underline_replaces_single_underline` | Không đạt (RED: chưa biên dịch/lệnh chưa có) | `evidence/qa-red.txt` |
| Double underline and strikethrough update interned font style | Strikethrough toggles on Vietnamese text | `scenario_strikethrough_toggles_on_vietnamese_text` | Không đạt (RED: chưa biên dịch/lệnh chưa có) | `evidence/qa-red.txt` |
| Border presets apply computed edges, line styles and colours over the selection | Outside preset formats only outer edges | `scenario_outside_preset_formats_only_outer_edges` | Không đạt (RED: chưa biên dịch/`home.borders` chưa có tham số) | `evidence/qa-red.txt` |
| Border presets apply computed edges, line styles and colours over the selection | None preset clears borders including shared neighbor edges | `scenario_none_preset_clears_borders_including_shared_neighbor_edges` | Không đạt (RED: chưa biên dịch/`home.borders` chưa có tham số) | `evidence/qa-red.txt` |
| Border presets apply computed edges, line styles and colours over the selection | Unknown border preset is rejected in Vietnamese | `scenario_unknown_border_preset_is_rejected_in_vietnamese` | Không đạt (RED: chưa biên dịch/`home.borders` chưa có tham số) | `evidence/qa-red.txt` |
| Grid renders merged ranges as a single cell and navigates past hidden merged cells | Clicking inside a merged range selects the whole merge | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Grid renders merged ranges as a single cell and navigates past hidden merged cells | Arrow navigation skips across merged span | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Grid and ribbon render rotation, indent, shrink to fit, double underline and border presets in Vietnamese | Rotated Vietnamese header renders without clipping tone marks | *(UI grid-view — cần người xem & kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |
| Grid and ribbon render rotation, indent, shrink to fit, double underline and border presets in Vietnamese | Border menu and orientation menu run registered commands | *(UI grid-view — kiểm ở Pha 2)* | Chưa kiểm được | Chờ bản build UI |

## Trường hợp ngoài spec sẽ kiểm ở Pha 2
- Gộp ô chứa công thức ở ô góc trên-trái và công thức tham chiếu từ bên ngoài vào các ô bị xóa giá trị; hoàn tác và làm lại nhiều bước.
- Lưu/mở lại XLSX với vùng gộp, góc xoay `-90..=90`/`vertical`, gạch chân đôi, gạch ngang, viền chéo và nét đôi.
- Gộp ô giao với bảng (`Table`) hiện có để xác nhận thông báo từ chối tiếng Việt.

## Cần người xem (sau khi có bản build UI)
- Cảm nhận hiển thị chữ tiếng Việt xoay góc (không cắt dấu thanh trên `Quý 1`, `Tháng 12`), thụt lề, thu nhỏ vừa ô, gạch chân đôi và các mẫu viền chéo/nét đôi trên lưới.
- Nhãn tiếng Việt và khả năng thao tác của menu viền, menu xoay chữ, các nút gộp ô trên ribbon Home.
