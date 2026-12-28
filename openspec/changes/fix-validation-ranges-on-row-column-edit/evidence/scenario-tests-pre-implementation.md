# Bằng chứng: kiểm thử kịch bản viết trước khi cài đặt (RT-EDIT-20)

- Ngày: 2026-12-29
- Change: `fix-validation-ranges-on-row-column-edit`
- Người viết: agent kiểm thử độc lập (không tham gia cài đặt)
- Trạng thái: **tạm thời (provisional)**. Đây là bằng chứng do agent tạo, chưa được người duyệt.
  Không phải QA đã chấp nhận.

## Đầu vào được dùng

| Tài liệu | sha256 |
| --- | --- |
| `openspec/changes/fix-validation-ranges-on-row-column-edit/proposal.md` | `520a004a0593f5155bf572296fe48304de8ac5e218dae23f4636a959fde01793` |
| `openspec/changes/fix-validation-ranges-on-row-column-edit/specs/engine/editing-operations/spec.md` | `f7ea90a380de4639c1f3e9bbb2a168c6b6e7b6af1f891b3fbf67a59d798d6649` |

Revision được kiểm thử: `1a1c948ec04339b7a40d0933a8288fccc1ec6030` (nhánh
`fix-validation-ranges-on-row-column-edit`, chưa có bản sửa).

Ngoài hai tài liệu trên, agent đã đọc:

- các kiểm thử sẵn có để học cách dựng kiểm thử: `crates/engine/tests/support/mod.rs`,
  `validation_error_style_scenarios.rs`, `validation_bounded_kinds.rs`,
  `row_col_insert_delete.rs`, `row_col_scenarios.rs` (đoạn `#REF!`) và các lời gọi
  `"items"` trong `paste_special_variants.rs` và `crates/ui/tests/checkbox_dropdown_scenarios.rs`
  (chỉ grep);
- kiểu dữ liệu công khai trong `crates/model/src/validation.rs` (`Validation`,
  `ValidationKind`), trường `validations` của `Sheet`, các export của `crates/model/src/lib.rs`,
  `Value` và `CellError` trong `crates/core/src/value.rs`, `Cargo.toml` (`[workspace.lints]`)
  và `clippy.toml`;
- trong `crates/engine/src/cmd/controls.rs`: dòng 33–90 (`VALIDATION_PARAMS` và phần đầu
  `parse_bound`), vì `docs/commands.md` không có mục `data.validation`; dòng 148–153 (chữ ký
  `pub fn list_items`), dòng 505–535 (đăng ký lệnh), danh sách chữ ký hàm (`grep "^pub fn\|^fn "`);
- `crates/engine/src/cmd.rs` (danh sách `pub mod`) và chữ ký `content_snapshot`;
- mục EDIT-20 trong `qa/retest-2026-12-21/chinh-sua.md`;
- `openspec/specs/model/conditional-formatting-and-validation/spec.md` (chỉ grep, để tìm cú
  pháp nguồn danh sách; không có).

Không đọc `design.md`, `tasks.md`, phần thân hàm sản phẩm khác (kể cả `cmd/row_tools.rs` mà
proposal nêu tên) hay lịch sử git của mã sản phẩm.

### Probe cú pháp nguồn danh sách

Spec không nêu cách viết `items` để lấy mục từ vùng ô. Một probe tạm thời (đã xoá khỏi file trước
khi tính sha256) trên revision `1a1c948` cho thấy:

- `C1:C3` và `$C$1:$C$3` được lưu thành danh sách chữ `List { items: ["C1:C3"] }`;
- `=C1:C3` và `=$C$1:$C$3` được lưu thành `Range { source: C1:C3 }`;
- `=Trang tính 1!C1:C3` bị từ chối.

Kiểm thử dùng `=C1:C3` và khẳng định điều kiện tiên quyết là quy tắc được lưu dạng `Range`
với nguồn `C1:C3`, và `list_items` trả về đúng các mục trước khi chèn cột.

## File kiểm thử

- `crates/engine/tests/validation_ranges_scenarios.rs`
- sha256: `fa205cbacf89b47c3d804cf28ebaf79300367d58ded4100df4eab6bfebcc8541`
- Chạy: `cargo test -p vietcell-engine --test validation_ranges_scenarios`

