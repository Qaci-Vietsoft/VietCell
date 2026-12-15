# Báo cáo kiểm thử RED — `add-what-if-and-solver-tools`

- **Trạng thái kiểm thử**: RED (trước khi cài đặt tính năng, viết từ `proposal.md` và delta spec đã duyệt G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T17:34:54Z
- **Lệnh đã chạy**: `cargo test -p vietcell-engine --test whatif_solver_scenarios`
- **Mã thoát**: `101` (0 đạt, 18 không đạt)
- **File test**: `crates/engine/tests/whatif_solver_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-what-if-and-solver-tools/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Goal Seek command restores inputs when it fails | Goal seek converges | `scenario_goal_seek_converges_and_undoes` | Không đạt (RED) | `evidence/qa-red.txt` |
| Goal Seek command restores inputs when it fails | Unreachable target restores the input | `scenario_goal_seek_unreachable_target_restores_input` | Không đạt (RED) | `evidence/qa-red.txt` |
| Goal Seek command restores inputs when it fails | Target cell is not a formula | `scenario_goal_seek_non_formula_target_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Data table command fills a grid of results | One-variable table | `scenario_data_table_one_variable` | Không đạt (RED) | `evidence/qa-red.txt` |
| Data table command fills a grid of results | Table exceeding the limit is rejected | `scenario_data_table_exceeding_limit_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Scenario commands save, apply and delete named input sets | Apply a saved scenario | `scenario_save_apply_and_delete_scenario` | Không đạt (RED) | `evidence/qa-red.txt` |
| Scenario commands save, apply and delete named input sets | Duplicate scenario name | `scenario_duplicate_scenario_name_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Scenario commands save, apply and delete named input sets | Apply a missing scenario | `scenario_apply_missing_scenario_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Solver command reports its stopping reason | Feasible linear problem | `scenario_solver_feasible_linear_problem` | Không đạt (RED) | `evidence/qa-red.txt` |
| Solver command reports its stopping reason | Infeasible constraints | `scenario_solver_infeasible_constraints_restores_inputs` | Không đạt (RED) | `evidence/qa-red.txt` |
| Solver command reports its stopping reason | Time limit reached | `scenario_solver_time_limit_reached_restores_inputs` | Không đạt (RED) | `evidence/qa-red.txt` |
| Descriptive statistics command summarises numeric ranges | Describe a numeric column | `scenario_analysis_describe_numeric_column_and_undo` | Không đạt (RED) | `evidence/qa-red.txt` |
| Descriptive statistics command summarises numeric ranges | Range without numbers is rejected | `scenario_analysis_describe_without_numbers_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Descriptive statistics command summarises numeric ranges | Single value has no sample deviation | `scenario_analysis_describe_single_value_handles_sample_deviation` | Không đạt (RED) | `evidence/qa-red.txt` |
| Consolidate command can keep live links to sources | Linked consolidation updates with source | `scenario_linked_consolidation_updates_with_source` | Không đạt (RED) | `evidence/qa-red.txt` |
| Consolidate command can keep live links to sources | No source ranges provided | `scenario_consolidate_no_sources_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table relationship declares one key between two tables | Create a valid relationship | `scenario_create_valid_table_relationship_and_undo` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table relationship declares one key between two tables | Duplicate key on the one side | `scenario_relationship_duplicate_key_on_one_side_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Các lệnh What-If và Solver chưa được đăng ký (`whatif.goalSeek`, `whatif.dataTable`, `whatif.scenarioSave`, `whatif.scenarioApply`, `whatif.scenarioDelete`, `solver.run`)**
   - **Bước tái hiện**: Gọi `Session::execute("whatif.goalSeek", ...)` hoặc `Session::execute("solver.run", ...)`.
   - **Mong đợi theo spec**: Thực thi Goal Seek, Data Table, Scenario Manager và Solver, trả thông điệp/trạng thái dừng tiếng Việt, hoàn tác một bước và khôi phục giá trị gốc khi thất bại.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand(...)`.
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

2. **Các lệnh Data Analysis, Consolidate và Relationship chưa được đăng ký (`analysis.describe`, `data.consolidate`, `data.relationship`)**
   - **Bước tái hiện**: Gọi `Session::execute("analysis.describe", ...)`, `data.consolidate` hoặc `data.relationship`.
   - **Mong đợi theo spec**: Tính bảng thống kê mô tả, hợp nhất vùng có liên kết công thức, và khai báo quan hệ một-nhiều kiểm tra tính duy nhất khoá bên một.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand(...)`.
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

## Trường hợp ngoài spec & Cần người xem

- Ở pha GREEN cần kiểm tra thêm: Data Table 2 biến, kịch bản lưu/đọc lại qua XLSX với tên và ghi chú tiếng Việt, bài toán Solver có ràng buộc số nguyên/nhị phân, và `Table` chưa lưu/nạp qua XLSX (cần xác nhận cách nạp bảng trong `file.open` khi triển khai `data.relationship`).
- **Cần người xem**: kiểm tra nhãn tiếng Việt trong các hộp thoại Goal Seek, Scenario Manager, Data Table, Solver, Consolidate, Relationships và Thống kê mô tả.
