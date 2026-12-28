# Bằng chứng: kiểm thử kịch bản viết trước khi cài đặt (RT-EDIT-21)

- Ngày: 2026-12-28
- Change: `fix-insert-pushing-data-off-grid`
- Người viết: agent kiểm thử độc lập (không tham gia cài đặt)
- Trạng thái: **tạm thời (provisional)** — bằng chứng máy, chưa được người duyệt. Không phải QA
  đã chấp nhận.

## Đầu vào được dùng

Chỉ hai tài liệu spec, cộng API công khai của engine và các file kiểm thử tích hợp sẵn có
(để biết cách tạo phiên, chạy lệnh theo id và đọc kết quả):

| Tài liệu | sha256 |
| --- | --- |
| `openspec/changes/fix-insert-pushing-data-off-grid/proposal.md` | `3b4932e2c658f79ff117df9b4902c1c7a5bd587f19e13d9cb558835b158c7860` |
| `openspec/changes/fix-insert-pushing-data-off-grid/specs/engine/editing-operations/spec.md` | `efbc706d9dabca0dea71a5b941dc78a015f58007464ff8b80693e9e6823e21da` |

Không đọc `design.md`, `tasks.md` hay lịch sử git của mã sản phẩm.

Revision được kiểm thử: `1f5a7018eb516a581db3b4d1d85ef54be1ee1f3e` (nhánh
`fix-insert-pushing-data-off-grid`, chưa có bản sửa).

## File kiểm thử

- `crates/engine/tests/insert_off_grid_scenarios.rs`
- sha256: `f13097148b69d146080a3573fa71efcc687793bba06d88e14f3de6947a81a083`
- Chạy: `cargo test -p vietcell-engine --test insert_off_grid_scenarios`

Kiểm thử đi qua lệnh đã đăng ký (`row.insert`, `column.insert`, `data.subtotal`, cùng
`cell.set`, `selection.set`, `insert.note`, `review.newComment`, `insert.hyperlink`,
`home.bold` để dựng dữ liệu). Khi lệnh bị từ chối, kiểm thử khẳng định:

1. `outcome.kind() == "failed"` và bản định dạng tiếng Việt không báo thành công;
2. nội dung thông báo (đã định dạng bằng catalogue tiếng Việt) chứa địa chỉ ô, ví dụ
   `A1048576` — không so toàn bộ câu chữ;
3. nội dung workbook giống hệt trước khi chạy lệnh (`Content::same_content`);
4. số bước hoàn tác (`history().undo_len()`) không đổi.

Điều kiện GIVEN được kiểm tra trước khi chạy lệnh: ô ghi chú/bình luận thật sự có ghi chú
(`notes`) / luồng bình luận (`threads`) và không có giá trị; ô liên kết có mục trong
`hyperlinks`; ô "chỉ định dạng" (A1048576, C1048576, XFD2) không có giá trị nhưng có style khác
style mặc định (sau `home.bold`).

## Ánh xạ scenario → kiểm thử

| Scenario trong delta / suy ra từ proposal | Kiểm thử |
| --- | --- |
| Insert that would push content off the grid is refused (A1048576, `row.insert at=5`) | `scenario_row_insert_pushing_value_off_grid_is_refused` |
| — "anywhere above it": chèn ở hàng 1 và ở chính hàng 1048576 | `scenario_row_insert_refused_at_first_row_and_at_last_row` |
| — công thức là nội dung (proposal) | `scenario_row_insert_refused_when_last_row_holds_a_formula` |
| — chèn nhiều hàng, nội dung trong `count` hàng cuối (B1048574, count=3) | `scenario_multi_row_insert_refused_when_content_is_in_last_count_rows` |
| — nội dung ngoài dải bị đẩy không chặn (B1048573, count=3 → B1048576) | `scenario_multi_row_insert_allowed_when_content_is_above_the_band` |
| — ghi chú ở hàng cuối là nội dung (proposal) | `scenario_row_insert_refused_when_last_row_holds_a_note` |
| — bình luận ở hàng cuối là nội dung (proposal) | `scenario_row_insert_refused_when_last_row_holds_a_comment` |
| — liên kết ở hàng cuối là nội dung (proposal) | `scenario_row_insert_refused_when_last_row_holds_a_hyperlink` |
| Column insert at the right edge is refused the same way (XFD1, `column.insert at=B`) | `scenario_column_insert_pushing_value_off_grid_is_refused` |
| — chèn nhiều cột, nội dung trong `count` cột cuối (XFC5, count=2) | `scenario_multi_column_insert_refused_when_content_is_in_last_count_columns` |
| — ghi chú ở cột cuối (XFD10) | `scenario_column_insert_refused_when_last_column_holds_a_note` |
| — nội dung ở cột XFC không chặn chèn 1 cột (→ XFD1) | `scenario_column_insert_allowed_when_content_is_not_in_last_column` |
| Formatting alone at the edge does not block (hàng) | `scenario_formatting_only_last_row_does_not_block_row_insert` |
| — tương tự cho cột cuối (proposal) | `scenario_formatting_only_last_column_does_not_block_column_insert` |
| Subtotals do not push content off the grid | `scenario_subtotal_pushing_value_off_grid_is_refused` |
| — "the same message": thông báo của tổng phụ trùng với của `row.insert` cho cùng ô | `scenario_subtotal_refusal_uses_the_same_message_as_row_insert` |
| Đối chứng: cùng tổng phụ thành công khi hàng cuối trống | `control_subtotal_without_edge_content_succeeds` |

