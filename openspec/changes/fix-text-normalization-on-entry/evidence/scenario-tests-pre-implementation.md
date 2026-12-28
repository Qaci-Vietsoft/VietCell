# Test kịch bản trước khi cài đặt — fix-text-normalization-on-entry (RT-EDIT-03)

- Ngày: 2026-12-29
- Người viết: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt)
- Trạng thái: **bằng chứng tạm thời do agent tạo, CHƯA có người review**. Đây không phải QA đã được
  chấp nhận, không thay cho phê duyệt G1 hay review QA của con người.

## Đầu vào (đã băm)

| Đầu vào | sha256 |
|---|---|
| Revision worktree (HEAD, nhánh `fix-text-normalization-on-entry`) | `d65005dd4c0e822eb06b89cfffd55801c7d1d420` |
| `openspec/changes/fix-text-normalization-on-entry/proposal.md` | `2be7b4220d34700712c7865ecd62cfcd9576a3e8e18a25f59ea7e8e5bc5c0165` |
| `openspec/changes/fix-text-normalization-on-entry/specs/localization/text-services/spec.md` | `9f19c24fd65b558ca9cefced4f0f64a5551a174592bcd20f6cf5cbe4f5486a66` |

## Đã đọc / không đọc

Đã đọc:

- proposal và delta spec nêu trên;
- harness test hiện có trong `crates/engine/tests/` (`support/mod.rs`, `clipboard.rs`, `files.rs`,
  `formulas.rs`, `text_export.rs`, `paste_special_*.rs`, `time_only_display_scenarios.rs`) để học
  cách gọi lệnh qua `Session::execute` với `ParamValues`;
- `docs/commands.md`; mục EDIT-03 trong `qa/retest-2026-12-21/chinh-sua.md`, `README.md` và tệp
  tái hiện `repro-EDIT-03.txt`;
- chỉ chữ ký công khai (grep tên struct/hàm, không đọc thân hàm) của: `crates/io/src/lib.rs`
  (`FileWorkbook`, `FileSheet`, `FileCell`, `ReadResult`), `crates/io/src/spreadsheet.rs`
  (`read`, `write`), `crates/io/src/ods.rs` (`write_values`), `crates/engine/src/cmd/registry.rs`
  (`Listing`, `ParamListing`, `list`), `crates/engine/src/cmd/spec.rs` (`State`),
  `crates/engine/src/session/mod.rs` (các `pub fn`), `crates/engine/src/cmd/file.rs`
  (`export_book`, `needs_text_preview`), `crates/model/src/cells/cell.rs` (`CellContent` và tên
  phương thức), `crates/core/src/value.rs` (`Value::Text`, `Value::text`); `Cargo.toml` của
  workspace (lints) và của `vietcell-engine` (phụ thuộc).

Không đọc: `design.md`, `tasks.md` (chỉ thấy tên trong danh sách thư mục), thân mã sản phẩm, lịch sử
git của sản phẩm.

## Tệp test

- `crates/engine/tests/text_normalization_scenarios.rs`
- sha256 hiện hành (bản sửa 1, 2026-12-29): `9cd5220e1d6ec4cf1ec30879b978d5b735327f087dee9ce3a1cd3fa5a07d9c65`
- sha256 bản đầu (dùng cho lần chạy trước cài đặt bên dưới): `5b96e8239588c48dd3116faddad2097c18438ea6bb56f27d08de51298256ee4a`
- `#![cfg(test)]`; không `#[ignore]`, không `#[allow]`/`#[expect]`. Chuỗi tiếng Việt viết bằng escape
  (`"Nguye\u{302}\u{303}n Thi\u{323} A\u{301}nh"`), so sánh theo byte và in danh sách code point khi
  lỗi. Tệp tạm nằm trong thư mục riêng `std::env::temp_dir()/vietcell-text-normalization-<pid>-<n>`,
  xoá khi kết thúc (đã kiểm tra: không còn thư mục sót).

## Ánh xạ scenario → test

