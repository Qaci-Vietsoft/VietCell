# Scenario test độc lập trước khi cài đặt — fix-vietnamese-spelling-syllables (RT-EDIT-27)

- Ngày: 2026-12-29
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: **bằng chứng tạm thời của agent (provisional)**, **chưa phải QA được chấp nhận**;
  chưa có người xem lại. Không thay cho phê duyệt G1 hay QA của người.
- Revision chạy thử: `25aec6b8b1820cd9e1e418248e959c2b4ce02562` (nhánh
  `fix-vietnamese-spelling-syllables`, chỉ có commit đề xuất; mã sản phẩm chưa đổi).
- Toolchain: `cargo 1.100.1`, `rustc 1.100.1`.
- Build/chạy qua wrapper khoá `cb.sh` (thư mục target dùng chung `target/wt-impl`), không gọi cargo
  trực tiếp.
- Môi trường chạy test: `APPDATA` và `LOCALAPPDATA` trỏ vào thư mục tạm trống trong scratchpad,
  để từ điển người dùng thật (hướng dẫn §5.8 từng khuyên thêm Minh, nay, trời, đẹp) không che lỗi.
  Kết quả cho thấy cách cô lập có tác dụng: các từ đó vẫn bị báo.

## Đầu vào spec đã dùng

| Tệp | SHA-256 |
|---|---|
| `openspec/changes/fix-vietnamese-spelling-syllables/proposal.md` | `fead06fb591a1498f37f0a4b30b0d958fed1cc842af9f4011c29e44f106327b9` |
| `openspec/changes/fix-vietnamese-spelling-syllables/specs/localization/text-services/spec.md` | `78e27796967035bdb7f580f447051b06c170d3f60914597beefa70202c2f7edd` |

## Những gì đã đọc / không đọc

Đã đọc:

- `proposal.md` và delta spec ở trên.
- `crates/engine/tests/support/mod.rs` và `crates/engine/tests/spelling_a11y_scenarios.rs` (chỉ để
  biết cách điều khiển session; tệp mới không dùng `support`).
- `qa/retest-2026-12-21/chinh-sua.md` mục EDIT-27 (dạng báo cáo `Lỗi chính tả (4): A1: Minh (Mind, Sinh); …`).
- Hướng dẫn sử dụng §5.8 (dòng cảnh báo "Từ điển còn thiếu"), `clippy.toml`, mục lints của
  `Cargo.toml`.
- Chữ ký công khai trong `crates/engine/src/cmd/outcome.rs` (`CommandOutcome`, `FormattedOutcome`,
  enum `Outcome` và chú thích của nó).
- Kết quả `grep` một dòng cho tên biến môi trường (`APPDATA`, `LOCALAPPDATA`, `VIETCELL_*`) trong
  `crates/*/src`, để biết cách cô lập hồ sơ người dùng; không đọc thân hàm. Một lần định mở
  `cmd/collab_extra.rs` dòng 915–935 bị chặn quyền và **không** được đọc.
- Tham số lệnh lấy từ `vietcell-cli list --json` của một bản CLI có sẵn build từ `5150d3b` (không
  phải HEAD `25aec6b`). Bản CLI này cũng được chạy vài lệnh `review.spelling` (với APPDATA tạm)
  chỉ để biết giá trị `language` (`vi`, `en`; bỏ trống = chế độ kết hợp; `both` bị từ chối) và hai
  dạng văn bản kết quả. Đó **không** phải bằng chứng; kết quả dưới đây đều từ lần chạy cargo ở HEAD.

Không đọc: `design.md`, `tasks.md`, mã sản phẩm ngoài chữ ký công khai, lịch sử git của mã sản phẩm.

## Tệp test

- `crates/engine/tests/vietnamese_spelling_scenarios.rs` (mới, 14 test, `#![cfg(test)]`, không
  `#[ignore]`, không thuộc tính `allow`).
- SHA-256 (sau `rustfmt --edition 2024`, đúng tệp đã chạy):
  `9167159125a7057115321b58d541b879d634fdcba7905047b7c0271cbb819c32`

