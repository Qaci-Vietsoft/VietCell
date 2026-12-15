# Báo cáo kiểm thử RED — `add-row-column-insert-delete`

- **Trạng thái kiểm thử**: RED (trước cài đặt hoàn chỉnh, chạy sau G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T14:55:13Z
- **Lệnh đã chạy**: `cargo test -p vietcell-engine --test row_col_scenarios`
- **Mã thoát**: `1`
- **File test**: `crates/engine/tests/row_col_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-row-column-insert-delete/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Row and column insert and delete commands shift sheet state atomically | Insert row shifts cells, notes and formulas in one undo step | `scenario_insert_row_shifts_cells_notes_and_formulas_in_one_undo_step` | Không đạt (RED) | `evidence/qa-red.txt` |
| Row and column insert and delete commands shift sheet state atomically | Delete referenced column turns broken references into reference error | `scenario_delete_referenced_column_turns_broken_references_into_reference_error` | Không đạt (RED) | `evidence/qa-red.txt` |
| Row and column insert and delete commands shift sheet state atomically | Out-of-bounds insert or delete count is rejected in Vietnamese | `scenario_out_of_bounds_insert_or_delete_count_is_rejected_in_vietnamese` | Đạt (bị từ chối đúng biên) | `evidence/qa-red.txt` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Công thức không được viết lại tham chiếu khi chèn hàng**
   - **Bước tái hiện**: Thiết lập `A2 = 10`, `B3 = =A2*2`, gọi `row.insert` tại `at = 2`, `count = 1`.
   - **Mong đợi theo spec**: Công thức tại `B4` được viết lại thành `=A3*2` (`A3*2`).
   - **Thực tế**: Công thức tại `B4` vẫn giữ nguyên `A2*2`.
   - **Mức đề nghị**: Cao.

2. **Tham chiếu tới cột bị xóa không chuyển thành `#REF!`**
   - **Bước tái hiện**: Thiết lập `A1 = 5`, `B1 = 7`, `C1 = =A1+B1`, gọi `column.delete` tại `at = B`, `count = 1`.
   - **Mong đợi theo spec**: Ô dịch về `B1` có công thức chứa `#REF!` và đánh giá ra lỗi tham chiếu.
   - **Thực tế**: Ô `B1` vẫn giữ nguyên `A1+B1`.
   - **Mức đề nghị**: Cao.

## Trường hợp ngoài spec & Cần người xem

- Ở pha GREEN cần kiểm tra thêm: thông báo lỗi tiếng Việt có dấu khi `at = 0` hoặc `count = 0`, chèn/xóa nhiều hàng/cột liên tiếp, và hoàn tác/làm lại nhiều bước.
- Cần người xem: kiểm tra câu chữ tiếng Việt của thông báo lỗi từ chối và nhãn trên ribbon Home sau khi cài đặt.
