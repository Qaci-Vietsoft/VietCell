# Scenario test độc lập trước khi cài đặt — fix-array-constant-display-separators (RT-CALC-06)

- Ngày: 2026-12-28
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: **bằng chứng tạm thời của agent (provisional)**, **chưa phải QA được chấp nhận**;
  cần người xem lại. Không thay cho phê duyệt G1 hay QA của người.
- Revision chạy thử: `54687cbde673411467d10e55ec0f6aa5f735e726` (nhánh
  `fix-array-constant-display-separators`, chưa có bản sửa; mã sản phẩm chưa đổi).
- Toolchain: `cargo 1.100.1`, `rustc 1.100.1`, `clippy 0.1.100`.
- `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy` (dùng chung).

## Đầu vào spec đã dùng

| Tệp | SHA-256 |
|---|---|
| `openspec/changes/fix-array-constant-display-separators/proposal.md` | `c512b8386c6899edb5c54773145c1f1e213aa49cdcbb8af11eed3b1839caa7fb` |
| `openspec/changes/fix-array-constant-display-separators/specs/calc/formula-syntax/spec.md` | `1d77b4342d020ee8cb129f1b1297402fdc16798c47597497a10a5a287f97931f` |
| `openspec/changes/fix-array-constant-display-separators/specs/calc/formula-printing/spec.md` | `35e6ce1fc5541cbbefa49b442da3188aaeb937e9411789fb66a86d791dd0ec99` |

## Những gì đã đọc / không đọc

Đã đọc, chỉ để biết cách điều khiển session:

- Test có sẵn: `crates/engine/tests/locale_command.rs`, `formulas.rs` (phần đầu, có
  `display_formula(&source, true)`), `qa_localization.rs` (QA-L10N-024), `auditing_scenarios.rs`
  (helper và scenario Show Formulas), `text_export.rs` (helper, test xuất CSV).
- `clippy.toml` (cho phép `unwrap` trong test).
- Kết quả `grep` tên hàm `display_formula` để biết các bề mặt gọi nó (thanh công thức/lưới/Show
  Formulas ở `crates/ui`, `cmd/auditing.rs`, `cmd/assist_formula.rs`, `cmd/file.rs`) — chỉ dòng gọi,
  không đọc thân hàm.
- Đoạn mã sản phẩm đã mở (không phải phần hiển thị/phân tích công thức):
  `crates/engine/src/cmd/file.rs` khoảng dòng 555–585 (một chỗ gọi `display_formula` trong xem
  trước khi nhập tệp văn bản) và 1200–1240 (đăng ký lệnh `file.exportCsv`);
  `crates/engine/src/cmd/auditing.rs` khoảng dòng 1495–1500 (tham số `formulas.showFormulas`) và
  1595–1640 (đăng ký lệnh).

Không đọc: `design.md`, `tasks.md`, lịch sử git của mã sản phẩm, thân hàm
`crates/engine/src/calculation.rs::display_formula`, hay mã phân tích công thức (gridcraft).

Bề mặt dùng để đọc "công thức hiển thị": hàm công khai
`vietcell_engine::calculation::display_formula(source: &str, vietnamese: bool) -> String` với
`vietnamese = true`, là hàm mà thanh công thức, lưới khi "Hiện công thức" và các test có sẵn đều
gọi. Test cố định chữ ký hiện có này. Không khẳng định trên văn bản đầu ra của lệnh
`formulas.showFormulas` hay `file.exportCsv` vì chưa xác nhận chúng xuất văn bản công thức (xuất CSV
ghi giá trị). Công thức lưu (dạng interchange) là `CellContent::Formula { source }` của ô, không
có `=` ở đầu. Mọi test đặt locale bằng lệnh `data.setLocale` = `vi-VN` và nhập bằng `cell.set`.

## Tệp test

- `crates/engine/tests/array_constant_display_scenarios.rs` (mới, 9 test, `#![cfg(test)]`,
  không `#[ignore]`, không thuộc tính `allow`).
- SHA-256 (sau `cargo fmt`):
  `2dde633ab75da79c5510b3bd6f3118d9b4ee7ca2070379ed5caf8c32d9f6a81a`

