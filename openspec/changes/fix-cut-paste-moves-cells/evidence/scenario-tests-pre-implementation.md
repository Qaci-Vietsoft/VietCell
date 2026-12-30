# Bằng chứng: kiểm thử kịch bản viết trước khi cài đặt (RT-EDIT-07)

- Ngày: 2026-12-29
- Change: `fix-cut-paste-moves-cells`
- Người viết: agent kiểm thử độc lập (không tham gia cài đặt)
- Trạng thái: **tạm thời (provisional)**, là bằng chứng do agent tạo và **chưa có người duyệt**.
  Đây chưa phải QA đã chấp nhận, cũng không phải bằng chứng G1/G2.

## Đầu vào được dùng

| Tài liệu | sha256 |
| --- | --- |
| `openspec/changes/fix-cut-paste-moves-cells/proposal.md` | `c06744230c41d10bc65ce887fe924b3658c95990abe9543b9daaa6475dde9cc5` |
| `openspec/changes/fix-cut-paste-moves-cells/specs/engine/editing-operations/spec.md` | `7271ed3a8087a9aa827c4544d66935f819219e2bc3b129b00cce46a3a1e5fb4e` |

Revision được kiểm thử: `1a40dc959c4783d32d854b21074f663cbc166464` (nhánh
`fix-cut-paste-moves-cells`, chưa có bản sửa).

Ngoài hai tài liệu trên, agent chỉ đọc các nguồn sau:

- Các kiểm thử tích hợp có sẵn, để học cách dùng harness: `crates/engine/tests/clipboard.rs`,
  `paste_special_scenarios.rs`, `comments_protection_scenarios.rs`, `formulas.rs` (hàm `define`,
  dạng chuỗi công thức) và `support/mod.rs`.
- Chữ ký công khai, tức khai báo struct/trường `pub`, trong
  `crates/model/src/{sheet/mod.rs,workbook.rs,cells/cell.rs,annotation/note.rs,annotation/thread.rs}`,
  cùng chữ ký `Registry::list`, `Registry::resolve` và struct `Listing` trong
  `crates/engine/src/cmd/registry.rs`.
- Tham số lệnh: không có sẵn bản build `vietcell-cli`. Agent dùng danh sách lệnh
  `plan/axis-format-commands.json` (đầu ra `list --json` cũ, ngày 13/12/2026). Riêng
  `edit.pasteSpecial` và `review.newComment` thì tra schema lúc chạy qua `Registry::resolve`.
- `qa/retest-2026-12-21/chinh-sua.md` mục EDIT-07 và
  `qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-07.txt`.
- `docs/keyboard-shortcuts.md`, để tìm lệnh huỷ cắt (Esc). Không tìm thấy.

Agent **không** đọc `design.md`, `tasks.md`, mã nguồn sản phẩm ngoài các chữ ký nêu trên, hay
lịch sử git của mã sản phẩm.

## File kiểm thử

- `crates/engine/tests/cut_paste_scenarios.rs`
- sha256: `a7310ebaf89a00b6dd309c2f00fdfef3724e518c9784fcd0dd315f95fe9e4644`
- `#![cfg(test)]`, không dùng `#[ignore]` hay `#[allow]`.
- Chạy: `cargo test -p vietcell-engine --test cut_paste_scenarios`. Agent chạy qua script khoá
  build chung, không gọi cargo trực tiếp.

Các kiểm thử chỉ đi qua lệnh đã đăng ký: `edit.cut`, `edit.copy`, `edit.paste`,
`edit.pasteSpecial`, `history.undo`, `cell.set`, `selection.set`, `insert.note`,
`review.newComment`, `sheet.add`, `sheet.activate`, `formula.defineName`. Trạng thái được đọc qua
API mô hình công khai: `Sheet::cells` (giá trị đệm, `CellContent::Formula { source }`), `notes`,
`threads`, `Workbook::names` và `history().undo_len()`.

Trước khi so sánh, công thức được chuẩn hoá: bỏ `=` ở đầu, bỏ `$`, dấu nháy và khoảng trắng, rồi
viết hoa. Spec quy định tham chiếu trỏ tới đâu, không quy định cách viết.

## Ánh xạ scenario → kiểm thử

| Scenario (delta / spec gốc / proposal) | Kiểm thử |
| --- | --- |
| Delta "Cutting and pasting moves…", WHEN 1: cắt A1, không làm gì thêm → A1 vẫn 5, C1 vẫn 50 | `scenario_cut_alone_leaves_a1_and_its_dependent_unchanged` |
| Delta "Cutting and pasting moves…", WHEN 2: dán vào E5 → E5 = 5 kèm ghi chú, A1 trống và không có ghi chú, C1 = `=E5*10` ra 50; một lần hoàn tác khôi phục A1, ghi chú và `=A1*10` | `scenario_paste_after_cut_moves_value_note_and_reference_in_one_undo_step` |
| Delta "A cut formula moves with its own references": A1 = 2, A2 = `=A1*3`, cắt A1:A2 rồi dán sang trang `Dich` tại B1 → `Dich!B2` trỏ vào B1 của trang đó và ra 6, nguồn trống, D1 `=A2+1` thành `Dich!B2+1`; một lần hoàn tác khôi phục. Kiểm thử này cũng phủ ý "cho phép cắt ô có công thức". | `scenario_cut_formula_block_moves_to_another_sheet_with_its_references` |
| Spec gốc "Cut source survives until paste", nhánh huỷ: cắt rồi không dán → nguồn không đổi. Nếu registry có lệnh huỷ cắt thì chạy lệnh đó. | `scenario_cut_source_survives_when_cut_is_cancelled` |
| Spec gốc "Cut source survives until paste", nhánh sao chép khối khác (theo proposal): cắt A1, sao chép B3, dán E5 → A1 và C1 không đổi, E5 nhận bản sao | `scenario_cut_source_survives_when_another_block_is_copied` |
| Proposal: `edit.cut` không đổi ô nào và không tạo bước hoàn tác | `cut_changes_nothing_and_adds_no_undo_step` |
| Proposal: sau khi chuyển, dấu cắt bị xoá; dán lần nữa là dán bản sao, không xoá lại nguồn | `second_paste_after_move_pastes_a_copy_without_clearing_again` |
| Proposal (agent chọn, PIC cần xác nhận): `edit.pasteSpecial` với khối cắt bị từ chối, có thông báo, không đổi gì | `paste_special_with_a_cut_block_is_refused_and_changes_nothing` |
| Proposal: tên định nghĩa trỏ vào nguồn chuyển theo; hoàn tác khôi phục | `defined_name_referring_to_the_cut_source_follows_the_move` |
| Proposal: bình luận (luồng) đi theo ô | `comment_thread_moves_with_the_cut_cell` |

