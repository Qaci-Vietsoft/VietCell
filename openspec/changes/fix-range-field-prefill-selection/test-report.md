# Báo cáo kiểm thử: fix-range-field-prefill-selection (RT-X-10)

> Đây là kết quả kiểm thử của **agent kiểm thử độc lập**, không phải nghiệm thu của người. Báo cáo
> không thay cho việc người xem lại bằng chứng QA, không thay cho G2/G3/G4, và không đóng hay hạ mức
> lỗi nào.

## Thông tin chung

| Mục | Giá trị |
| --- | --- |
| Ngày chạy | 2026-12-28 |
| Bản được kiểm | nhánh `fix-range-field-prefill-selection`, commit `87cf832`, cộng thêm hai tệp test chưa commit của agent kiểm thử (xem "Tệp đã ghi") |
| Đầu vào spec | `proposal.md`, `specs/ui/dialogs-and-panes/spec.md`. Không đọc `design.md`, `tasks.md`, `evidence/kiem-chung-cai-dat.md`, diff hay mã nguồn của bản sửa. |
| Môi trường | Windows 11 Home 10.0.26300, Git Bash; rustc 1.100.1, cargo 1.100.1; `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy`; egui_kittest 0.37.0 (chạy không cần màn hình, bật kiểm tra accessibility mặc định) |
| Cách kiểm | Test giao diện egui_kittest điều khiển app như người dùng: bấm ô trên lưới, bấm ribbon/File, gõ bằng sự kiện bàn phím, bấm nút Áp dụng/Hủy của hộp thoại; đọc kết quả qua AccessKit (giá trị, focus, vùng bôi đen của trường) và qua kết quả lệnh/trạng thái workbook. |
| Kiểm tay trên app thật | **Không làm.** Agent không có công cụ tự động hóa giao diện cho cửa sổ app thật; cần người thử tay (mục "Cần người xem"). |

## Lệnh đã chạy

| Lệnh | Kết quả |
| --- | --- |
| `cargo test -p vietcell-ui --test it prefill_selection_scenarios` | 5 đạt, 0 lỗi (mã thoát 0) |
| `cargo test -p vietcell-ui --test it prefill_selection` (scenario + QA bổ sung) | 16 đạt, 0 lỗi (mã thoát 0) |
| `cargo test -p vietcell-ui --test it --no-fail-fast` lần 1 (trước khi thêm tệp QA) | 353 test: 299 đạt, 54 lỗi |
| `cargo test -p vietcell-ui --test it --no-fail-fast` lần 2 (có tệp QA) | 364 test: 311 đạt, 53 lỗi (mã thoát khác 0) |
| `cargo test ... status_aggregates::selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds -- --exact` ×3 | đạt cả 3 lần khi chạy riêng |
| `cargo fmt -p vietcell-ui --check` | sạch |
| `cargo clippy -p vietcell-ui --tests -- -D warnings` | sạch (mã thoát 0) |

## Kết quả theo scenario

Requirement: **A field prefilled from the selection is replaced by typing**.

Trừ khi ghi khác, các test QA bổ sung gõ **từng ký tự một, mỗi ký tự một khung hình**, để phát hiện
cách sửa bôi đen lại toàn bộ ở mỗi khung hình/phím (test scenario gửi cả chuỗi trong một sự kiện nên
không phân biệt được). Điều kiện đầu "đang focus và bôi đen toàn bộ" được kiểm qua vùng chọn văn bản
AccessKit (`(0, độ dài)`).

