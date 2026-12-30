# Bằng chứng: kiểm thử kịch bản viết trước khi cài đặt (QA-A-01)

- Ngày: 2026-12-29
- Change: `fix-xlsx-array-constant-formulas`
- Người viết: agent kiểm thử độc lập (không tham gia thiết kế hay cài đặt)
- Trạng thái: **tạm thời (provisional)**. Đây là bằng chứng do agent tạo, **chưa có người duyệt**,
  nên chưa phải QA đã chấp nhận.

## Đầu vào được dùng

| Tài liệu | sha256 |
| --- | --- |
| `openspec/changes/fix-xlsx-array-constant-formulas/proposal.md` | `3c7b97f2729e266a887c9f77812d93535ad51d18c6005382a7362ef578e4fab7` |
| `openspec/changes/fix-xlsx-array-constant-formulas/specs/io/spreadsheet-package/spec.md` | `05c62fc6f9de35380c09fff5422a64adebade5af60773cac3f23786016fe3455` |

Revision được kiểm thử: `7b4778fb09c3cc2d5be1449222a9790e1d07a7aa`, nhánh
`fix-xlsx-array-constant-formulas`. Bản sửa chưa có trong revision này.

Đã đọc thêm:
- Các kiểm thử tích hợp sẵn có trong `crates/engine/tests/`, chỉ để học cách dùng harness:
  `support/mod.rs`, `files.rs`, `formulas.rs`, `time_only_display_scenarios.rs`,
  `locale_command.rs`, và các hàm trợ giúp đọc công thức trong `fill.rs` và
  `row_col_scenarios.rs`.
- Chữ ký công khai: `vietcell_io` (`FileCell`, `spreadsheet::read`, module `package`) và
  `vietcell_model::cells::CellContent`.
- `Cargo.toml` của workspace, của `crates/engine` và của `crates/io` (để biết lint và phụ thuộc).

**Không** đọc `design.md`, `tasks.md`, mã nguồn sản phẩm ngoài chữ ký công khai, hay lịch sử git
của mã sản phẩm.

## File kiểm thử

- `crates/engine/tests/xlsx_array_constant_scenarios.rs`
- sha256: `1f1949e2023b592333499a4fb77a4c51e3e91662c471deb84b550c297b6e9c24`
- Chạy: `cargo test -p vietcell-engine --test xlsx_array_constant_scenarios`. Trong phiên này lệnh
  được chạy qua wrapper khoá dùng chung của máy.

Cách kiểm thử chạy:
1. Mọi bước đều đi qua lệnh đã đăng ký: `file.new`, `data.setLocale`, `cell.set`, `file.saveAs`,
   `file.open` và `formula.recalculate`.
2. Công thức được gõ dưới en-US, nên văn bản gõ vào giống hệt văn bản trong spec. Riêng một kiểm
   thử gõ dưới vi-VN đúng như bản tái hiện QA-A-01.
3. **Điều kiện trước khi lưu:** kiểm thử khẳng định ô đang giữ công thức chuẩn (`{1,2,3}`,
   `{1,2,3}*{4;5}`, `SUM({1,2})+{3}`) và đúng kết quả. Vì vậy nếu có lỗi về sau thì lỗi chỉ có thể
   đến từ bước lưu hoặc mở lại.
4. Lưu vào một thư mục tạm riêng trong `std::env::temp_dir()`. Thư mục bị xoá khi kiểm thử kết
   thúc.
5. Đọc lại tệp đã lưu bằng `vietcell_io::spreadsheet::read`, rồi so văn bản công thức đã lưu của
   từng ô neo. Với hai công thức tràn, kiểm thử so cả vùng mảng (`A1:C1`, `A3:C4`).
6. Mở lại tệp trong một phiên mới và chạy `formula.recalculate`. Bước tính lại cần thiết: giá trị
   cache trong tệp có thể còn đúng dù công thức đã hỏng. Sau đó kiểm thử khẳng định:
   - ô neo giữ đúng công thức cũ;
   - mọi ô trong khối A1:D7 (gồm cả các ô tràn) giữ đúng nội dung và kết quả như trước khi lưu.

### Giới hạn

Spec yêu cầu "the saved sheet stores each formula text with its braces intact". `crates/engine`
không có phụ thuộc `zip`, và agent kiểm thử không được sửa file nào ngoài kiểm thử và bằng chứng.
Vì vậy văn bản công thức đã lưu được kiểm tra **qua trình đọc gói** (`vietcell_io::spreadsheet::read`
trên đúng các byte đã ghi), không phải bằng cách đọc thô XML của sheet.

