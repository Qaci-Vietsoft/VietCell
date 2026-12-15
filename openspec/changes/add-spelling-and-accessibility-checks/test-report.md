# Báo cáo kiểm thử RED — `add-spelling-and-accessibility-checks`

- **Trạng thái kiểm thử**: RED (trước khi cài đặt tính năng, viết từ `proposal.md` và delta spec đã duyệt G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T17:35:01Z
- **Lệnh đã chạy**: `cargo test -p vietcell-engine --test spelling_a11y_scenarios`
- **Mã thoát**: `101` (0 đạt, 8 không đạt)
- **File test**: `crates/engine/tests/spelling_a11y_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-spelling-and-accessibility-checks/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Spelling check inspects text cells without mutating formulas | Spelling detects misspelled words and returns suggestions | `scenario_spelling_detects_misspelled_words_and_skips_formulas` | Không đạt (RED) | `evidence/qa-red.txt` |
| Spelling check inspects text cells without mutating formulas | Unavailable dictionary is reported honestly in Vietnamese | `scenario_unavailable_dictionary_is_reported_honestly_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| User dictionary and spelling replacement operate via commands | Add word to user dictionary suppresses repeat warning | `scenario_add_to_dictionary_suppresses_repeat_warning` | Không đạt (RED) | `evidence/qa-red.txt` |
| User dictionary and spelling replacement operate via commands | Change spelling updates cell text and undoes in one step | `scenario_change_spelling_updates_all_and_undoes_in_one_step` | Không đạt (RED) | `evidence/qa-red.txt` |
| Workbook statistics command reports sheet and workbook counts | Statistics reflect current sheet and workbook totals | `scenario_workbook_statistics_reflect_sheet_and_workbook_totals` | Không đạt (RED) | `evidence/qa-red.txt` |
| Workbook statistics command reports sheet and workbook counts | Empty workbook reports zero counts safely | `scenario_workbook_statistics_empty_workbook_reports_zero_safely` | Không đạt (RED) | `evidence/qa-red.txt` |
| Accessibility checker command reports workbook accessibility issues in Vietnamese | Checker finds missing alt text, merged cells and default sheet names | `scenario_check_accessibility_finds_issues_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Accessibility checker command reports workbook accessibility issues in Vietnamese | Accessible sheet returns no issues | `scenario_check_accessibility_clean_sheet_returns_pass_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Proofing, statistics and accessibility dialogs operate in Vietnamese by keyboard | Keyboard user completes spelling correction dialog | *(Chưa kiểm được ở tầng engine — cần UI/AccessKit test cho `F7`, `Tab`, `Enter`, `Escape`)* | Chưa kiểm được | `—` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Các lệnh kiểm tra chính tả chưa được đăng ký (`review.spelling`, `review.addToDictionary`, `review.changeSpelling`)**
   - **Bước tái hiện**: Gọi `Session::execute("review.spelling", ...)` trên vùng `B2:B3`.
   - **Mong đợi theo spec**: Quét ô văn bản (bỏ qua ô công thức), gợi ý sửa, báo lỗi tiếng Việt trung thực nếu thiếu từ điển, thêm vào từ điển người dùng và thay thế hoàn tác một bước giữ chuẩn NFC.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand(...)`.
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

2. **Các lệnh thống kê sổ làm việc và kiểm tra khả năng truy cập chưa được đăng ký (`review.workbookStatistics`, `review.checkAccessibility`)**
   - **Bước tái hiện**: Gọi `Session::execute("review.workbookStatistics", ...)` hoặc `Session::execute("review.checkAccessibility", ...)`.
   - **Mong đợi theo spec**: Trả về số liệu sheet/workbook chỉ đọc không thêm bước undo, và liệt kê đối tượng thiếu alt text, ô gộp, sheet tên mặc định bằng tiếng Việt.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand(...)`.
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

## Trường hợp ngoài spec & Cần người xem

- Trong `scenario_check_accessibility_finds_issues_in_vietnamese`: hiện tại registry chưa có lệnh gộp ô hoặc đối tượng ảnh nên ở pha GREEN cần bổ sung bước tạo vùng ô gộp `A1:B1` (theo API hiện hành lúc đó) và xác nhận cả 3 loại lỗi (thiếu alt text, ô gộp, tên mặc định `"Sheet1"`).
- Tương tự, phần hộp thoại Kiểm tra chính tả (`F7`), Thống kê sổ làm việc và Kiểm tra khả năng truy cập bằng bàn phím (`Tab`, `Enter`, `Escape`, AccessKit) cần kiểm thử thêm ở `crates/ui/tests/`.
- **Cần người xem**: kiểm tra câu chữ tiếng Việt của hộp thoại chính tả/thống kê/truy cập, chuẩn hoá NFC sau thay thế, và trình tự đọc của trình đọc màn hình.
