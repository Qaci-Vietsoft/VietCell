# Scenario test độc lập trước khi cài đặt — fix-range-field-prefill-selection (RT-X-10)

- Ngày: 2026-12-28
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: bằng chứng của agent, **chưa phải QA được chấp nhận**; cần người xem lại.
- Revision chạy thử: `2e07f8994235d1e9db76e1e4856d1cfb243b9364` (nhánh
  `fix-range-field-prefill-selection`, chưa có bản sửa; mã sản phẩm giống `main`).
- Toolchain: `rustc 1.100.1`.

## Đầu vào đã dùng

Chỉ hai tài liệu spec:

- `openspec/changes/fix-range-field-prefill-selection/proposal.md`
- `openspec/changes/fix-range-field-prefill-selection/specs/ui/dialogs-and-panes/spec.md`

Không đọc `design.md`, `tasks.md`, các tệp khác trong `evidence/`, lịch sử git của mã sản phẩm,
hay đoạn mã focus/bôi đen của `crates/ui/src/sheet_tabs.rs`. Để tìm hộp thoại phù hợp, agent đã
đọc bộ trợ giúp test (`crates/ui/tests/it/main.rs`, `support/mod.rs`, các test có sẵn), danh sách
tham số lệnh trong `crates/engine` và hàm `suggest` (chỉ quy tắc *giá trị nào* được điền sẵn, không
phải logic focus), rồi chạy thử giao diện để xác nhận trường nào được điền sẵn và trường nào có focus.

## Tệp test

- `crates/ui/tests/it/prefill_selection_scenarios.rs` (mới)
- `crates/ui/tests/it/main.rs`: thêm đúng một dòng `mod prefill_selection_scenarios;` (kèm
  `#[cfg(test)]` như các module khác).
- SHA-256 của tệp test (sau `cargo fmt`):
  `4bb8eb542906f00c13ea14f9ecaeb8d47f568e07263378f214d5954b96e48624`

Mọi test chạy giao diện thật qua `egui_kittest` như người dùng: bấm ô trên lưới (Shift+mũi tên để
mở rộng vùng chọn), mở hộp thoại từ ribbon hoặc File, gõ bằng sự kiện bàn phím, bấm **Áp dụng**,
rồi kiểm tra kết quả lệnh (`last_outcome`), trạng thái sổ tính (tên ẩn `_vc_locks`,
`_sc_scenarios`) hoặc văn bản trường qua AccessKit. Kiểm tra trợ năng AccessKit của harness vẫn bật.
Không có `#[ignore]`, không có thuộc tính `allow`.

Hộp thoại dùng:

- **Khoá vùng** (File > Khoá vùng, `collab.lockRange`): trường đầu "Vùng cần khóa" điền sẵn từ vùng
  chọn và có focus khi mở.
- **Lưu kịch bản** (Dữ liệu > Lưu kịch bản, `whatif.scenarioSave`): trường thứ hai "Ô thay đổi"
  điền sẵn từ vùng chọn; trường đầu (tên kịch bản) không lấy từ vùng chọn.
- **Thêm vào từ điển** (Xem lại > Thêm vào từ điển, `review.addWord`): trường duy nhất trống.

## Ánh xạ scenario → test

| Scenario (delta) | Test | Cách làm |
|---|---|---|
| Typing into the initially focused prefilled field replaces it | `typing_into_initially_focused_prefilled_field_replaces_the_suggestion` | Chọn A1, mở Khoá vùng (trường hiện `A1`, có focus), không dùng chuột, gõ `B2:C3`, bấm Áp dụng; yêu cầu lệnh hoàn tất và khoá lưu đúng `"range":"B2:C3"`, không có `A1B2`. |
| Reaching a prefilled field by Tab selects it whole | `tabbing_to_a_prefilled_field_and_typing_replaces_the_suggestion` | Chọn B2, mở Lưu kịch bản, Tab tới "Ô thay đổi" (`B2`), gõ `C3`; trường phải là `C3`, lệnh hoàn tất, kịch bản lưu `cells` = `["C3"]`. |
| Clicking into a prefilled field from outside selects it whole | `clicking_into_an_unfocused_prefilled_field_and_typing_replaces_the_suggestion` | Chọn B2, mở Lưu kịch bản, bấm chuột vào "Ô thay đổi" (chưa có focus), gõ `C3`; trường phải là `C3`, lệnh hoàn tất, kịch bản lưu `["C3"]`. |
| Clicking inside the focused field edits in place | `clicking_inside_the_focused_prefilled_field_places_the_caret_for_in_place_editing` | Chọn A1:A5, mở Khoá vùng; kiểm tra tiền điều kiện trên trường có focus khi mở: có focus, hiện `A1:A5`, toàn bộ văn bản được bôi đen (selection AccessKit 0..5). Bấm chuột thật đúng ranh giới giữa `A` và `5`, gõ `1`; trường phải là `A1:A15`, lệnh hoàn tất, khoá lưu đúng `"range":"A1:A15"`. |
| Empty fields are unaffected | `typing_into_an_empty_first_field_keeps_exactly_the_typed_text` | Chọn B2:B3, mở Thêm vào từ điển (trường đầu trống, có focus), gõ `vietcell`; trường phải đúng `vietcell`, lệnh hoàn tất. |