Cách quan sát: chạy `review.spelling` với `range` tường minh qua `Session::execute`, đọc văn bản
kết quả tiếng Việt. Bộ đọc kết quả chỉ nhận đúng hai dạng: `Không tìm thấy lỗi chính tả` (0 lỗi)
hoặc `Lỗi chính tả (N): Ô: từ (gợi ý…); …` (N phải bằng số mục, trừ khi danh sách bị cắt bằng `…`).
Mọi văn bản khác, hay kết quả thất bại, làm test hỏng, nên "không báo lỗi" không thể đạt nhờ sai
lệnh. Mỗi test quy tắc đặt một từ mỗi ô và gom mọi sai lệch trước khi assert.

Kiểm "gợi ý là âm tiết hợp lệ" theo hai cách: (1) một bộ kiểm tra độc lập trong test chỉ dùng điều
kiện cần (chữ cái tiếng Việt dựng sẵn, không f/j/w/z/chữ số; nhiều nhất một dấu thanh; phụ âm đầu
và âm cuối thuộc tập hợp lệ; dạng phụ âm–nguyên âm–phụ âm; quy tắc c/k/q, g/gh, ng/ngh; vần tắc
chỉ với sắc/nặng; không trùng năm từ sai), cố ý không có bảng vần đầy đủ để tránh từ chối nhầm;
(2) chính bộ kiểm tra chính tả ở `language=vi` phải không báo các gợi ý đó. Spec không đòi phải có
gợi ý, nên test không yêu cầu có gợi ý.

## Ánh xạ scenario → test

| Scenario / quy tắc | Test | Nội dung |
|---|---|---|
| Correct Vietnamese words and names are not reported | `scenario_correct_vietnamese_words_and_names_are_not_reported` | A1–A3 đúng như scenario, chế độ mặc định: 0 lỗi. |
| (cùng scenario, `language=vi`) | `scenario_correct_vietnamese_words_and_names_are_not_reported_in_vietnamese` | Như trên với `vi`. |
| Ill-formed syllables are reported with well-formed suggestions | `scenario_ill_formed_syllables_are_reported_with_well_formed_suggestions` | A1 "trơif nguyênx kao ngé hớc", `vi`: đúng năm từ, mỗi từ một lần, ô A1, không báo gì khác; mọi gợi ý qua bộ kiểm tra độc lập và không bị chính chức năng báo lại. |
| A stop-final syllable with a wrong tone is reported | `scenario_stop_final_syllable_with_wrong_tone_is_reported` | A1 "học", A2 "hòc", `vi`: chỉ `(A2, hòc)`. |
| Tên viết hoa hợp lệ | `rule_capitalised_well_formed_syllables_are_accepted` | Lan, Hùng, Minh, Khai, Nguyễn, Trần, Phương, Đức, Huệ, Quang; mặc định và `vi`. |
| c/k/q | `rule_c_k_spelling_is_checked` | Đúng: kéo, kiên, kỹ, cá, cũ, quả. Báo: céo, ka, kổ. |
| g/gh | `rule_g_gh_spelling_is_checked` | Đúng: ghế, ghi, ghé, gà, gì, gỗ. Báo: gế, ghà, ghô. |
| ng/ngh | `rule_ng_ngh_spelling_is_checked` | Đúng: nghỉ, nghe, nghề, ngà, ngủ, ngõ. Báo: ngỉ, nghà, ngè. |
| Nhiều nhất một dấu thanh | `rule_two_tone_marks_are_reported` | Báo: tóàn, `bàng` + dấu huyền tổ hợp (U+0300, xét theo ô). Đúng: toàn, bàng. |
| Vần tắc chỉ với sắc/nặng | `rule_stop_final_rhyme_takes_only_acute_or_dot_below` | Đúng: hát, hạt, sách, sạch, đẹp, tốt, bắc. Báo: hàt, hảt, sãch, đèp, tổt. |
| Phụ âm đầu/vần hợp lệ | `rule_invalid_initial_or_rhyme_is_reported` | Báo: blá, tooi, nhuă. Đúng: tôi, nhà. |
| Từ tiếng Anh vẫn kiểm như cũ | `rule_english_words_are_still_checked` | `en` và mặc định: hello đúng, helo bị báo. |
| (tự kiểm công cụ test) | `oracle_accepts_well_formed_and_rejects_ill_formed_syllables`, `report_parser_reads_both_report_shapes_and_rejects_others` | Bộ kiểm tra âm tiết và bộ đọc kết quả; không gọi sản phẩm. |

