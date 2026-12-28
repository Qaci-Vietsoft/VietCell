# Test scenario trước khi cài đặt: fix-find-diacritic-default (RT-EDIT-04)

- Ngày: 2026-12-29
- Người lập: agent kiểm thử độc lập (phiên tách khỏi agent cài đặt)
- Tình trạng: **bằng chứng tạm thời do agent lập, chưa có người xem xét**. Không phải QA được
  chấp nhận, không thay cho phê duyệt G1, xem xét QA của người hay phê duyệt PR.

## Đầu vào

| Mục | Giá trị |
| --- | --- |
| Worktree | `plan/wt-fix-find-diacritic-default`, nhánh `fix-find-diacritic-default` |
| HEAD lúc viết test | `27e3f3dcffcc0cbf8ab603c2201b3c17ccd65228` |
| `proposal.md` (sha256) | `65f18bd8fc9ed4fb14f1f32256fc43904bc77fed4148eea80ad373037d56819e` |
| `specs/localization/text-services/spec.md` (delta, sha256) | `a7f0949ac4d5a0131789eafe45beac7c771b87723161a5a36b6e6bbd9b0e55e3` |

Lưu ý: chưa có bản ghi phê duyệt G1 của người trong các tệp đã đọc; test viết từ proposal/delta
hiện có ở HEAD trên. Nếu proposal hoặc delta đổi (sha256 khác), test cần được agent kiểm thử rà lại.

## Đã đọc / không đọc

Đã đọc:

- `openspec/changes/fix-find-diacritic-default/proposal.md` và delta spec nói trên.
- Spec gốc `openspec/specs/localization/text-services/spec.md`.
- Test có sẵn để học harness: `crates/engine/tests/find_replace.rs`, `home.rs` (test
  `edit.find`), `qa_localization.rs` (test `edit.find`), `qa_common/mod.rs` (`data.setLocale`),
  đầu tệp `qa_differential.rs` (cú pháp VLOOKUP/MATCH); `crates/ui/tests/it/editing_tools.rs`,
  `it/home.rs`, `it/main.rs`, `it/support/mod.rs`, đầu `crates/ui/tests/checkbox_dropdown_scenarios.rs`
  (chỉ để xét có harness hộp thoại tìm hay không).
- Chữ ký công khai, tra bằng grep, không đọc thân hàm: `ParamSpec` (`cmd/spec.rs`), `Outcome`,
  `CommandOutcome` (`cmd/outcome.rs`), `AppliedDefault`, `ParamValues::from_text`
  (`cmd/params.rs`), `Session::execute`, `Session::registry`.
- `docs/commands.md` (grep: không ghi giá trị mặc định của `ignoreAccents`).
- `qa/retest-2026-12-21/chinh-sua.md` (mục EDIT-04, S08–S10), `README.md`,
  `repro/chinh-sua/repro-EDIT-04.txt`.

Không đọc: `design.md`, `tasks.md`, thân mã nguồn trong `crates/*/src`, lịch sử git của sản phẩm.
Một lệnh grep tìm `edit.find` có liệt kê tên tệp trong `crates/ui/src` và `crates/engine/src`,
nhưng không mở nội dung các tệp đó.

## Tệp test

- `crates/engine/tests/find_diacritic_default_scenarios.rs`
- sha256 (sau `cargo fmt`): `55197cd8dba199a0532f9215e829934547f581b7862607b84ffe87ff5528dc5d`
- `#![cfg(test)]`, không `#[ignore]`, không `#[allow]`. Mọi lệnh chạy qua `Session::execute`.
- Dữ liệu chung: A1 `Má`, A2 `Mà`, A3 `Ma`; truy vấn đúng `Ma` (cùng chữ hoa/thường với A3).
- Lệnh gọi "không nêu tuỳ chọn" dựng tham số bằng `ParamValues::from_text` theo schema của lệnh,
  đúng đường mà dòng lệnh, kịch bản và cổng tự động hoá dùng.

## Ánh xạ scenario → test

| Scenario (delta, requirement "Diacritic-insensitive matching is opt-in") | Test |
| --- | --- |
| Default matching distinguishes words (`edit.findAll`) | `find_all_with_the_default_setting_does_not_match_the_diacritic_words` |
| Default matching distinguishes words (`edit.find`, 4 lần tìm chỉ dừng ở A3) | `find_with_the_default_setting_only_lands_on_the_undiacritic_word` |
| Opt-in matching finds both (`edit.findAll`, `edit.find` với `ignoreAccents=true`) | `opting_in_finds_the_word_with_and_without_diacritics` |
| Opt-in matching finds both (Thay thế khi bật: 3 ô đổi, hoàn tác 1 bước) | `opting_in_replace_changes_every_spelling_and_undoes_in_one_step` |
| Formula lookups are unaffected by the interface option (MATCH, VLOOKUP sau lượt tìm bật bỏ dấu; lượt tìm sau không nêu tuỳ chọn vẫn phân biệt dấu) | `lookups_stay_diacritic_sensitive_after_an_opt_in_find` |
| Replace leaves words with other diacritics alone by default | `replace_with_the_default_setting_changes_only_the_exact_word` |
| A command call that omits the option is diacritic-sensitive (`edit.findAll`) | `find_all_call_omitting_the_option_matches_as_if_it_were_off` |
| A command call that omits the option is diacritic-sensitive (`edit.find`) | `find_call_omitting_the_option_matches_as_if_it_were_off` |
| A command call that omits the option is diacritic-sensitive (`edit.replace`) | `replace_call_omitting_the_option_matches_as_if_it_were_off` |