## Kết quả trên mã chưa sửa

Lệnh: `cargo test -p vietcell-ui --test it prefill_selection_scenarios -- --nocapture`
(`CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy`).

```
test prefill_selection_scenarios::typing_into_initially_focused_prefilled_field_replaces_the_suggestion ... FAILED
test prefill_selection_scenarios::tabbing_to_a_prefilled_field_and_typing_replaces_the_suggestion ... ok
test prefill_selection_scenarios::typing_into_an_empty_first_field_keeps_exactly_the_typed_text ... ok
test prefill_selection_scenarios::clicking_into_an_unfocused_prefilled_field_and_typing_replaces_the_suggestion ... ok
test prefill_selection_scenarios::clicking_inside_the_focused_prefilled_field_places_the_caret_for_in_place_editing ... FAILED
test result: FAILED. 3 passed; 2 failed; 0 ignored; 0 measured; 348 filtered out
```

- **Đỏ (đúng kỳ vọng, chính là lỗi RT-X-10):**
  `typing_into_initially_focused_prefilled_field_replaces_the_suggestion` —
  `lock range with the field showing `A1B2:C3` after typing `B2:C3`: the command must complete,
  got ... Failed { reason: "Định dạng vùng dữ liệu không hợp lệ" }`. Trường được focus khi mở
  không được bôi đen, chữ gõ bị nối vào `A1`.
- **Đỏ ở tiền điều kiện (do RT-X-10 chặn GIVEN):**
  `clicking_inside_the_focused_prefilled_field_places_the_caret_for_in_place_editing` —
  `precondition: the field's whole text must be selected, selection is Some((5, 5))`. Trên mã chưa
  sửa, trường có focus khi mở Khoá vùng chỉ có con trỏ ở cuối, chưa bôi đen, nên chưa dựng được
  GIVEN "văn bản được bôi đen". Phần WHEN/THEN đã được kiểm chứng riêng (xem Giới hạn).
- **Xanh (hành vi đã có, giữ làm test hồi quy):** Tab tới trường điền sẵn và bấm chuột từ ngoài vào
  đều bôi đen toàn bộ; trường trống giữ đúng chữ gõ.

`cargo fmt -p vietcell-ui` chỉ đổi tệp test mới; `cargo clippy -p vietcell-ui --tests -- -D warnings`
không báo lỗi.

## Giới hạn và ghi chú

- Scenario "Clicking inside the focused field": vị trí bấm tính từ `TextRun` AccessKit mà egui công
  bố cho trường (biên của run + vị trí từng ký tự), bấm đúng ranh giới trước ký tự thứ 4 (`5`). Đây
  là sự kiện chuột thật (PointerMoved + nhấn/nhả), không phải đặt con trỏ qua API. Phép tính giả
  định vị trí ký tự tính theo point và biên run tính theo pixel vật lý (harness chạy ở 1 pixel/point).
- Scenario "Clicking inside the focused field" cố ý dùng trường có focus khi hộp thoại mở (Khoá
  vùng), tức trường mà bản sửa làm cho bôi đen, để bắt một bản sửa lỗi kiểu "cứ bôi đen lại trường
  ban đầu cho tới khi người dùng gõ" (lối Tab không bắt được trường hợp này).
- Kiểm chứng phụ (chạy nháp, không giữ trong tệp test): tạm bỏ riêng assert tiền điều kiện "toàn bộ
  văn bản được bôi đen" của test này rồi chạy trên mã chưa sửa → test xanh: cú bấm chuột tính từ
  `TextRun` đặt đúng con trỏ trên trường Khoá vùng (`A1:A5` → `A1:A15`), lệnh hoàn tất và phép kiểm
  `"range":"A1:A15"` trong `_vc_locks` khớp định dạng lưu thật. Điều này cũng xác nhận phép kiểm
  `"range":"B2:C3"` của scenario đầu đúng định dạng. Sau đó đã khôi phục assert; SHA-256 ở trên là
  của tệp cuối cùng.
- Hộp thoại không gửi khi nhấn Enter trong trường (đã thử với Khoá vùng: Enter chỉ bỏ focus), nên
  "xác nhận" là bấm nút **Áp dụng** sau khi gõ. Scenario đầu chỉ yêu cầu không dùng chuột *trước khi
  gõ*; điều này được giữ.
- Trường tên của Lưu kịch bản có giá trị mặc định không lấy từ vùng chọn (`Trang 2`); test Tab giữ
  nguyên giá trị đó. Theo proposal, trường không điền sẵn từ vùng chọn thì "không đổi", nên test
  không đặt kỳ vọng mới cho nó; scenario "Empty fields" dùng hộp thoại có trường đầu thật sự trống.
- Kiểm tra kết quả lệnh đọc định dạng lưu trữ nội bộ (JSON trong tên ẩn `_vc_locks`,
  `_sc_scenarios`); nếu định dạng này đổi ở change khác thì cần cập nhật phần đọc, không phải
  kỳ vọng.
- Agent kiểm thử không commit; chưa có QA sau cài đặt (sẽ chạy lại trên revision đã sửa).