| Scenario (delta spec) | Test |
|---|---|
| (kiểm soát fixture) | `fixture_constants_are_the_precomposed_and_decomposed_forms_of_the_name` |
| Two encodings of the same word unify | `two_typed_encodings_of_the_same_word_are_stored_identically_and_exact_is_true` (NFD đầy đủ, NFD một phần `ê`+dấu ngã, dấu sai thứ tự `a`+mũ+nặng, "Tiếng Việt", "Đà Nẵng"; giá trị lưu giống hệt byte, `=EXACT` = TRUE) |
| Normalization does not alter other scripts | `text_unaffected_by_nfc_keeps_every_byte_when_typed_or_pasted` (ASCII, tiếng Việt đã NFC, Hán, kana dựng sẵn, Hangul, Kirin, emoji có tông da và chuỗi ZWJ, chữ/số toàn chiều rộng và chữ ghép `ﬁ` — NFKC đổi nhưng NFC không; gõ và dán) |
| Length reflects the stored form | `length_counts_the_stored_form_and_is_the_same_for_both_encodings` (`LEN` = 14 cho cả hai cách gõ, bằng số ký tự của dạng lưu) |
| Pasted and imported text is normalized — dán ngoài | `externally_pasted_decomposed_text_is_nfc_and_saving_writes_nfc` (`edit.paste text=`) |
| — dán đặc biệt từ văn bản | `paste_special_values_from_decomposed_text_is_nfc` (`edit.pasteSpecial text= what=values`) |
| — sao chép/dán trong sổ tính | `copied_and_pasted_text_is_nfc` (`edit.copy` → `edit.paste`) |
| — mở CSV | `opened_csv_with_decomposed_text_is_nfc_and_saving_writes_nfc` (byte UTF-8 NFD tự ghi) |
| — mở XLSX | `opened_xlsx_with_decomposed_text_is_nfc_and_saving_writes_nfc` |
| — mở ODS | `opened_ods_with_decomposed_text_is_nfc_and_saving_writes_nfc` |
| Text inside a typed formula is normalized | `typed_formula_stores_a_decomposed_literal_in_nfc` (`="…"`, `=EXACT("NFD";"NFC")`, `=LEN("NFD")`; công thức lưu không còn dấu tổ hợp, kết quả bằng chữ dựng sẵn) |

Phần "compares equal to the same word typed precomposed" của mọi test dán/nhập kiểm bằng
`=EXACT(ô_nhập;ô_gõ_NFC)` = TRUE. Phần "saving writes the NFC form" (dán ngoài, CSV, XLSX, ODS) kiểm
bằng: byte thô của `file.exportCsv` (UTF-8) chứa dạng NFC và không chứa ký tự U+0300–U+036F; tệp
`file.saveAs .xlsx` đọc lại bằng `vietcell_io::spreadsheet::read` ra đúng NFC. Mỗi test dán kiểm qua
`registry().list` rằng lệnh tồn tại và có tham số `text`, để test không qua một cách rỗng nếu lệnh bị
đổi tên. Lệnh dán văn bản được kiểm là `edit.paste` và `edit.pasteSpecial` (tham số `text`), hai lệnh
mà harness hiện có dùng; chưa duyệt toàn bộ registry để tìm lệnh dán văn bản khác (giới hạn đã biết).

Fixture XLSX/ODS: tạo sổ tính trong phiên, `cmd::file::export_book`, thay giá trị A1/B1 trong mô hình
tệp bằng chuỗi NFD (không gõ qua `cell.set`, để fixture vẫn là NFD sau khi sửa), ghi bằng
`vietcell_io::spreadsheet::write` / `vietcell_io::ods::write_values`. Engine không có `zip` hay
`unicode-normalization` làm phụ thuộc, nên không dùng. Kết quả đỏ trước cài đặt (ô mở ra giữ nguyên NFD)
chứng minh fixture thật sự chứa NFD.

## Kết quả trước khi cài đặt (revision `d65005d`, chưa có bản sửa)

Lệnh (qua wrapper khoá): `cb.sh <worktree> test -p vietcell-engine --test text_normalization_scenarios`
→ `test result: FAILED. 2 passed; 9 failed` (exit 101).