| Scenario | Phương pháp / test | Kết quả | Bằng chứng |
| --- | --- | --- | --- |
| Typing into the initially focused prefilled field replaces it | `prefill_selection_scenarios::typing_into_initially_focused_prefilled_field_replaces_the_suggestion` (Khoá vùng, A1 → gõ `B2:C3`) | ĐẠT | lock lưu `"range":"B2:C3"`, không có `A1B2` |
| (như trên) Goal Seek | `prefill_selection_qa::goal_seek_first_field_is_replaced_by_typing_and_the_command_uses_the_typed_cell`: chọn B2:B3, mở Goal Seek, trường "Ô công thức đích" = `B3` đang focus và bôi đen; gõ `A1`, Tab, `20`, Tab, `A2`, Áp dụng | ĐẠT | trường = `A1`; lệnh hoàn tất; A2 = 10 |
| (như trên) Data Table, Consolidate, Descriptive Statistics | `prefill_selection_qa::data_table_consolidate_and_describe_first_fields_are_replaced_by_typing`: chọn B2:B3, trường đầu = `B2:B3` focus và bôi đen; gõ lần lượt `C1:D2`, `B1:B2`, `A1:A3`; Áp dụng | ĐẠT | mỗi trường bằng đúng chuỗi gõ; cả ba lệnh hoàn tất |
| (như trên) Xoá sparkline | `prefill_selection_qa::clear_sparkline_field_is_replaced_by_typing` (sau khi chèn sparkline từ A1:A2) | ĐẠT | trường điền sẵn được bôi đen; gõ `B1:B2` → trường = `B1:B2`; lệnh hoàn tất |
| (như trên) vùng nhiều ô, phím đầu tiên tạo địa chỉ sai nếu bị nối | `prefill_selection_qa::lock_range_multi_cell_prefill_is_replaced_character_by_character`: Khoá vùng trên A1:A5, gõ `0` | ĐẠT | trường = `0` (không phải `A1:A50`); Backspace, gõ `C2:D4` → lock lưu `"range":"C2:D4"` |
| Reaching a prefilled field by Tab selects it whole | `prefill_selection_scenarios::tabbing_to_a_prefilled_field_and_typing_replaces_the_suggestion` (Lưu kịch bản, B2 → `C3`) | ĐẠT | kịch bản lưu cho `C3` |
| (như trên) vùng nhiều ô | `prefill_selection_qa::tabbing_to_the_multi_cell_changing_cells_field_replaces_it_character_by_character` (B2:B3 → `C3:C4`) | ĐẠT | sau Tab trường focus và bôi đen toàn bộ; trường = `C3:C4`; lệnh hoàn tất |
| (như trên) Shift+Tab quay lại trường đầu | `prefill_selection_qa::shift_tab_back_into_the_prefilled_first_field_selects_it_whole_again` (Goal Seek: Tab sang "Giá trị đích", Shift+Tab về) | ĐẠT | trường đầu lại được bôi đen toàn bộ; gõ `A1` → `A1` |
| Clicking into a prefilled field from outside selects it whole | `prefill_selection_scenarios::clicking_into_an_unfocused_prefilled_field_and_typing_replaces_the_suggestion` (Lưu kịch bản) | ĐẠT | trường = `C3`; kịch bản lưu cho `C3` |
| (như trên) Goal Seek | `prefill_selection_qa::clicking_back_into_the_prefilled_goal_seek_field_from_outside_selects_it_whole`: bấm "Giá trị đích" rồi bấm lại "Ô công thức đích" | ĐẠT | trường focus và bôi đen toàn bộ; gõ `A1` → `A1` |
| Clicking inside the focused field edits in place | `prefill_selection_scenarios::clicking_inside_the_focused_prefilled_field_places_the_caret_for_in_place_editing` (Khoá vùng `A1:A5` → `A1:A15`) | ĐẠT | lock lưu `"range":"A1:A15"` |
| (như trên) Consolidate | `prefill_selection_qa::clicking_inside_the_focused_consolidate_field_edits_in_place`: `B2:B3` đang bôi đen, bấm chuột đúng ranh giới trước ký tự `3` (toạ độ lấy từ TextRun AccessKit), gõ `1`, rồi `0` | ĐẠT | `B2:B13`, rồi `B2:B103` (phím sau vẫn sửa tại chỗ, không bôi đen lại) |
| Empty fields are unaffected | `prefill_selection_scenarios::typing_into_an_empty_first_field_keeps_exactly_the_typed_text` (Thêm vào từ điển) | ĐẠT | trường = `vietcell`; lệnh hoàn tất |
| (như trên) trường trống tới bằng Tab | `prefill_selection_qa::tabbing_into_an_empty_field_keeps_exactly_the_typed_text` (Goal Seek "Giá trị đích") | ĐẠT | trường = `20` |

