# Bằng chứng: scenario test viết trước khi cài đặt — `fix-define-lambda-params-vi-vn`

- Ngày: 2026-12-28 (lượt chạy clippy cuối hoàn tất ngay sau nửa đêm, sang 2026-12-29).
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: **bằng chứng tạm (provisional) của agent**. Đây không phải QA đã được chấp nhận;
  chưa có duyệt G1 nào của người được ghi ở đây, và tài liệu này không thay thế việc người duyệt
  bằng chứng QA.
- Mã lỗi: RT-CALC-03. Commit gốc của worktree: `11e3c3d85981419a506faa772648efd6b9fbd5fb`.

## Đầu vào (chỉ spec)

| Tệp | sha256 |
| --- | --- |
| `openspec/changes/fix-define-lambda-params-vi-vn/proposal.md` | `e49d29949795e83d7fc39847c259caea96b06e967c593ce9118ab8e94a72135c` |
| `openspec/changes/fix-define-lambda-params-vi-vn/specs/model/defined-names-and-tables/spec.md` | `8628d09769b6a8a45258de9e096cf3ec10d3b4ab54ac24f4aad156f080b55ae6` |

## Những gì đã đọc

- Hai tệp đầu vào ở trên.
- Test có sẵn để học cách điều khiển phiên: `crates/engine/tests/locale_command.rs`,
  `crates/engine/tests/auditing_scenarios.rs` (helper `session`, `cell.set`, `data.setLocale`,
  đọc `cached_value`).
- Kiểu công khai `ParamSpec` trong `crates/engine/src/cmd/spec.rs` (chỉ định nghĩa struct).
- Metadata lệnh qua `vietcell-cli list --json` (bản build có sẵn trong
  `target/wt-clippy/debug`): `formulas.defineLambda` có tham số `name` (text, bắt buộc),
  `params` (text, tuỳ chọn), `body` (text, bắt buộc), `comment`, `replace`.
- **Không** đọc `design.md`, `tasks.md`, lịch sử git của mã sản phẩm, hay mã cài đặt lệnh lambda
  (`crates/engine/src/cmd/auditing.rs`). Chỉ liệt kê tên tệp trong thư mục change.

## Tệp test

- `crates/engine/tests/define_lambda_scenarios.rs`
- sha256 (byte trên đĩa, xuống dòng LF, không có CR):
  `74f303fe8348c072cf1ec07f22985a0a82809481b02e97c8844567cfc490790e`

Mỗi test mở phiên mới, đặt locale bằng `data.setLocale`, chạy `formulas.defineLambda`, khẳng
định lệnh hoàn tất (thông báo lỗi in ra kết quả thực tế), rồi nhập công thức gọi tên bằng
`cell.set` và so giá trị tính được. Mỗi test dùng phiên và tên riêng để một lần định nghĩa hỏng
không ảnh hưởng test khác. Không có `#[ignore]` hay `#[should_panic]`.

## Ánh xạ scenario → test