| Test | Kết quả | Lý do |
|---|---|---|
| `fixture_constants_…` | PASS (kiểm soát) | hằng số đúng 14/18 ký tự |
| `text_unaffected_by_nfc_…` | PASS (kiểm soát) | chưa chuẩn hoá nên mọi byte giữ nguyên; sau sửa vẫn phải PASS |
| `two_typed_encodings_…` | FAIL (lỗi) | B1 giữ NFD `U+0065 U+0302 U+0303 …`, không phải `U+1EC5 …` |
| `length_counts_…` | FAIL (lỗi) | `LEN(A2)` = 18, mong đợi 14 (đúng như báo cáo RT-EDIT-03) |
| `externally_pasted_…` | FAIL (lỗi) | `edit.paste` thành công, A1 giữ NFD |
| `paste_special_values_…` | FAIL (lỗi) | `edit.pasteSpecial` thành công, A1 giữ NFD |
| `copied_and_pasted_…` | FAIL (lỗi) | C3 giữ NFD |
| `opened_csv_…` | FAIL (lỗi) | `file.open` thành công, A1 giữ NFD |
| `opened_xlsx_…` | FAIL (lỗi) | `file.open` thành công, A1 giữ NFD |
| `opened_ods_…` | FAIL (lỗi) | `file.open` thành công, A1 giữ NFD |
| `typed_formula_…` | FAIL (lỗi) | công thức lưu `"Nguye\u{302}\u{303}n …"` còn dấu tổ hợp |

Mọi test lỗi dừng ở khẳng định NFC sau khi lệnh (gõ, dán, mở tệp) đã hoàn tất; không test nào lỗi vì
harness. Các khẳng định phía sau (EXACT, lưu NFC) chưa được chạy tới và sẽ được kiểm sau khi sửa.

## Kiểm tra công cụ

- `rustfmt --edition 2024 --check` trên tệp test: đạt.
- `cb.sh <worktree> clippy -p vietcell-engine --tests -- -D warnings`: đạt (exit 0).

## Bản sửa 1 của test (2026-12-29, do agent kiểm thử độc lập)

Lần chạy sau cài đặt do điều phối viên báo: 10/11 đạt; `opened_xlsx_…` lỗi ở `file.saveAs` trong
`assert_saving_writes_nfc`, sau khi các khẳng định NFC/EXACT sau `file.open` đã đạt. Nguyên nhân có
từ trước và không liên quan đến NFC: sổ tính mở từ `.xlsx` rồi bị sửa sẽ bị `file.save`/`file.saveAs`
từ chối nếu người dùng không xác nhận chuyển đổi (`allowConversion=true`).

Quyết định, dựa trên spec: scenario "Pasted and imported text is normalized" chỉ yêu cầu **nội dung**
được ghi khi lưu là NFC. Nó không yêu cầu lưu mà không cần xác nhận. Bước xác nhận chuyển đổi là hành vi
có sẵn, nằm ngoài delta này. Vì vậy test truyền `allowConversion=true` cho `file.saveAs`, như người dùng
xác nhận chuyển đổi. Không khẳng định nào về NFC bị nới hay bỏ. Thay đổi duy nhất là thêm tham số đó
cùng một chú thích giải thích lý do.

Kết quả chạy lại sau bản sửa: chạy qua wrapper khoá `cb.sh <worktree> test -p vietcell-engine --test
text_normalization_scenarios` trên worktree HEAD `0610947`, có phần cài đặt chưa commit trong
`crates/model` (`Cargo.toml`, `src/cells/sheet_cells.rs`) và `Cargo.lock`. Kết quả: `test result: ok.
11 passed; 0 failed` (exit 0), không còn thư mục tạm sót lại. Đây chỉ là lần chạy kiểm tra bản sửa test.
Nó không phải báo cáo kiểm chứng độc lập sau cài đặt: báo cáo đó vẫn cần ghi riêng, kèm revision đã
build, và phải được con người review.

## Ràng buộc cho người cài đặt

Agent cài đặt **không được sửa, bỏ qua (`#[ignore]`), tắt, xoá hay nới** các test trong
`crates/engine/tests/text_normalization_scenarios.rs`. Sau khi cài đặt, tất cả 11 test phải PASS trên
revision được build; việc kiểm chứng sau cài đặt do agent/phiên kiểm thử độc lập thực hiện và so lại
sha256 của tệp test ở trên.
