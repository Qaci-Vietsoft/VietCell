# Bằng chứng: scenario test viết trước khi cài đặt (RT-CALC-04)

- Ngày: 2026-12-28 (phiên làm việc qua nửa đêm: lần chạy fmt/clippy/test cuối cùng, có kết quả ghi
  dưới đây, được quan sát vào 2026-12-29)
- Change: `fix-defined-names-on-row-column-edit`
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt)
- Trạng thái: **bằng chứng tạm thời của agent (provisional), chưa phải QA được chấp nhận.** Được ghi
  trước G1; chưa có người review. Không thay cho phê duyệt G1, báo cáo QA sau cài đặt hay review của
  người.
- Revision lúc viết: `f86dc4e01a5d768c7426aca97c214f4ad57d202e` (nhánh
  `fix-defined-names-on-row-column-edit`, code chưa sửa)

## Đầu vào spec (duy nhất)

| Tệp | sha256 |
| --- | --- |
| `openspec/changes/fix-defined-names-on-row-column-edit/proposal.md` | `399816f0ebd31e31d4f80b73b07a42b16f5cede0d5eb87e3eb96b5d5cc4cacb1` |
| `openspec/changes/fix-defined-names-on-row-column-edit/specs/calc/reference-adjustment/spec.md` | `17b570181ef6aafefdd9b454f647e6672098db140d7b3f524ab5ed047e8f5be9` |

**Không đọc** `design.md`, `tasks.md`, lịch sử git của code sản phẩm hay phần cài đặt lệnh hàng/cột.

## Những gì đã đọc để biết cách điều khiển phiên

- Test có sẵn trong `crates/engine/tests/`: `formulas.rs` (helper `define`, `cell.set`,
  `selection.set`, `history.undo`), `row_col_insert_delete.rs` (tham số `at`/`count` của
  `row.insert`/`row.delete`/`column.insert`/`column.delete`), `goto_scenarios.rs` (định nghĩa có
  dấu `=` và tên trang có dấu cách), `qa_roundtrip.rs` (`sheet.add`, `sheet.activate`), danh sách
  các test đọc `Outcome::DoneWithText`.
- `crates/engine/src/cmd/names.rs`: phần đăng ký `ParamSpec` của `formula.defineName` /
  `formula.deleteName`, hàm `scope` (tham số `scope` là tên trang, rỗng = sổ tính), đầu hàm
  `define` (cần vùng chọn).
- `crates/engine/src/cmd/auditing.rs`: dòng đăng ký `formulas.listNames` và thân hàm `list_names`
  (định dạng dòng `Tên [phạm vi]: =định nghĩa`).
- `crates/model/src/workbook.rs`: struct công khai `DefinedName` (`name`, `scope`, `formula`, …),
  trường `Workbook::names`, các hàm công khai `sheets`, `sheet`, `sheet_named`; `Sheet::id`,
  `Sheet::name`; enum `Value` trong `crates/core/src/value.rs`.
- `crates/engine/src/cmd/row_col_ops.rs`: chỉ grep các dòng `ParamSpec::` và dòng đăng ký
  `"row.insert"`; không đọc `rewrite_formulas` hay logic khác.
- `crates/engine/src/cmd/outcome.rs`: hàm `done_with_text` (biến thể `Outcome::DoneWithText`).
- `crates/model/src/lib.rs`: danh sách module công khai (để import `sheet::SheetId`).
- `crates/model/src/sheet/mod.rs`: grep `pub fn id` / `pub fn name`.
- `crates/engine/src/session/execute.rs`: một kết quả grep chứa `"row.insert"` (không đọc thêm).

## Tệp test

- `crates/engine/tests/name_adjustment_scenarios.rs` (421 dòng)
- sha256: `4ef457e4c64719fe4541f40d0994afa8fc6f5c7117081705ff5f2ab0c97b595e`

Cách so sánh định nghĩa: chuẩn hoá cả giá trị thực và giá trị mong đợi (bỏ khoảng trắng hai đầu,
bỏ `=` đầu, bỏ dấu nháy `'`, đổi sang chữ hoa), còn tên trang, ô, `:`, `!` và dấu neo `$` được so
khớp nghiêm ngặt. Ngay sau mỗi lần định nghĩa tên, test khẳng định định nghĩa đã lưu đúng như đầu
vào (điều kiện tiên quyết), nên mọi lỗi trên code chưa sửa phải nằm ở bước khẳng định sau lệnh
hàng/cột.

"Danh sách tên báo hỏng": định dạng hiện tại của `formulas.listNames` không có nhãn "hỏng" riêng,
nên test chấp nhận dòng của tên đó chứa `#REF!` **hoặc** chữ `hỏng`/`broken` (không phân biệt hoa
thường). Đồng thời dòng của tên còn tốt (`Qual`) không được chứa các dấu hiệu này.

## Ánh xạ scenario → test