Không phủ: "User-dictionary words SHALL be accepted" (cần `review.addToDictionary`, ghi vào hồ sơ
người dùng; không đổi biến môi trường trong test được vì `unsafe_code` bị cấm). Test có sẵn
`spelling_a11y_scenarios.rs::scenario_add_to_dictionary_suppresses_repeat_warning` phủ phần này ở
chế độ mặc định. Không phủ việc bỏ cảnh báo ở hướng dẫn §5.8 (tài liệu, không phải hành vi).

## Kết quả trên mã chưa sửa (revision `25aec6b`)

Lệnh: `cb.sh <worktree> test -p vietcell-engine --test vietnamese_spelling_scenarios`
Kết quả: **5 passed; 9 failed** (exit 101). Mọi test hỏng đều do báo nhầm từ đúng; mọi từ sai
đều đã bị báo.

| Test | Kết quả | Quan sát |
|---|---|---|
| `oracle_accepts_well_formed_and_rejects_ill_formed_syllables` | PASS | — |
| `report_parser_reads_both_report_shapes_and_rejects_others` | PASS | — |
| `scenario_correct_vietnamese_words_and_names_are_not_reported` | FAIL | `Lỗi chính tả (6): A1: Minh (Mind, Sinh); A2: nay (any, day, may, ngay, pay, say); A2: trời (thời); A2: đẹp; A3: khoa; A3: tuyển` |
| `scenario_correct_vietnamese_words_and_names_are_not_reported_in_vietnamese` | FAIL | `Lỗi chính tả (6): A1: Minh (Sinh); A2: nay (ngay); A2: trời (thời); A2: đẹp; A3: khoa; A3: tuyển` |
| `scenario_ill_formed_syllables_are_reported_with_well_formed_suggestions` | PASS | Đã đạt trước khi sửa: năm từ đều bị báo; gợi ý duy nhất là `kao (cao, sao)`. |
| `scenario_stop_final_syllable_with_wrong_tone_is_reported` | PASS | Đã đạt trước khi sửa. |
| `rule_capitalised_well_formed_syllables_are_accepted` | FAIL | Báo nhầm Lan, Minh, Quang (cả mặc định và `vi`). |
| `rule_c_k_spelling_is_checked` | FAIL | Báo nhầm kéo, kiên, kỹ, cá, quả; céo, ka, kổ bị báo đúng. |
| `rule_g_gh_spelling_is_checked` | FAIL | Báo nhầm ghế, ghé, gà, gì, gỗ; gế, ghà, ghô bị báo đúng. |
| `rule_ng_ngh_spelling_is_checked` | FAIL | Báo nhầm cả sáu từ đúng; ngỉ, nghà, ngè bị báo đúng. |
| `rule_two_tone_marks_are_reported` | FAIL | Báo nhầm "bàng" (A4); tóàn và bàng+U+0300 bị báo đúng (A2 hiển thị là `bàng`). |
| `rule_stop_final_rhyme_takes_only_acute_or_dot_below` | FAIL | Báo nhầm hát, hạt, sách, sạch, đẹp, bắc; năm từ sai bị báo đúng. |
| `rule_invalid_initial_or_rhyme_is_reported` | FAIL | Báo nhầm "nhà"; blá, tooi, nhuă bị báo đúng. |
| `rule_english_words_are_still_checked` | PASS | hello đúng, helo bị báo ở `en` và mặc định. |

## Kiểm tra công cụ

- `rustfmt --edition 2024 --check` trên tệp test: sạch (chỉ format riêng tệp này; `git status` chỉ
  có tệp test mới và tệp bằng chứng này).
- `cb.sh <worktree> clippy -p vietcell-engine --tests -- -D warnings`: exit 0.

Các kiểm tra này làm trước khi cài đặt, chỉ có giá trị tạm thời.

## Ràng buộc cho agent cài đặt

Agent cài đặt **không được sửa, xóa, đổi tên, đánh dấu `#[ignore]` hay vô hiệu hóa** các test trong
`crates/engine/tests/vietnamese_spelling_scenarios.rs`. Nếu dạng văn bản kết quả của
`review.spelling` phải đổi, việc cập nhật bộ đọc kết quả do phiên kiểm thử độc lập làm và ghi lại
SHA-256 mới. Sau khi cài đặt, phiên kiểm thử độc lập sẽ chạy lại các test này (với `APPDATA` và
`LOCALAPPDATA` tạm) trên revision đã build; kết quả đó cũng cần người xem lại.