### Trường hợp ngoài scenario đã thử

| Trường hợp | Test | Kết quả | Bằng chứng |
| --- | --- | --- | --- |
| Bấm Home hoặc End trước khi gõ: trường cư xử như ô nhập văn bản thường | `prefill_selection_qa::home_or_end_before_typing_inserts_at_the_caret_like_an_ordinary_field` (Khoá vùng A1:A5) | ĐẠT | Home + `$$` → `$$A1:A5`; Hủy, mở lại, End + `0` → `A1:A50`, lock lưu `"range":"A1:A50"` |
| Đóng hộp thoại (Hủy), đổi vùng chọn, mở lại: giá trị điền sẵn mới được bôi đen | `prefill_selection_qa::reopening_a_dialog_with_a_new_selection_selects_the_new_prefill_whole` (Descriptive Statistics, B2:B3 rồi D4:D6) | ĐẠT | lần mở hai: trường = `D4:D6`, focus, bôi đen; gõ `E1:E2` → `E1:E2` |
| Hộp thoại Subtotal | không kiểm | — | không có trường văn bản nào (thăm dò AccessKit chỉ thấy ô "Nội dung ô" của thanh công thức) |
| Các trường `A1` mặc định (Ô đầu vào theo hàng/cột của Data Table, Ô đích của Consolidate, Ô trên-trái của Describe) | không khẳng định | — | các trường này luôn hiện `A1` bất kể vùng chọn, nên không điền từ vùng chọn và nằm ngoài requirement |

Không có hộp thoại nào phải bỏ qua vì lỗi accessibility (ComboBox không tên) trong các hộp thoại đã
dùng; kiểm tra accessibility của egui_kittest bật suốt các test.

## Bộ test giao diện đầy đủ

Lần chạy cuối (có tệp QA): **364 test, 311 đạt, 53 lỗi**. Cả 53 lỗi đều nằm trong danh sách 59 lỗi
có sẵn trên `main` (`base-failed.txt`). **Không có lỗi mới.**

Sáu test trong danh sách lỗi của `main` nay đạt, đúng sáu test nhóm C2 mà proposal nêu (giá trị bị
nối): `bigfeatures::reaches_analysis_describe`, `bigfeatures::reaches_whatif_data_table`,
`bigfeatures::reaches_whatif_goal_seek`, `data_outline::reaches_data_consolidate`,
`files::reaches_collab_lock_range`, `objects::reaches_sparkline_clear`.

Lần chạy thứ nhất (trước khi thêm tệp QA): 353 test, 299 đạt, 54 lỗi; 53 trong danh sách có sẵn và
một lỗi ngoài danh sách: `status_aggregates::selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds`
("computing the whole-column aggregate took 61.8605ms beyond an ordinary frame (157.2244ms against
95.3639ms) ... the spec allows under 50 ms"). Test này đạt khi chạy riêng 3 lần và đạt trong lần chạy
đầy đủ thứ hai. Đây là test đo thời gian, không liên quan tới hộp thoại tham số; ghi thành lỗi chập
chờn bên dưới, không tính là "đạt".

`documented::every_test_in_this_suite_is_named_in_the_document` đã lỗi sẵn trên `main`; các test mới
(scenario và QA) cũng chưa có tên trong tài liệu đó, nên khi sửa test này cần thêm tên chúng.

## Lỗi và điểm phát hiện