Kiểm tra vòng lặp (round trip) trong mỗi trường hợp: gõ văn bản vi-VN vào cột A (lưu S1, giá trị
V1), hiển thị D = `display_formula(S1, true)`, gõ D vào cột B (S2, V2). Yêu cầu: V1 bằng giá trị
mong đợi, S1 bằng dạng lưu mong đợi, D bằng đúng văn bản đã gõ, gõ lại D được chấp nhận, S2 = S1,
V2 = V1. Gõ lại không panic trong helper; lỗi được gom vào thông báo để ghi "quan sát".
Có trường hợp nhạy với hình dạng mảng (`COLUMNS`, `ROWS`, `INDEX`) vì `SUM` không phân biệt hàng
với cột.

## Ánh xạ scenario → test

| Scenario (delta) | Test | Nội dung |
|---|---|---|
| formula-syntax: Array constant separators under vi-VN | `scenario_array_constant_entry_under_vi_vn_columns_and_rows` | Gõ `=COLUMNS({1\2\3})` và `=ROWS({1;2;3})`: cả hai = 3; lưu `COLUMNS({1,2,3})` và `ROWS({1;2;3})`. |
| formula-printing: Array constants print in the vi-VN entry form | `scenario_stored_array_constants_display_in_vi_vn_entry_form` | Đưa thẳng chuỗi lưu vào bộ in: `COLUMNS({1,2,3})` → `=COLUMNS({1\2\3})`, `SUM({1,2;3,4})` → `=SUM({1\2;3\4})`, `ROWS({1;2;3})` → `=ROWS({1;2;3})`. |
| (cùng scenario, qua session) | `scenario_typed_array_formulas_display_as_typed_under_vi_vn` | Gõ `=COLUMNS({1\2\3})`, `=SUM({1\2;3\4})`, hiển thị lại phải đúng như đã gõ. |
| Array constants… "typing the displayed text back gives … same meaning" | `scenario_round_trip_shape_sensitive_arrays` | `=COLUMNS({1\2\3})` (3), `=ROWS({1;2;3})` (3), `=INDEX({1\2;3\4};2;1)` (3; nếu chuyển vị sẽ ra 2). |
| (round trip, mảng 2x2 trong SUM) | `scenario_round_trip_two_by_two_array_in_sum` | `=SUM({1\2;3\4})` (10, lưu `SUM({1,2;3,4})`). |
| (round trip, đối số hàm + mảng) | `scenario_round_trip_function_arguments_and_array` | `=SUM({1\2;3\4};5)` (15, lưu `SUM({1,2;3,4},5)`), `=SUMPRODUCT({1\2};{3\4})` (11). |
| (round trip, số thập phân trong mảng) | `scenario_round_trip_decimals_inside_array` | `=SUM({1,5\2,5})` (4, lưu `SUM({1.5,2.5})`), `=SUM({1,5\2};3,25)` (6,75, lưu `SUM({1.5,2},3.25)`). |
| formula-printing: Display dialect under vi-VN (hành vi giữ nguyên) | `scenario_function_arguments_and_decimals_outside_arrays_keep_vi_vn_display` | `=SUM(A1:A2;1,5)`, `=ROUND(2,5;0)`, `=IF(A1>2;"đúng";"sai")` hiển thị lại với `;` và dấu phẩy thập phân; `ROUND(1.255,2)` → `=ROUND(1,255;2)`. |
| formula-syntax: Semicolon-separated arguments / Comma decimal (hồi quy) | `scenario_round_trip_without_arrays_is_unchanged` | `=SUM(1,5;2,5;3)` (7), `=ROUND(1,255;2)` (1,26): round trip đầy đủ. |

Không phủ: scenario "Ambiguous separator is refused with guidance", "Interchange dialect for
saving" và "One formula, two surfaces, no drift" (không thuộc phạm vi được giao cho tệp này; delta
không đổi chúng).

## Kết quả trên mã chưa sửa (revision `54687cb`)

Lệnh: `cargo test -p vietcell-engine --test array_constant_display_scenarios`
Kết quả: **3 passed; 6 failed** (đúng như dự kiến: phần nhập và hành vi ngoài mảng đúng; hiển thị
và round trip của hằng mảng sai).