Ghi chú về liên kết: `insert.hyperlink` trên ô trống luôn ghi địa chỉ liên kết làm chữ hiển thị,
nên qua lệnh không tạo được "liên kết đứng một mình". Kiểm thử liên kết vì vậy phủ "ô có liên
kết", không tách riêng được liên kết khỏi giá trị.

Ghi chú về thứ tự: spec nói thông báo nêu "ô có nội dung đầu tiên" nhưng không định nghĩa thứ
tự quét, nên mỗi kiểm thử từ chối chỉ đặt **một** ô có nội dung trong dải bị đẩy.

## Tái hiện mất dữ liệu trên mã chưa sửa

Một probe tạm thời (đã xoá khỏi file trước khi tính sha256) xác nhận GIVEN của các kịch bản
thật sự gây mất dữ liệu trên revision `1f5a7018`:

- `A1048576="cuối"`, `row.insert at=5` → sau lệnh A1048576 = `Blank` (giá trị mất).
- `XFD1="phải"`, `column.insert at=B` → sau lệnh XFD1 = `Blank` (giá trị mất).
- Dữ liệu A1:B5 (Vùng/Số; Bắc 1, Bắc 2, Nam 3, Nam 4) + `A1048576="cuối"`, `data.subtotal
  range=A1:B5 groupBy=A function=sum columns=B` → lệnh báo `done`, chèn 3 hàng (Bắc Tổng, Nam
  Tổng, Tổng cộng ở A4, A7, A8) và A1048572..A1048576 đều `Blank` — "cuối" bị đẩy ra ngoài lưới.

## Kết quả trên mã chưa sửa (revision `1f5a7018`)

`test result: FAILED. 5 passed; 12 failed` — đúng kỳ vọng: mọi kịch bản từ chối đều thất bại vì
lệnh hiện tại báo thành công (`done-with-text` "Inserted {count} rows"/"columns"; tổng phụ báo
`done`) và âm thầm làm mất dữ liệu ở biên.

| Kiểm thử | Kết quả | Lý do |
| --- | --- | --- |
| `scenario_row_insert_pushing_value_off_grid_is_refused` | FAILED | kind = `done-with-text`, cần `failed` |
| `scenario_row_insert_refused_at_first_row_and_at_last_row` | FAILED | kind = `done-with-text` |
| `scenario_row_insert_refused_when_last_row_holds_a_formula` | FAILED | kind = `done-with-text` |
| `scenario_multi_row_insert_refused_when_content_is_in_last_count_rows` | FAILED | kind = `done-with-text` |
| `scenario_row_insert_refused_when_last_row_holds_a_note` | FAILED | kind = `done-with-text` |
| `scenario_row_insert_refused_when_last_row_holds_a_comment` | FAILED | kind = `done-with-text` |
| `scenario_row_insert_refused_when_last_row_holds_a_hyperlink` | FAILED | kind = `done-with-text` |
| `scenario_column_insert_pushing_value_off_grid_is_refused` | FAILED | kind = `done-with-text` |
| `scenario_multi_column_insert_refused_when_content_is_in_last_count_columns` | FAILED | kind = `done-with-text` |
| `scenario_column_insert_refused_when_last_column_holds_a_note` | FAILED | kind = `done-with-text` |
| `scenario_subtotal_pushing_value_off_grid_is_refused` | FAILED | kind = `done`, cần `failed` |
| `scenario_subtotal_refusal_uses_the_same_message_as_row_insert` | FAILED | `row.insert` tham chiếu báo `done-with-text` |
| `scenario_multi_row_insert_allowed_when_content_is_above_the_band` | ok | hành vi hiện tại đã đúng (hồi quy) |
| `scenario_column_insert_allowed_when_content_is_not_in_last_column` | ok | hành vi hiện tại đã đúng (hồi quy) |
| `scenario_formatting_only_last_row_does_not_block_row_insert` | ok | hành vi hiện tại đã đúng (hồi quy) |
| `scenario_formatting_only_last_column_does_not_block_column_insert` | ok | hành vi hiện tại đã đúng (hồi quy) |
| `control_subtotal_without_edge_content_succeeds` | ok | đối chứng |

Kiểm tra công cụ trên file kiểm thử: `cargo fmt -p vietcell-engine` (chỉ file này thay đổi) và
`cargo clippy -p vietcell-engine --tests -- -D warnings` sạch.

## Quy tắc cho agent cài đặt

Agent cài đặt không được sửa, tắt hay bỏ qua các kiểm thử trong file trên. Sau khi có bản sửa,
agent kiểm thử độc lập sẽ chạy lại trên revision đã build và ghi `test-report.md`.