Người duyệt muốn có bằng chứng ở mức byte có thể làm tay: lưu cùng workbook, giải nén
`xl/worksheets/sheet1.xml` và xem phần tử `<f>`. Đây là bước thủ công, chưa thực hiện. Kiểm thử
không giữ lại tệp vì tệp tạm bị dọn khi kiểm thử kết thúc.

## Ánh xạ scenario → kiểm thử

Scenario "A formula that starts or ends with an array constant round-trips", thuộc requirement
"Everything the model carries round-trips":

| Phần của scenario | Kiểm thử |
| --- | --- |
| `={1,2,3}` (tràn A1:C1) | `a_spilling_array_constant_round_trips_with_its_braces` |
| `={1,2,3}*{4;5}` (tràn A3:C4) | `a_formula_starting_and_ending_with_array_constants_round_trips` |
| `=SUM({1,2})+{3}` (kết quả 6) | `a_formula_ending_with_an_array_constant_round_trips` |
| Cả ba công thức trong một workbook, lưu và mở lại một lần (đúng như scenario viết) | `all_three_array_constant_formulas_round_trip_in_one_workbook` |
| Như trên nhưng gõ `={1\2\3}*{4;5}` dưới vi-VN, đúng bản tái hiện QA-A-01 trong proposal | `an_array_constant_formula_typed_under_vi_vn_round_trips` |
| Đối chứng: công thức thường `=SUM(A1:A2)` đi khứ hồi không đổi | `an_ordinary_formula_round_trips_unchanged` |

## Kết quả trước khi cài đặt (revision `7b4778fb`)

`test result: FAILED. 1 passed; 5 failed; 0 ignored`

| Kiểm thử | Kết quả | Lý do |
| --- | --- | --- |
| `a_spilling_array_constant_round_trips_with_its_braces` | FAIL (đúng kỳ vọng) | Tệp lưu `1,2,3` thay vì `{1,2,3}` (vùng mảng `A1:C1` vẫn đúng) |
| `a_formula_starting_and_ending_with_array_constants_round_trips` | FAIL (đúng kỳ vọng) | Tệp lưu `1,2,3}*{4;5` thay vì `{1,2,3}*{4;5}` |
| `a_formula_ending_with_an_array_constant_round_trips` | FAIL (đúng kỳ vọng) | Tệp lưu `SUM({1,2})+{3` thay vì `SUM({1,2})+{3}` |
| `all_three_array_constant_formulas_round_trip_in_one_workbook` | FAIL (đúng kỳ vọng) | Dừng ở ô đầu tiên: A1 lưu `1,2,3` |
| `an_array_constant_formula_typed_under_vi_vn_round_trips` | FAIL (đúng kỳ vọng) | Tệp lưu `1,2,3}*{4;5` |
| `an_ordinary_formula_round_trips_unchanged` | PASS | `SUM(A1:A2)` được lưu và mở lại không đổi |

Tất cả các điều kiện trước khi lưu đều qua. Mỗi kiểm thử hỏng đều hỏng ở lần khẳng định đầu tiên,
tức văn bản công thức đã lưu. Như vậy kiểm thử tái hiện đúng QA-A-01: mất một `{` ở đầu và một `}`
ở cuối công thức.

Các khẳng định về công thức và kết quả sau khi mở lại chưa được chạm tới trong lần chạy này, vì
kiểm thử đã dừng ở khẳng định trước đó. Chúng sẽ được kiểm chứng sau khi có bản sửa.

Ghi chú quan sát: tệp hiện tại ghi `SUM({1,2})+{3}` với vùng mảng `A6` (mảng 1×1). Spec không nói
gì về điều này nên kiểm thử không khẳng định vùng mảng cho ô đó.

## Kiểm tra công cụ

| Công cụ | Kết quả |
| --- | --- |
| `cargo fmt -p vietcell-engine --check` | sạch |
| `cargo clippy -p vietcell-engine --tests -- -D warnings` (qua wrapper khoá) | qua, không cảnh báo |
| Tìm `#[ignore]` và `#[allow]` trong file kiểm thử | không có |
| Thuộc tính đầu file | `#![cfg(test)]` |

## Ràng buộc với người cài đặt

Người hoặc agent cài đặt **không được sửa, bỏ qua (`#[ignore]`), tắt, xoá hay nới lỏng** các kiểm
thử trong `crates/engine/tests/xlsx_array_constant_scenarios.rs`. Khi kiểm chứng sau cài đặt,
người kiểm chứng sẽ so lại sha256 ở trên. Nếu một kiểm thử có vẻ sai so với spec, hãy báo cho
người duyệt spec; không tự ý chỉnh kiểm thử.