| Scenario (delta) | Test | Nội dung kiểm |
| --- | --- | --- |
| Names follow row and column commands | `scenario_names_follow_row_and_column_commands` | Đúng chuỗi của delta: A1..A3 = 10/20/30, `Qual = 'Trang 1'!$A$1:$A$3`, `CotB = 'Trang 1'!$B$1` (phạm vi sổ tính), C1 `=SUM(Qual)` (= 60), `row.insert` tại 2, gõ 5 vào A2, `column.delete` B. Kỳ vọng: `Qual` là `'Trang 1'!$A$1:$A$4`; công thức `SUM(Qual)` đã chuyển sang **B1** và bằng **65**; `CotB` vẫn tồn tại, định nghĩa chứa `#REF!`, không còn là `$B$1`; `formulas.listNames` báo `CotB` hỏng, `Qual` không hỏng; một lần `history.undo` đưa `CotB` về `'Trang 1'!$B$1` (cùng bước hoàn tác), `Qual` vẫn `$A$1:$A$4`, C1 = 65. |
| Name definition is adjusted (bổ sung cho lệnh xoá hàng) | `row_delete_inside_a_named_range_shrinks_the_name` | `Vung = 'Trang 1'!$A$1:$A$5`, xoá hàng 3 → `$A$1:$A$4`; `SUM(Vung)` 31 → 27. |
| Name whose range is deleted becomes broken, not removed | `row_delete_of_every_named_row_leaves_a_broken_name` | `Mat = 'Trang 1'!$A$3`, xoá hàng 3 → tên còn, định nghĩa chứa `#REF!`, danh sách tên báo hỏng. |
| Names follow row and column commands (chèn cột) | `column_insert_before_a_named_range_shifts_the_name` | `Khoi = 'Trang 1'!$B$2:$C$3`, chèn cột tại B → `$C$2:$D$3`; `Trai = 'Trang 1'!$A$1:$A$3` (bên trái chỗ chèn) không đổi; `SUM(Khoi)` chuyển sang F1 và theo ô đã dịch (14). |
| Sheet-scoped names and other sheets | `scenario_sheet_scoped_names_and_other_sheets` | Thêm `Trang 2`, kích hoạt `Trang 1`, dấu mốc ở A3. Tên trỏ `Trang 1`: phạm vi sổ tính `$A$1:$A$5`, phạm vi `Trang 1` `$B$4`, phạm vi `Trang 2` `$C$4`. Tên chỉ trỏ `Trang 2`: phạm vi sổ tính `$A$1:$A$5`, phạm vi `Trang 2` `$B$4`, phạm vi `Trang 1` `$D$3:$D$6`. Chèn 2 hàng tại 3 trên `Trang 1` (dấu mốc sang A5) → ba tên đầu thành `$A$1:$A$7`, `$B$6`, `$C$6`; ba tên sau không đổi. Một lần `history.undo` → dấu mốc về A3 và toàn bộ danh sách tên bằng ảnh chụp trước khi chèn (cùng số tên; so theo tên không phân biệt hoa thường, phạm vi và định nghĩa đã chuẩn hoá, không phụ thuộc thứ tự lưu). |

Không kiểm trường hợp chèn đúng tại hàng/cột đầu của vùng (spec không quy định vùng giãn hay dịch).

## Kết quả trên code chưa sửa

Lệnh: `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy cargo test -p vietcell-engine --test name_adjustment_scenarios`

Kết quả: `0 passed; 5 failed` — đúng như mong đợi (lỗi RT-CALC-04 chưa được sửa). Cả 5 test đều
qua phần chuẩn bị (định nghĩa tên, điều kiện tiên quyết) và hỏng ở khẳng định đầu tiên sau lệnh
hàng/cột:

| Test | Mong đợi | Quan sát |
| --- | --- | --- |
| `scenario_names_follow_row_and_column_commands` | `Qual` = `'Trang 1'!$A$1:$A$4` | `Qual` vẫn là `'Trang 1'!$A$1:$A$3` (các khẳng định sau — B1 = 65, `CotB` có `#REF!`, danh sách tên, hoàn tác — chưa được chạy tới) |
| `row_delete_inside_a_named_range_shrinks_the_name` | `Vung` = `'Trang 1'!$A$1:$A$4` | `Vung` vẫn là `'Trang 1'!$A$1:$A$5` |
| `row_delete_of_every_named_row_leaves_a_broken_name` | `Mat` chứa `#REF!` | `Mat` vẫn là `'Trang 1'!$A$3` |
| `column_insert_before_a_named_range_shifts_the_name` | `Khoi` = `'Trang 1'!$C$2:$D$3` | `Khoi` vẫn là `'Trang 1'!$B$2:$C$3` |
| `scenario_sheet_scoped_names_and_other_sheets` | `SoTinh_T1` = `'Trang 1'!$A$1:$A$7` | `SoTinh_T1` vẫn là `'Trang 1'!$A$1:$A$5` (dấu mốc đã sang A5, tức lệnh chèn có chạy trên `Trang 1`) |

Ghi chú: lần chạy đầu, scenario trang dùng các tên `WbT1`, `T1T1`, … và hỏng ở bước chuẩn bị vì
chúng là địa chỉ ô hợp lệ (`formula.defineName` từ chối đúng). Đã đổi sang `SoTinh_T1`,
`Trang1_T1`, …. Sau đó phép so sánh sau hoàn tác được nới cho đúng yêu cầu "khoan dung về định
dạng" (so định nghĩa đã chuẩn hoá, không theo thứ tự lưu) — không đổi điểm hỏng. Kết quả trên là của
bản cuối (sha256 ở trên).

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine` (và `--check` trên bản cuối: sạch): `git status --short` sau đó chỉ có tệp test mới (không
  đụng tệp khác).
- `CARGO_TARGET_DIR=… cargo clippy -p vietcell-engine --tests -- -D warnings`: không cảnh báo.
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`.

## Ràng buộc với agent cài đặt

Agent cài đặt **không được sửa, xoá, bỏ qua (`#[ignore]`) hay vô hiệu hoá** các test trong
`crates/engine/tests/name_adjustment_scenarios.rs`. Nếu thấy test sai so với spec đã duyệt, phải báo
lại để người/agent kiểm thử độc lập xem xét. Khi xác minh sau cài đặt, agent kiểm thử sẽ đối chiếu
sha256 `4ef457e4c64719fe4541f40d0994afa8fc6f5c7117081705ff5f2ab0c97b595e`.