Ba test "omits the option" so sánh từng phiên bỏ trống tuỳ chọn với phiên ghi rõ
`ignoreAccents=false`: kết quả, nội dung ô và dãy ô được chọn phải giống hệt. Chúng còn kiểm tra
rằng `CommandOutcome.defaults` không báo đã áp dụng `ignoreAccents = true`; test không bắt buộc
default phải được báo ra là `false`, để không ép một cách cài đặt cụ thể.

### Chưa phủ

- **Giao diện** (hộp thoại Tìm tất cả / Thay thế mở ra với ô "Bỏ qua dấu tiếng Việt" chưa chọn;
  giao diện cho thấy tuỳ chọn đang bật): **chưa phủ**. Harness egui_kittest cho hộp thoại có sẵn
  trong binary `crates/ui/tests/it/` (`editing_tools.rs`), nhưng dùng lại nó cần sửa tệp ngoài hai
  tệp agent kiểm thử được phép tạo. Người xem xét cần bố trí test UI riêng (có thể là một tệp
  độc lập `crates/ui/tests/*_scenarios.rs` như `checkbox_dropdown_scenarios.rs`) nếu muốn phủ.
- Thanh Tìm (Ctrl+F) có hay không ô bật bỏ dấu: không kiểm tra.
- Gọi thật qua CLI/MCP: được đại diện bằng `ParamValues::from_text` + `Session::execute`, không
  chạy tiến trình CLI hay cổng MCP.

## Kết quả trước khi cài đặt (HEAD `27e3f3d`)

Lệnh (qua wrapper khoá):
`cb.sh <worktree> test -p vietcell-engine --test find_diacritic_default_scenarios`
→ `test result: FAILED. 2 passed; 7 failed; 0 ignored`, exit 101.

| Test | Kết quả | Lý do |
| --- | --- | --- |
| `find_all_with_the_default_setting_does_not_match_the_diacritic_words` | FAIL (mong đợi) | trả `3 A1 A2 A3`: Má khớp khi để mặc định |
| `find_with_the_default_setting_only_lands_on_the_undiacritic_word` | FAIL (mong đợi) | lần tìm đầu dừng ở A2 (`Mà`) |
| `replace_with_the_default_setting_changes_only_the_exact_word` | FAIL (mong đợi) | trả `"3"` thay vì `"1"`; `defaults` báo `ignoreAccents = Logical(true)` |
| `find_all_call_omitting_the_option_matches_as_if_it_were_off` | FAIL (mong đợi) | `defaults` báo `ignoreAccents = Logical(true)`; kết quả `3 A1 A2 A3` |
| `find_call_omitting_the_option_matches_as_if_it_were_off` | FAIL (mong đợi) | `defaults` báo `ignoreAccents = Logical(true)` |
| `replace_call_omitting_the_option_matches_as_if_it_were_off` | FAIL (mong đợi) | `defaults` báo `ignoreAccents = Logical(true)`; kết quả `"3"` |
| `lookups_stay_diacritic_sensitive_after_an_opt_in_find` | FAIL (mong đợi, chỉ ở bước cuối) | MATCH = 3 và VLOOKUP = 30 **đạt** (tra cứu vốn phân biệt dấu); khẳng định cuối (lượt `edit.findAll` không nêu tuỳ chọn chỉ ra A3) hỏng vì mặc định hiện là bỏ dấu, tức chính lỗi RT-EDIT-04 |
| `opting_in_finds_the_word_with_and_without_diacritics` | PASS | khi bật, tìm được cả ba cách viết |
| `opting_in_replace_changes_every_spelling_and_undoes_in_one_step` | PASS | khi bật, thay cả ba ô và hoàn tác 1 bước |

Mọi test hỏng đều hỏng vì mặc định `ignoreAccents = true`, khớp với mô tả lỗi; không test nào
hỏng vì lỗi biên dịch hay harness.

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine`: đã chạy, tệp test đã được định dạng trước khi tính sha256.
- `cb.sh <worktree> clippy -p vietcell-engine --tests -- -D warnings`: xem mục bổ sung bên dưới.

## Ràng buộc với agent cài đặt

Agent cài đặt **không được sửa, bỏ qua (`#[ignore]`), tắt, xoá hay đổi tên** các test trong
`crates/engine/tests/find_diacritic_default_scenarios.rs`, và không được thêm `#[allow]` hay điều
kiện biên dịch làm chúng không chạy. Sau khi cài đặt, tệp phải còn đúng sha256 ở trên; agent kiểm
thử độc lập sẽ chạy lại trên bản build đã cài đặt.

## Ghi chú cho người xem xét

Các test có sẵn sau đây đang mã hoá mặc định cũ (bỏ dấu) và nhiều khả năng sẽ hỏng khi sửa lỗi;
agent cài đặt sẽ phải cập nhật chúng. Người xem xét cần kiểm tra việc cập nhật là chính đáng
(thêm `ignoreAccents=true` hoặc đổi kỳ vọng theo spec), không phải làm yếu test:

- `crates/engine/tests/home.rs::find_wraps_in_row_order_preserves_history_and_can_distinguish_accents`
  (tìm `nguyen` mặc định mong đến `Nguyễn`).
- `crates/ui/tests/it/editing_tools.rs::reaches_edit_find_all` (mong `2 A1 A2` cho `ha noi`).
- `crates/ui/tests/it/editing_tools.rs::reaches_edit_replace` (mong `Hà Nội` bị thay khi mặc định).
- `crates/ui/tests/it/home.rs::reaches_edit_find` (tìm `nguyen` trên `Nguyễn Thị Tú`).
- `crates/engine/tests/find_replace.rs::replacing_two_hundred_cells_undoes_in_one_step` không phụ
  thuộc mặc định (truy vấn và ô cùng dạng `Ha Noi`), nêu ra để người xem xét khỏi nhầm.
