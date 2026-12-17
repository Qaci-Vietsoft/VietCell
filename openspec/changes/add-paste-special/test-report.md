# Báo cáo kiểm thử độc lập — add-paste-special

Phiên kiểm thử độc lập viết bộ test kịch bản này **trước khi có mã cài đặt**. Đầu vào duy nhất:
`proposal.md`, delta `specs/engine/editing-operations/spec.md` của change này, và requirement
"Paste special selects what is pasted" trong `openspec/specs/engine/editing-operations/spec.md`.
Không đọc `tasks.md`, `design.md` hay lịch sử mã của nhánh khác.

- Commit được kiểm thử: `6a9d5633a635eb2fb823ef810f137a0aaec4fc44` (nhánh `add-paste-special`,
  "docs: record G1 approval for add-paste-special (HuyNV99, 2026-12-17)").
- Toolchain: rustc 1.100.1, Windows 11.
- Trạng thái: **ĐỎ (đúng kỳ vọng)** — tính năng chưa được cài đặt. Đây là kết quả trước khi
  cài đặt, chưa phải bằng chứng QA được chấp nhận; cần chạy lại trên bản build đã cài đặt.

## Lệnh đã chạy

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo test -p vietcell-engine --test paste_special_scenarios
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo test -p vietcell-ui --test it -- paste_special documented
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo clippy -p vietcell-engine --test paste_special_scenarios -- -D warnings
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo clippy -p vietcell-ui --test it -- -D warnings
cargo fmt -p vietcell-engine -p vietcell-ui -- --check
```

Clippy (`-D warnings`) và rustfmt: sạch. Các test biên dịch được.

## Kịch bản → test → kết quả hiện tại

Tệp engine: `crates/engine/tests/paste_special_scenarios.rs`.
Tệp giao diện: `crates/ui/tests/it/paste_special.rs` (đăng ký trong `crates/ui/tests/it/main.rs`,
được nêu tên trong `docs/interface-testing.md`).

| # | Requirement / Scenario | Test | Kết quả | Lý do thất bại hiện tại |
|---|---|---|---|---|
| 1 | Paste special selects what is pasted / Values only drops formulas | `scenario_values_only_drops_formulas` (engine) | ĐỎ | `command `edit.pasteSpecial` is not registered in the workbook registry` |
| 2 | … / Transpose turns rows into columns | `scenario_transpose_turns_rows_into_columns` (engine) | ĐỎ | như trên |
| 3 | … / Arithmetic paste combines with the destination | `scenario_arithmetic_paste_combines_with_the_destination` (engine) | ĐỎ | như trên |
| 4 | … / Skip-blanks leaves destinations alone | `scenario_skip_blanks_leaves_destinations_alone` (engine) | ĐỎ | như trên |
| 5 | Hộp thoại Dán đặc biệt… / Dán chỉ giá trị bằng bàn phím | `paste_special_values_by_keyboard_drops_the_formula` (UI) | ĐỎ | Ctrl+Alt+V không mở hộp thoại: không có lựa chọn "Giá trị" mới xuất hiện (`left: None, right: Some(true)`) |
| 6 | … / Hoàn tác một lần trả lại toàn bộ vùng | `scenario_one_undo_restores_the_whole_multiplied_range` (engine) | ĐỎ | lệnh chưa đăng ký (như #1) |
| 7 | … / Chưa sao chép gì | `paste_special_with_nothing_copied_changes_no_cell_and_reports` (UI) | ĐỎ | Ctrl+Alt+V không báo gì: không có outcome bị từ chối và không có thông báo chứa "để dán" (`last outcome: None`) |
| 7b | … / Chưa sao chép gì (đối ứng ở tầng lệnh) | `scenario_nothing_copied_changes_no_cell_and_reports` (engine) | ĐỎ | lệnh chưa đăng ký (như #1) |
| 8 | Nguồn văn bản từ ứng dụng khác… / Văn bản từ ứng dụng khác | `paste_special_from_another_applications_text_offers_only_values` (UI) | ĐỎ | không có hộp thoại: "Giá trị" không xuất hiện (`left: None, right: Some(true)`) |
| 8b | … / Văn bản từ ứng dụng khác (đối ứng ở tầng lệnh) | `scenario_text_from_another_application_pastes_values_only` (engine) | ĐỎ | lệnh chưa đăng ký (như #1) |

Mọi test engine chạy hết phần chuẩn bị (nhập công thức và kiểm tra giá trị tính ra, `edit.copy`,
clipboard nội bộ có/không có) rồi mới thất bại ở bước gọi `edit.pasteSpecial`, nên phần chuẩn bị
đã được kiểm chứng là đúng. Các test có khẳng định phủ định (không ô nào đổi, không có bước hoàn
tác) đều phải qua bước kiểm tra lệnh đã đăng ký trước, nên không thể "xanh" nhờ lệnh bị từ chối vì
không tồn tại. Các test UI đều thất bại ở một kiểm tra khẳng định (lựa chọn mới xuất hiện / có báo
cáo), không phải ở một kiểm tra vắng mặt.

## Giả định (để người cài đặt căn chỉnh)

Spec không cố định tên tham số hay nhãn giao diện; các giả định sau lấy từ proposal hoặc là lựa
chọn hiển nhiên. Test tra tên tham số trong schema của lệnh theo danh sách ứng viên và **báo lỗi
rõ ràng** nếu không có tham số nào khớp (không âm thầm bỏ qua).

Tầng lệnh (`edit.pasteSpecial`):
- Biến thể dán: một trong các tham số `what` | `paste` | `kind` | `mode`. Nếu là `Choice`, giá trị
  được khớp không phân biệt hoa thường: "chỉ giá trị" = `values` (hoặc `value`), "chỉ định dạng"
  = `formats` (hoặc `format`).
- Phép toán: `operation` | `op`, với `add` và `multiply`.
- Đổi chiều: `transpose`; bỏ qua ô trống: `skipBlanks` | `skip_blanks` | `skipBlank`; cả hai nhận
  giá trị logic `true`.
- Khi không truyền biến thể (test transpose, phép toán, bỏ qua ô trống), mặc định là dán tất cả
  ("All" như Excel), nên tham số biến thể không được là bắt buộc.
- Văn bản từ clipboard hệ thống được truyền qua tham số `text`, giống `edit.paste` hiện nay.
  Với nguồn chỉ là văn bản: biến thể "chỉ định dạng" bị từ chối (outcome không hoàn tất, không ô
  nào đổi, không thêm bước hoàn tác); biến thể "chỉ giá trị" dán "1\t2" thành A1=1, B1=2.
- Khi cả clipboard nội bộ và `text` đều trống: outcome không hoàn tất, sổ tính không đổi, không
  thêm bước hoàn tác, và thông báo tiếng Việt không rỗng (không kiểm tra câu chữ cụ thể).
- Dán đặc biệt nguồn nội bộ được đặt tại ô hiện hoạt của vùng chọn (như `edit.paste`).

Giao diện:
- Phím tắt: `Ctrl+Alt+V` (gửi bằng `Modifiers::COMMAND | Modifiers::ALT` + `Key::V`).
- Nhãn lựa chọn trong hộp thoại đúng như spec viết: "Giá trị" và "Định dạng". Vì ribbon đã có
  một điều khiển tên "Định dạng", test chỉ xét các nút mang nhãn đó **xuất hiện sau khi** mở hộp
  thoại (so sánh id trong cây trợ năng trước/sau), và chỉ xét điều khiển (bỏ qua nút có vai trò
  `Role::Label`, tức chữ tĩnh như tiêu đề mục).
- "Giá trị" chọn được bằng một cú nhấp trực tiếp (ví dụ radio button), không nằm trong combo box
  cần mở trước.
- Nút xác nhận tên "Áp dụng" (bản dịch của `Apply`, như các hộp thoại khác) hoặc "OK"; test focus
  nút đó rồi nhấn Enter.
- Sao chép A1 bằng nút ribbon "Sao chép" (Copy); trong kịch bản nguồn nội bộ, không có sự kiện
  `Event::Paste` nào được gửi.
- Nguồn văn bản ngoài: sau Ctrl+Alt+V, host trả lời yêu cầu đọc clipboard bằng
  `egui::Event::Paste("1\t2")` ở khung hình kế tiếp (cùng cách test `reaches_edit_paste` mô
  phỏng). Lưu ý cho người cài đặt: với egui-winit thật, Ctrl+Alt+V cũng có thể sinh
  `Event::Paste` vì có Ctrl+V; hộp thoại phải nhận văn bản này thay vì để nó bị dán thẳng.
  Test khẳng định A1/B1 vẫn trống sau khi mở hộp thoại.
- "Lý do" của "Định dạng" bị khóa: chấp nhận hoặc `description` trợ năng không rỗng trên nút đó,
  hoặc một dòng chữ tĩnh mới (`Role::Label`/`Tooltip`/`Paragraph`, hiện sẵn hay khi rê chuột) chứa
  cả "không" và "định dạng" (ý "nguồn không có định dạng") mà trước khi mở hộp thoại chưa có. Một
  lựa chọn khác như "Định dạng số" là điều khiển nên không được tính là lý do.
- "Chưa sao chép gì": không gửi `Event::Paste` (clipboard hệ thống trống). Chấp nhận báo cáo là
  một outcome lệnh không hoàn tất (`Shell::last_outcome`) hoặc một dòng chữ tĩnh **mới** (trước
  khi nhấn chưa có) chứa "để dán".

## Phần chưa được phủ

Các câu SHALL không có scenario nên chưa có test (đề nghị bổ sung scenario nếu cần nghiệm thu):
- Mở hộp thoại từ menu chuột phải của lưới.
- Mở hộp thoại từ nút ở nhóm Clipboard của tab Home (nút mũi tên dưới "Dán").
- "Mỗi lựa chọn trong hộp thoại SHALL chạy lệnh `edit.pasteSpecial` với đúng tham số đã chọn" —
  chỉ được phủ gián tiếp cho "Giá trị".
- Các biến thể chỉ công thức, chỉ định dạng (nguồn nội bộ), chỉ định dạng số, chỉ kiểm tra dữ
  liệu, chỉ độ rộng cột, tất cả trừ viền, dán liên kết; phép trừ và chia — requirement có nêu
  nhưng không có scenario.

## Ghi chú khác

- `documented::every_test_in_this_suite_is_named_in_the_document` đã **đỏ sẵn trên commit gốc**
  vì nhiều test UI có từ trước chưa được nêu tên trong `docs/interface-testing.md` (ví dụ
  `ctrl_b_toggles_bold`, `right_clicking_a_cell_opens_a_menu_with_insert_and_delete_row`, …).
  Ba test UI mới của change này không nằm trong danh sách thiếu đó (đã được ghi trong mục
  "Paste special (independent QA scenarios)"). `nothing_listed_as_hand_checked_has_an_automated_test`
  vẫn xanh.
- Brief nhắc tới `crates/engine/tests/qa_common/mod.rs`, nhưng tệp này không tồn tại; các helper
  được viết ngay trong tệp test theo phong cách của `auditing_scenarios.rs`.
- Người cài đặt không được sửa hay vô hiệu hóa các test này; nếu một giả định ở trên sai, hãy
  báo lại để phiên kiểm thử độc lập điều chỉnh.