| Test | Kết quả | Mong đợi | Quan sát |
|---|---|---|---|
| `scenario_array_constant_entry_under_vi_vn_columns_and_rows` | PASS | 3 và 3; lưu `COLUMNS({1,2,3})`, `ROWS({1;2;3})` | Đúng như mong đợi. |
| `scenario_function_arguments_and_decimals_outside_arrays_keep_vi_vn_display` | PASS | `;` ngăn đối số, phẩy thập phân | Đúng như mong đợi. |
| `scenario_round_trip_without_arrays_is_unchanged` | PASS | Round trip giữ nguyên | Đúng như mong đợi. |
| `scenario_stored_array_constants_display_in_vi_vn_entry_form` | FAIL | `=COLUMNS({1\2\3})`, `=SUM({1\2;3\4})`, `=ROWS({1;2;3})` | `=COLUMNS({1;2;3})`, `=SUM({1;2\3;4})`, `=ROWS({1\2\3})` |
| `scenario_typed_array_formulas_display_as_typed_under_vi_vn` | FAIL | `=COLUMNS({1\2\3})`, `=SUM({1\2;3\4})` | `=COLUMNS({1;2;3})`, `=SUM({1;2\3;4})` |
| `scenario_round_trip_shape_sensitive_arrays` | FAIL | Hiển thị như đã gõ; gõ lại cùng công thức, cùng giá trị | `COLUMNS` hiển thị `{1;2;3}`, gõ lại lưu `COLUMNS({1;2;3})` = **1** (gốc 3); `ROWS` hiển thị `{1\2\3}`, gõ lại lưu `ROWS({1,2,3})` = **1** (gốc 3); `INDEX` hiển thị `=INDEX({1;2\3;4};2;1)`, gõ lại bị từ chối `Invalid formula at position 15`. |
| `scenario_round_trip_two_by_two_array_in_sum` | FAIL | Hiển thị `=SUM({1\2;3\4})` | Hiển thị `=SUM({1;2\3;4})`; gõ lại bị từ chối `Invalid formula at position 13`. |
| `scenario_round_trip_function_arguments_and_array` | FAIL | Hiển thị như đã gõ | `=SUM({1;2\3;4};5)` (gõ lại bị từ chối, position 13); `=SUMPRODUCT({1;2};{3;4})`, gõ lại lưu `SUMPRODUCT({1;2},{3;4})` thay vì `SUMPRODUCT({1,2},{3,4})`. |
| `scenario_round_trip_decimals_inside_array` | FAIL | Hiển thị như đã gõ | `=SUM({1,5;2,5})`, gõ lại lưu `SUM({1.5;2.5})` thay vì `SUM({1.5,2.5})`; `=SUM({1,5;2};3,25)`, gõ lại lưu `SUM({1.5;2},3.25)`. |

Trong mọi trường hợp, giá trị V1 và dạng lưu S1 khi gõ lần đầu đều đúng mong đợi; lỗi chỉ nằm ở
văn bản hiển thị và ở việc gõ lại văn bản đó (khớp mô tả RT-CALC-06 trong proposal).

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine --check` trước khi format: chỉ tệp test mới có khác biệt (một dòng
  tuple). Sau `cargo fmt -p vietcell-engine`: `--check` sạch; `git status` chỉ có tệp test mới (và
  tệp bằng chứng này).
- `cargo clippy -p vietcell-engine --tests -- -D warnings`: exit 0, không cảnh báo.
- Chạy lại test sau khi format: vẫn 3 passed; 6 failed như trên.

Các kiểm tra này là kiểm tra công cụ trước G1/trước khi cài đặt, chỉ có giá trị tạm thời.

## Ràng buộc cho agent cài đặt

Agent cài đặt **không được sửa, xóa, đổi tên, đánh dấu `#[ignore]` hay vô hiệu hóa** các test trong
`crates/engine/tests/array_constant_display_scenarios.rs`. Nếu chữ ký công khai
`display_formula(&str, bool)` phải đổi, việc cập nhật test do agent/phiên kiểm thử độc lập làm và
ghi lại SHA-256 mới. Sau khi cài đặt, phiên kiểm thử độc lập sẽ chạy lại các test này trên revision
đã build để xác minh; kết quả đó cũng cần người xem lại.