Không kiểm thử: lựa chọn "nguồn bị sửa giữa lúc cắt và lúc dán thì vẫn chuyển nội dung hiện tại".
Proposal ghi rõ đây là lựa chọn của agent, đang chờ PIC xác nhận.

Về nhánh Esc: tại revision này registry không có lệnh nào khớp kiểu huỷ cắt (id chứa
`escape`, `cancelcut`, `clearclipboard`, hoặc có tiền tố `edit.` và chứa `cancel`), và
`docs/keyboard-shortcuts.md` cũng không có. Vì vậy kiểm thử huỷ chỉ khẳng định rằng cắt mà không
dán thì không đổi trang tính hay tên định nghĩa nào. Nếu bản sửa thêm lệnh huỷ cắt, kiểm thử sẽ
tự chạy lệnh đó và kiểm tra thêm.

## Kết quả trước khi cài đặt (revision `1a40dc95`)

`test result: FAILED. 0 passed; 10 failed; 0 ignored`. Cả 10 kiểm thử đều thất bại đúng vì lỗi
RT-EDIT-07:

| Kiểm thử | Kết quả | Lý do (trích thông báo) |
| --- | --- | --- |
| `scenario_cut_alone_leaves_a1_and_its_dependent_unchanged` | FAIL | Sau khi cắt, A1 = `Blank` thay vì 5 (cắt xoá nguồn ngay) |
| `scenario_paste_after_cut_moves_value_note_and_reference_in_one_undo_step` | FAIL | E5 không có ghi chú (`None`) |
| `scenario_cut_formula_block_moves_to_another_sheet_with_its_references` | FAIL | `edit.cut` trả `Unsupported { what: "cutting formula cells" }` |
| `scenario_cut_source_survives_when_cut_is_cancelled` | FAIL | Cắt mà không dán vẫn làm thay đổi trang tính |
| `scenario_cut_source_survives_when_another_block_is_copied` | FAIL | A1 = `Blank` dù đã bỏ cắt bằng cách sao chép khối khác |
| `cut_changes_nothing_and_adds_no_undo_step` | FAIL | Số bước hoàn tác tăng từ 3 lên 4 khi cắt |
| `second_paste_after_move_pastes_a_copy_without_clearing_again` | FAIL | Sau lần dán đầu, C1 vẫn là `A1*10`, không phải `E5*10` |
| `paste_special_with_a_cut_block_is_refused_and_changes_nothing` | FAIL | `edit.pasteSpecial` trả `Done` thay vì bị từ chối |
| `defined_name_referring_to_the_cut_source_follows_the_move` | FAIL | Tên `Gia` vẫn trỏ `Trang 1!A1:A1`, không phải E5 |
| `comment_thread_moves_with_the_cut_cell` | FAIL | E5 không có luồng bình luận (`None`) |

Nhật ký đầy đủ nằm ở thư mục tạm của phiên agent và không được lưu vào kho.

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine`: đã chạy. `git status` sau đó chỉ cho thấy file kiểm thử mới.
- `cargo clippy -p vietcell-engine --tests -- -D warnings`: đạt (rc = 0) tại revision `1a40dc95`
  khi đã có file kiểm thử.
- Biên dịch kiểm thử: đạt. Thất bại chỉ xảy ra lúc chạy, ở các assertion nêu trên.

## Lưu ý cho người duyệt và người cài đặt

- **Người cài đặt không được sửa, bỏ qua (`#[ignore]`), vô hiệu hoá hay xoá các kiểm thử
  này.** Nếu thấy một kiểm thử sai so với spec đã duyệt, hãy báo người duyệt. Không tự sửa.
- Hai kiểm thử cũ trong `crates/engine/tests/clipboard.rs` mô tả hành vi trái với delta:
  `cut_clears_only_after_copy_succeeds_and_undo_restores_source` (cắt xoá nguồn ngay, hoàn tác
  việc cắt) và `formula_copy_preserves_formula_and_cut_preserves_the_source` (cắt ô công thức
  bị từ chối). Chúng không thuộc bộ kiểm thử này. Khi cài đặt đúng spec, hai kiểm thử đó sẽ
  thất bại. Việc điều chỉnh chúng cần người duyệt xác nhận và phải ghi lại.
- Kiểm thử `pasteSpecial` dựa trên lựa chọn đang chờ PIC xác nhận. Nếu PIC chọn khác thì kiểm
  thử này phải được cập nhật qua spec, không phải qua mã.