Scenario delta: *"A named lambda is defined from parameters and a body"* (requirement "A name
refers to a range, a constant or a formula").

| Điều kiện trong scenario | Test | Định nghĩa → công thức | Kỳ vọng |
| --- | --- | --- | --- |
| Ví dụ chuẩn vi-VN, ngăn bằng dấu danh sách của locale | `vi_vn_params_separated_by_semicolon` | `Cong`, `a;b`, `a+b*2` → `=Cong(1;2)` | 5 |
| Ngăn bằng dấu phẩy | `vi_vn_params_separated_by_comma` | `Cong`, `a,b`, `a+b*2` → `=Cong(1;2)` | 5 |
| Ngăn bằng khoảng trắng | `vi_vn_params_separated_by_space` | `Cong`, `a b`, `a+b*2` → `=Cong(1;2)` | 5 |
| Dấu danh sách + khoảng trắng (đề xuất: bỏ phần rỗng) | `vi_vn_params_separated_by_semicolon_and_space` | `Cong`, `a; b`, `a+b*2` → `=Cong(1;2)` | 5 |
| Giữ đúng thứ tự tham số | `vi_vn_three_params_keep_their_order` | `Tru3`, `a;b;c`, `a-b-c*10` → `=Tru3(100;20;3)` | 50 (mọi hoán vị khác cho giá trị khác) |
| Một tham số | `vi_vn_single_param` | `Nhan`, `x`, `x*2` → `=Nhan(21)` | 42 |
| Không tham số (bỏ trống `params`) | `vi_vn_no_param_omitted` | `Hai`, không có `params`, `1+1` → `=Hai()` | 2 |
| Không tham số (`params` là chuỗi rỗng) | `vi_vn_no_param_empty_text` | `Hai`, `""`, `1+1` → `=Hai()` | 2 |
| Thân hàm theo dạng công thức locale: hàm với dấu `;` (cả hai nhánh) | `vi_vn_body_uses_function_with_locale_separators` | `Duong`, `a`, `IF(a>0;a;0)` → `=Duong(4)`, `=Duong(-3)` | 4, 0 |
| Thân hàm dùng dấu thập phân phẩy | `vi_vn_body_uses_decimal_comma` | `NhanRuoi`, `a`, `a*1,5` → `=NhanRuoi(2)` | 3 |
| Hai tham số + thập phân phẩy | `vi_vn_two_params_and_decimal_comma_in_body` | `TrungBinhCong`, `a;b`, `(a+b)*0,5` → `=TrungBinhCong(3;4)` | 3,5 |
| Đối chứng en-US: dấu phẩy | `en_us_control_params_separated_by_comma` | `Cong`, `a,b`, `a+b*2` → `=Cong(1,2)` | 5 |
| Đối chứng en-US: một tham số | `en_us_control_single_param` | `Nhan`, `x`, `x*2` → `=Nhan(21)` | 42 |
| Đối chứng en-US: hàm + dấu chấm thập phân | `en_us_control_body_with_function_and_decimal_point` | `Duong`, `a`, `IF(a>0,a*1.5,0)` → `=Duong(2)`, `=Duong(-3)` | 3, 0 |
| en-US ngăn bằng khoảng trắng (**hành vi mới của delta, không phải đối chứng**) | `en_us_params_separated_by_space` | `Cong`, `a b`, `a+b*2` → `=Cong(1,2)` | 5 |

## Kết quả trên mã chưa sửa (commit `11e3c3d`)

Lệnh: `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy cargo test -p vietcell-engine --test define_lambda_scenarios`

Tổng: **5 đạt, 10 trượt** (`test result: FAILED. 5 passed; 10 failed`). Đúng như dự kiến: mọi ca
vi-VN có tham số đều trượt; các ca đối chứng en-US đều đạt.

| Test | Kết quả | Quan sát thực tế |
| --- | --- | --- |
| `vi_vn_params_separated_by_semicolon` | TRƯỢT | defineLambda thất bại: "Invalid formula at position 10" |
| `vi_vn_params_separated_by_comma` | TRƯỢT | "Invalid formula at position 8" |
| `vi_vn_params_separated_by_space` | TRƯỢT | "Invalid formula at position 10" |
| `vi_vn_params_separated_by_semicolon_and_space` | TRƯỢT | "Invalid formula at position 11" |
| `vi_vn_three_params_keep_their_order` | TRƯỢT | "Invalid formula at position 12" |
| `vi_vn_single_param` | TRƯỢT | "Invalid formula at position 8" (khớp mô tả RT-CALC-03) |
| `vi_vn_body_uses_function_with_locale_separators` | TRƯỢT | "Invalid formula at position 8" |
| `vi_vn_body_uses_decimal_comma` | TRƯỢT | "Invalid formula at position 8" |
| `vi_vn_two_params_and_decimal_comma_in_body` | TRƯỢT | "Invalid formula at position 10" |
| `vi_vn_no_param_omitted` | ĐẠT | — (ca không tham số đã chạy ở vi-VN) |
| `vi_vn_no_param_empty_text` | ĐẠT | — |
| `en_us_control_params_separated_by_comma` | ĐẠT | — |
| `en_us_control_single_param` | ĐẠT | — |
| `en_us_control_body_with_function_and_decimal_point` | ĐẠT | — |
| `en_us_params_separated_by_space` | TRƯỢT | Lệnh định nghĩa báo thành công, nhưng `=Cong(1,2)` cho `Error(WrongType)` thay vì 5 |

Thông báo đầy đủ ở vi-VN có dạng "Không thực hiện được: Invalid formula at position N"
(`Outcome::Failed`). Sau khi sửa, cả 15 test phải đạt mà không sửa tệp test.

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine` rồi `cargo fmt -p vietcell-engine --check`: sạch (exit 0); chỉ tệp
  test mới xuất hiện trong `git status`.
- `cargo clippy -p vietcell-engine --tests -- -D warnings`: exit 0, không cảnh báo.
- Toolchain: `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Đây là kiểm tra trước G1 của agent, ghi nhận là **tạm thời**, chưa phải QA được chấp nhận.

## Ràng buộc cho agent cài đặt

Agent cài đặt **không được** sửa, xoá, làm yếu, đánh `#[ignore]` hay vô hiệu hoá bất kỳ test nào
trong `crates/engine/tests/define_lambda_scenarios.rs`. Nếu cho rằng một test sai so với spec,
phải báo lại để người duyệt/agent kiểm thử độc lập quyết định. Việc xác minh bản đã build sau khi
cài đặt do phiên kiểm thử độc lập thực hiện, đối chiếu sha256 ở trên.