Kiểm thử chỉ đi qua lệnh đã đăng ký: `file.new`, `cell.set`, `data.validation` (tham số
`range`, `kind`, `items`/`min`/`max`, `mode=stop`), `home.conditionalFormat`, `row.insert`,
`row.delete`, `column.insert`, `column.delete`, `history.undo`. Mỗi kiểm thử kiểm tra cả:

1. vùng lưu trong quy tắc (`sheet.validations[..].ranges`, so dạng A1);
2. hành vi: giá trị bị quy tắc `stop` từ chối (`cell.set` không hoàn tất và ô giữ nguyên) ở ô
   thuộc vùng đã dời, được nhận ở ô đã ra khỏi vùng.

Quy tắc dùng: danh sách `Có,Không` (giống bản tái hiện, nhập `50`) hoặc số nguyên 1–10 (nhập
`50`). Chỉ dùng vùng nhiều ô để `to_a1()` không bị nhập nhằng.

## Ánh xạ scenario → kiểm thử

| Scenario trong delta | Kiểm thử |
| --- | --- |
| Deleting a referenced row breaks only that reference (đối chứng) | `control_deleting_a_referenced_row_breaks_only_that_reference` |
| Insert shifts conditional ranges (đối chứng) | `control_insert_shifts_conditional_ranges` |
| Insert is one undo step (đối chứng: 200 công thức + vùng CF, `column.insert at=B`, một lần hoàn tác, `same_content`) | `control_column_insert_adjusting_hundreds_of_formulas_is_one_undo_step` |
| Insert and delete move validation ranges: đúng trình tự spec (A3:A5 → chèn trên hàng 1 → A4:A6; A3 nhận, A4/A6 kiểm; xoá hàng 5 → A4:A5) | `scenario_insert_then_delete_moves_the_validation_range` |
| — chèn hàng bên trong vùng làm vùng giãn (A3:A5, chèn 2 hàng tại 4 → A3:A7) | `scenario_row_insert_inside_the_range_grows_the_validation_range` |
| — chèn hàng bên dưới vùng không đổi vùng (hồi quy) | `scenario_row_insert_below_the_range_leaves_it_alone` |
| — xoá hàng chồng mép trên giữ lại các hàng còn lại (xoá 2–3 → A2:A3) | `scenario_row_delete_overlapping_the_top_keeps_the_remaining_rows` |
| — "a rule whose whole range is deleted no longer exists"; quy tắc khác (C1:C2) còn nguyên | `scenario_rule_whose_whole_range_is_deleted_no_longer_exists` |
| — xoá hàng bao trùm toàn vùng (xoá 2–6) | `scenario_deleting_rows_around_the_whole_range_removes_the_rule` |
| — chèn cột bên trái vùng (C2:E2 → D2:F2) | `scenario_column_insert_left_of_the_range_moves_it_right` |
| — chèn cột bên trong vùng (→ C2:F2) | `scenario_column_insert_inside_the_range_grows_it` |
| — xoá cột bên trái vùng (→ B2:D2) | `scenario_column_delete_left_of_the_range_moves_it_left` |
| — xoá cột bên trong vùng (→ C2:D2) | `scenario_column_delete_inside_the_range_shrinks_it` |
| — xoá toàn bộ cột của vùng làm mất quy tắc | `scenario_deleting_the_whole_column_range_removes_the_rule` |
| — một lần hoàn tác sau chèn hàng đưa vùng về A3:A5 (proposal; kết hợp "Insert is one undo step") | `scenario_one_undo_restores_the_validation_range_after_a_row_insert` |
| — một lần hoàn tác sau khi xoá toàn vùng đưa quy tắc trở lại | `scenario_one_undo_restores_a_rule_whose_whole_range_was_deleted` |
| — một lần hoàn tác sau xoá cột | `scenario_one_undo_restores_the_validation_range_after_a_column_delete` |
| A list rule's source range follows the edit (nguồn C1:C3, quy tắc A1:A3, chèn cột B → nguồn D1:D3; vẫn đưa ra và nhận đúng mục; probe ghi `Xoài` vào C1 cũ vẫn bị từ chối) | `scenario_list_source_range_follows_a_column_insert_before_it` |
| — chèn cột A dời cả vùng quy tắc (→ B1:B3) lẫn nguồn (→ D1:D3) | `scenario_list_source_range_and_rule_range_both_follow_a_column_insert` |

