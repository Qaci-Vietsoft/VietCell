# Báo cáo kiểm thử RED — `add-pivot-tables`

- **Trạng thái kiểm thử**: RED (trước khi cài đặt tính năng, viết từ `proposal.md` và delta spec đã duyệt G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T17:34:46Z
- **Lệnh đã chạy**: `cargo test -p vietcell-engine --test pivot_scenarios`
- **Mã thoát**: `101` (0 đạt, 10 không đạt)
- **File test**: `crates/engine/tests/pivot_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-pivot-tables/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Pivot creation reads a range or table and places the result | Create a pivot summing sales by region | `scenario_create_a_pivot_summing_sales_by_region` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot creation reads a range or table and places the result | Blank header is rejected in Vietnamese | `scenario_blank_or_duplicate_header_is_rejected_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot creation reads a range or table and places the result | Output would overwrite existing data | `scenario_pivot_output_overwrite_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot refresh recomputes from the source on demand only | Source edit is not visible until refresh | `scenario_source_edit_waits_for_refresh_then_updates_and_undoes` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot refresh recomputes from the source on demand only | Refresh picks up the new value | `scenario_source_edit_waits_for_refresh_then_updates_and_undoes` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot refresh recomputes from the source on demand only | Refresh after the source was deleted | `scenario_refresh_after_source_deleted_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Recommended pivots are deterministic and bounded | Text and numeric columns produce a recommendation | `scenario_text_and_numeric_columns_produce_deterministic_recommendation` | Không đạt (RED) | `evidence/qa-red.txt` |
| Recommended pivots are deterministic and bounded | Source without numeric columns | `scenario_recommend_without_numeric_columns_notifies_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot chart is bound to pivot results | Chart follows refresh | `scenario_pivot_chart_follows_refresh` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot chart is bound to pivot results | Chart for a deleted pivot | `scenario_chart_for_a_deleted_pivot_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot Fields pane is keyboard operable and Vietnamese | Add a field to Rows by keyboard (phần lệnh `pivot.update`) | `scenario_pivot_update_adds_row_field_and_undoes` | Không đạt (RED) | `evidence/qa-red.txt` |
| Pivot Fields pane is keyboard operable and Vietnamese | Add a field to Rows by keyboard (tương tác ngăn & AccessKit) | *(Chưa kiểm được ở tầng engine — cần UI/AccessKit test)* | Chưa kiểm được | `—` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Các lệnh PivotTable chưa được đăng ký (`pivot.create`, `pivot.update`, `pivot.refresh`, `pivot.delete`, `pivot.recommend`, `pivot.insertChart`)**
   - **Bước tái hiện**: Gọi `Session::execute("pivot.create", ...)` trên vùng `A1:C6` với đích `F1`.
   - **Mong đợi theo spec**: Dựng PivotTable tại ô đích, từ chối tiêu đề trống/trùng hoặc vùng đích bị đè, chỉ cập nhật khi gọi `pivot.refresh`, gợi ý bố cục ổn định, và gắn PivotChart cập nhật theo pivot.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand(...)`.
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

## Trường hợp ngoài spec & Cần người xem

- Ở pha GREEN cần kiểm tra thêm: lưu/mở lại PivotTable qua XLSX, tên tiêu đề trùng nhau, dữ liệu nguồn chứa chữ tiếng Việt có dấu cần sắp xếp theo locale `vi-VN`, và tương tác ngăn Pivot Fields bằng bàn phím + AccessKit trong `crates/ui/tests/`.
- **Cần người xem**: kiểm tra nhãn tiếng Việt trong ngăn Pivot Fields, thứ tự điều hướng bàn phím và thông báo trình đọc màn hình khi thêm/sắp xếp trường.