| Mã | Mô tả | Mức đề nghị | Tái hiện |
| --- | --- | --- | --- |
| QA-1 (ngoài phạm vi change) | Test đo thời gian `status_aggregates::selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds` lúc đạt lúc không khi chạy cả bộ (máy đang tải). | Thấp | `cargo test -p vietcell-ui --test it --no-fail-fast`: lỗi ở lần 1 (61,9 ms vượt ngưỡng 50 ms), đạt ở lần 2 và khi chạy riêng. Không do change này gây ra theo những gì agent quan sát được, nhưng chưa chứng minh trên `main`. |

Không tìm thấy lỗi nào trái với requirement hoặc các scenario của delta.

## Cần người xem

1. **Trường có giá trị mặc định không lấy từ vùng chọn.** Hộp thoại Lưu kịch bản mở với trường đầu
   "Tên kịch bản" = `Trang 2`, và trường này **cũng được bôi đen toàn bộ** khi mở, nên gõ sẽ thay tên
   mặc định. Giá trị này không lấy từ vùng chọn: thăm dò tạm (đã xoá khỏi tệp QA) với vùng chọn
   B2:B3, D5, D5:D8 và A1 đều cho `Trang 2`, `focused=true`, vùng bôi đen `(0, 7)`, gõ `X` thành `X`.
   Cách tái hiện: chọn B2:B3 (hoặc D5), Data > Lưu kịch bản, gõ `X` ngay. Mong đợi nếu hiểu "không
   đổi" theo nghĩa chữ: trường không bị bôi đen, kết quả khác `X`. Thực tế: trường = `X`. Proposal
   ghi "Trường trống hoặc trường không điền sẵn từ vùng chọn: không đổi". Theo mô tả lỗi trong
   proposal, trước bản sửa không trường nào focus lúc mở được bôi đen, nên đây có vẻ là thay đổi hành
   vi ở một trường không lấy từ vùng chọn. Agent **không** dựng lại bản trước sửa để so (đĩa còn 11 GB,
   không được tạo thư mục target mới), nên không khẳng định. Người duyệt cần quyết định: chấp nhận
   (giống Excel) và ghi vào spec, hay coi là lệch phạm vi.
2. **Thử tay trên app thật** (Windows): mở Khoá vùng, Goal Seek, Consolidate khi đang chọn một ô và
   một vùng; gõ ngay; Tab; bấm chuột vào trường đang focus. Agent không làm được bước này.
3. Bộ IME tiếng Việt (Unikey/Telex) gửi phím soạn thảo khác với `Event::Text`; test không bao gồm
   trường hợp gõ qua IME.

## Tệp đã ghi

- `crates/ui/tests/it/prefill_selection_qa.rs` (mới, 11 test QA bổ sung),
  sha256 `e285888aae5fa4461b3dc309d722c3d55c7ab39241ec26737a43f6c7d8365dc8`.
- `crates/ui/tests/it/main.rs`: chỉ thêm `#[cfg(test)] mod prefill_selection_qa;`.
- Báo cáo này.

Không sửa, không tắt test scenario hay test nào khác; không sửa mã sản phẩm; không commit.

## Kết luận

Với bằng chứng tự động ở trên, bản `87cf832` **đạt** cả năm scenario của requirement "A field
prefilled from the selection is replaced by typing" trên bảy hộp thoại (Khoá vùng, Goal Seek, Data
Table, Consolidate, Descriptive Statistics, Xoá sparkline, Lưu kịch bản) và hộp thoại trường trống
(Thêm vào từ điển). Không có lỗi mới trong bộ test giao diện; sáu test nhóm C2 nay đạt. Còn mở: điểm
"Cần người xem" số 1 (phạm vi với trường mặc định không từ vùng chọn), thử tay trên app thật, và lỗi
chập chờn QA-1 ngoài phạm vi. Đây là kết luận của agent QA, cần người xem lại bằng chứng trước khi
coi là nghiệm thu.