Các kiểm thử có dấu "—" là suy ra từ requirement ("move … validation ranges with it") và
proposal ("dời (hoặc giãn, co)", "bỏ ràng buộc khi toàn bộ vùng bị xoá", "một lần hoàn tác").
Trường hợp chèn đúng tại hàng/cột đầu của vùng không được kiểm vì spec không nói rõ dời hay giãn.

## Kết quả trên mã chưa sửa (revision `1a1c948`)

`test result: FAILED. 4 passed; 15 failed` — đúng kỳ vọng. Mọi kiểm thử thất bại đều dừng ở
khẳng định đầu tiên về vùng quy tắc sau lệnh: vùng ràng buộc giữ nguyên (không dời, không giãn,
không co, không bị bỏ). Không có kiểm thử nào thất bại ở điều kiện tiên quyết.

| Kiểm thử | Kết quả | Lý do |
| --- | --- | --- |
| `control_deleting_a_referenced_row_breaks_only_that_reference` | ok | đối chứng |
| `control_insert_shifts_conditional_ranges` | ok | đối chứng |
| `control_column_insert_adjusting_hundreds_of_formulas_is_one_undo_step` | ok | đối chứng |
| `scenario_row_insert_below_the_range_leaves_it_alone` | ok | hành vi hiện tại đã đúng (hồi quy) |
| `scenario_insert_then_delete_moves_the_validation_range` | FAILED | vùng là `A3:A5`, cần `A4:A6` |
| `scenario_row_insert_inside_the_range_grows_the_validation_range` | FAILED | `A3:A5`, cần `A3:A7` |
| `scenario_row_delete_overlapping_the_top_keeps_the_remaining_rows` | FAILED | `A3:A5`, cần `A2:A3` |
| `scenario_rule_whose_whole_range_is_deleted_no_longer_exists` | FAILED | còn `[A3:A5],[C1:C2]`, cần chỉ `[C1:C2]` |
| `scenario_deleting_rows_around_the_whole_range_removes_the_rule` | FAILED | quy tắc `A3:A5` vẫn còn |
| `scenario_column_insert_left_of_the_range_moves_it_right` | FAILED | `C2:E2`, cần `D2:F2` |
| `scenario_column_insert_inside_the_range_grows_it` | FAILED | `C2:E2`, cần `C2:F2` |
| `scenario_column_delete_left_of_the_range_moves_it_left` | FAILED | `C2:E2`, cần `B2:D2` |
| `scenario_column_delete_inside_the_range_shrinks_it` | FAILED | `C2:E2`, cần `C2:D2` |
| `scenario_deleting_the_whole_column_range_removes_the_rule` | FAILED | quy tắc `C2:E2` vẫn còn |
| `scenario_one_undo_restores_the_validation_range_after_a_row_insert` | FAILED | bước chèn không dời vùng (`A3:A5`, cần `A4:A6`) nên chưa tới bước hoàn tác |
| `scenario_one_undo_restores_a_rule_whose_whole_range_was_deleted` | FAILED | bước xoá không bỏ quy tắc nên chưa tới bước hoàn tác |
| `scenario_one_undo_restores_the_validation_range_after_a_column_delete` | FAILED | bước xoá cột không co vùng (`C2:E2`, cần `C2:D2`) |
| `scenario_list_source_range_follows_a_column_insert_before_it` | FAILED | nguồn vẫn `C1:C3`, cần `D1:D3` |
| `scenario_list_source_range_and_rule_range_both_follow_a_column_insert` | FAILED | vùng quy tắc `A1:A3`, cần `B1:B3` |

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine --check`: sạch (rc=0).
- `cargo clippy -p vietcell-engine --tests -- -D warnings`: sạch (rc=0).
- File không có `#[ignore]`, `#[allow]`; có `#![cfg(test)]`.
- Lệnh chạy qua wrapper khoá dùng chung `target/wt-impl`.

## Quy tắc cho agent cài đặt

Agent cài đặt **không được sửa, tắt, bỏ qua hay đánh `#[ignore]`** các kiểm thử trong
`crates/engine/tests/validation_ranges_scenarios.rs`. Nếu cho rằng một kiểm thử sai so với spec,
phải nêu ra để người duyệt và agent kiểm thử độc lập xem lại. Sau khi có bản sửa, agent kiểm
thử độc lập sẽ chạy lại trên revision đã build và ghi `test-report.md`.
