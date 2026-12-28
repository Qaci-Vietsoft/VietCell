# Kiểm thử kịch bản trước cài đặt — `fix-sheet-protection-enforcement`

> **Kết quả trước cài đặt, tạm thời.** Đây là bằng chứng do tác nhân kiểm thử độc lập ghi lại
> trước khi có mã sửa lỗi. Chưa phải QA được chấp nhận: cần người duyệt xem lại, và phải chạy lại
> trên bản đã cài đặt (xác minh sau cài đặt) trước khi dùng làm bằng chứng nghiệm thu.

## Đầu vào

- Chỉ dùng: `proposal.md`, delta `specs/model/workbook-structure/spec.md` của change này, spec
  chính `openspec/specs/model/workbook-structure/spec.md` và
  `openspec/specs/engine/editing-operations/spec.md` (scenario "Partial paste over protected
  cells").
- Không đọc `design.md`, `tasks.md`, lịch sử git hay nhánh cài đặt. Có đọc các test tích hợp sẵn có
  (`crates/engine/tests/*.rs`) và khai báo lệnh trong registry (tên lệnh, tham số, thông báo
  `cell.set` hiện có) chỉ để biết cách điều khiển engine.
- Tệp test: `crates/engine/tests/protection_enforcement_scenarios.rs` (36 test).

## Lệnh đã chạy

Trên commit gốc `75168dc` (upstream/main), worktree
`plan/wt-fix-sheet-protection-enforcement`, rustc/cargo 1.100.1, Windows 11:

```powershell
$env:CARGO_TARGET_DIR = "C:/Users/VUHUY/Desktop/vietcell-app/target"
cargo test -p vietcell-engine --test protection_enforcement_scenarios
```

Kết quả: biên dịch được; `test result: FAILED. 4 passed; 32 failed; 0 ignored`.
Đỏ là đúng kỳ vọng: lỗi RT-EDIT-13/RT-EDIT-15 chưa được sửa.

Biên dịch test không có cảnh báo nào (đã đổi tên test từ `__` sang `_` để tránh `non_snake_case`;
không dùng `allow`). Đã thử `cargo clippy -p vietcell-engine --tests -- -D warnings` nhưng clippy
dừng ở lỗi có sẵn trong mã thư viện của crate engine trên gốc (`indexing may panic`, `items after
a test module`, `.fold`), trước khi tới tệp test này; vì vậy chưa có kết quả clippy riêng cho tệp
test. Tệp đã được định dạng bằng `rustfmt --edition 2024`.

## Bảng test → scenario → kết quả trên `75168dc`

Ký hiệu: 🔴 đỏ (thất bại), 🟢 xanh (đạt).

### Requirement "Every cell write path honours sheet protection"

Fixture chung cho scenario 1: sổ mới, A1 = 10 có định dạng số `0.0` (để "định dạng cũ" quan sát
được), mọi ô giữ mặc định khoá, `review.protectSheet` với tùy chọn mặc định. Mỗi test kiểm tra:
lệnh có kết quả `failed` (không phải hộp thoại), lý do vi-VN chứa "bảo vệ" và lý do nguồn tiếng
Anh chứa "protect" và hai bản khác nhau (tức đã dịch), A1 vẫn là 10 với `Style` cũ, số bước Undo
không đổi, toàn bộ `Workbook` không đổi.

| Test | Scenario / thao tác | Kết quả | Quan sát trên gốc |
|---|---|---|---|
| `every_write_path_refuses_a_locked_cell_cell_set_baseline` | Mốc so sánh: `cell.set` (hành vi hiện có) | 🟢 | "Ô đang được bảo vệ, không thể chỉnh sửa." |
| `every_write_path_refuses_a_locked_cell_replace` | replace (`edit.replace`, vùng A1:A3) | 🔴 | `done-with-text`, A2 bị thay |
| `every_write_path_refuses_a_locked_cell_replace_whole_sheet` | replace (cả trang) | 🔴 | như trên |
| `every_write_path_refuses_a_locked_cell_fill_down` | fill down (`edit.fill down` A1:A3) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_fill_down_ribbon` | fill down (`home.fillDown`, vùng chọn A1:A3) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_fill_up_into_a1` | fill (chiều lên, ghi vào A1) — bổ sung | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_fill_series` | fill series (10, 20 → A3:A4) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_clear_contents` | clear contents (`home.clear`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_clear_formats` | clear formats (`home.clearFormat`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_cut` | cut (`edit.cut`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_sort` | sort (`data.sort A:desc` A1:A3) | 🔴 | `done-with-warnings` |
| `every_write_path_refuses_a_locked_cell_merge` | merge (`home.mergeCells` A1:B1) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_merge_and_centre` | merge (`home.mergeCenter`) — bổ sung | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_text_to_columns` | text to columns (`data.textToColumns` A1:A2) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_bold` | bold (`home.bold`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_number_format` | number format (`home.numberFormat 0.00%`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_conditional_format` | conditional format (`home.conditionalFormat greaterThan`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_data_validation` | data validation (`data.validation integer`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_hyperlink` | hyperlink (`insert.hyperlink`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_note` | note (`insert.note`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_checkbox` | checkbox (`insert.checkbox`) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_table_creation` | table creation (`insert.table` A1:B2) | 🔴 | `done` |
| `every_write_path_refuses_a_locked_cell_format_as_table` | table creation (`home.formatAsTable`) — bổ sung | 🔴 | `done` |

Scenario "Mixed range is refused as a whole except for paste" — A1 khoá, A2 mở khoá
(`review.lockCell range=A2 locked=false`), trang được bảo vệ:

| Test | Thao tác trên A1:A2 | Kết quả | Quan sát trên gốc |
|---|---|---|---|
| `mixed_range_is_refused_as_a_whole_fill_down` | fill down (A1 = 10, A2 trống) | 🔴 | `done` |
| `mixed_range_is_refused_as_a_whole_fill_up` | fill up (A1 trống, A2 = 20) | 🔴 | `done` |
| `mixed_range_is_refused_as_a_whole_clear` | clear (A1 = 10, A2 = 20) | 🔴 | `done` |
| `mixed_range_is_refused_as_a_whole_bold` | format: bold | 🔴 | `done` |
| `mixed_range_is_refused_as_a_whole_number_format` | format: number format | 🔴 | `done` |
| `mixed_range_paste_still_writes_the_unlocked_part` | hồi quy "Partial paste over protected cells": dán `7\n8` từ A1 | 🔴 | `done`, A1 bị ghi thành 7 (dán chưa hề kiểm tra bảo vệ) |

Scenario "Protection option allows the matching action only":

| Test | Nội dung | Kết quả | Quan sát trên gốc |
|---|---|---|---|
| `protection_option_allows_the_matching_action_only` | `formatCells=true`: bold A1 thành công, rồi nhập 5 vào A1 bị từ chối | 🟢 | Đạt trên gốc vì bold chưa bị chặn và `cell.set` đã chặn; test giữ vai trò chống hồi quy sau khi sửa |
| `protection_option_allows_the_matching_action_only_clear_contents_still_refused` | `formatCells=true` không cho phép xoá nội dung | 🔴 | `done` |

Scenario "Automation write paths are checked too":

| Test | Nội dung | Kết quả | Quan sát trên gốc |
|---|---|---|---|
| `automation_write_paths_are_checked_too` | 18 lệnh ghi ô gửi qua tham số dạng văn bản `tên=giá trị` (`ParamValues::from_text` theo schema đã khai báo, giống `vietcell-cli run`/script/MCP) rồi `Session::execute`; so với cùng lệnh gửi theo kiểu giao diện (tham số có kiểu) | 🔴 | 17/18 không thất bại; chỉ `cell.set` đạt |

### Requirement "Workbook protection needs its password to turn off"

| Test | Scenario | Kết quả | Quan sát trên gốc |
|---|---|---|---|
| `workbook_password_wrong_password_keeps_the_workbook_protected` | Wrong or empty password — sai mật khẩu | 🔴 | `review.protectWorkbook on=false password=sai` trả `done` |
| `workbook_password_empty_password_keeps_the_workbook_protected` | Wrong or empty password — `password=` rỗng và bỏ hẳn tham số | 🔴 | trả `done` |
| `workbook_password_correct_password_turns_protection_off` | Correct password turns workbook protection off | 🟢 | Đạt vì gốc bỏ qua mật khẩu; vẫn cần sau khi sửa |
| `workbook_password_protection_without_password_turns_off_freely` | Protection without a password turns off freely | 🟢 | Đạt; vẫn cần sau khi sửa |

## Điểm mơ hồ của spec và cách test xử lý

1. **Nội dung lý do bảo vệ.** Spec chỉ nói "the protection reason in the interface language".
   Test khẳng định điều yếu nhất: bản vi-VN chứa "bảo vệ", bản nguồn tiếng Anh chứa "protect",
   hai bản khác nhau. Không ép đúng câu chữ; hai câu hiện có ("Ô đang được bảo vệ, không thể chỉnh
   sửa." / "Thao tác không được phép trên trang tính đã bảo vệ.") đều thoả.
2. **Lý do sai mật khẩu sổ tính.** Spec chỉ nói "a reason in the interface language". Test kiểm
   tra: có lý do, bản vi-VN khác bản tiếng Anh và có ký tự ngoài ASCII (dấu tiếng Việt). Không ép
   nhắc tới "mật khẩu".
3. **"Mật khẩu trống".** Test coi cả `password=` rỗng lẫn bỏ hẳn tham số là "empty"; cả hai phải
   thất bại.
4. **Replace với ô số.** `edit.replace` theo thiết kế bỏ qua ô chứa số ("Cells holding a number…
   were left alone"), nên thay "10" trong A1 không bao giờ ghi A1 (trên gốc trả `partial`, 0 ô).
   Test replace vì vậy nhắm vùng gồm A1 và một ô văn bản khoá A2 ("mười") mà replace sẽ ghi.
   Không khẳng định gì về replace chỉ nhắm vào ô số.
5. **Fill down vùng lẫn A1:A2.** Spec: "fill … targets A1:A2 → the command fails and neither A1
   nor A2 changes". Khi fill xuống từ A1, ô duy nhất bị ghi là A2 (đã mở khoá). Test đọc spec
   theo nghĩa đen (cả vùng bị từ chối). Cần người duyệt xác nhận cách hiểu này; nếu chỉ tính ô
   đích thì test `mixed_range_is_refused_as_a_whole_fill_down` phải được duyệt lại (không do bên
   cài đặt tự sửa).
6. **Lý do trong scenario vùng lẫn.** Scenario chỉ nói "fails"; test còn kiểm tra lý do là lý do
   bảo vệ (requirement nói "the same sheet-protection check"), để lệnh thất bại vì lý do khác
   (ví dụ "Khối này không có gì để điền theo") không thể lọt qua. Bản nháp đầu của test fill vùng
   lẫn từng "xanh" sai vì đúng lỗi này và đã được sửa fixture.
7. **"Không ghi gì".** Ngoài A1 (giá trị + `Style`) và số bước Undo, test so sánh toàn bộ
   `Workbook` trước/sau (theo proposal: "thất bại, không ghi gì"), nên quy tắc định dạng có điều
   kiện, ràng buộc, liên kết, ghi chú, bảng, vùng gộp cũng được kiểm.
8. **Cut.** Spec yêu cầu chính lệnh cut thất bại; test không chấp nhận phương án cho cut thành
   công rồi chỉ chặn ở bước dán.
9. **Hồi quy dán một phần.** Spec "naming the cells that were not written": test kiểm tra kết quả
   `partial` và văn bản vi-VN chứa "A1". Trên gốc test này đỏ vì dán chưa kiểm tra bảo vệ, dù
   scenario đã có trong spec chính.

## Phần chưa kiểm thử được và lý do

- **Tệp nhị phân `vietcell-cli` và cổng MCP** không chạy được từ test của crate engine (không có
  phụ thuộc), và quy tắc của vai trò này không cho thêm test ở `apps/vietcell-cli/tests` hay sửa
  Cargo manifest. Scenario automation được kiểm ở đường truyền tham số văn bản → `Session::execute`,
  chính là ranh giới chung mà CLI/MCP gọi. Nên bổ sung một test CLI đầu-cuối (ví dụ
  `vietcell-cli script` với `review.protectSheet` rồi `home.bold`) ở change/vòng kiểm thử sau.
- **Giao diện (UI) thật**: không chạy; "through the interface" được mô phỏng bằng tham số có kiểu
  qua cùng `Session::execute`.
- **Tùy chọn bảo vệ khác** (`formatRows`, `formatColumns`, `sort`, `autofilter`, `insertRows`…):
  delta chỉ có scenario cho `formatCells`; không viết thêm test cho các tùy chọn khác.
- **Lưu băm mật khẩu sổ tính**: proposal nói lưu dạng băm, nhưng delta không có observable; không
  kiểm tra cách lưu.
- `cell.toggleCheckbox` và dán đặc biệt (`edit.pasteSpecial`) không nằm trong danh sách của
  scenario nên không có test riêng.
