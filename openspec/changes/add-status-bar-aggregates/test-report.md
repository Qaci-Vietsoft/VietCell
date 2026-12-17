# Báo cáo kiểm thử độc lập: add-status-bar-aggregates

Tác giả: phiên kiểm thử độc lập (agent), không phải người cài đặt. Đầu vào duy nhất là
`proposal.md` và delta `specs/ui/application-shell/spec.md` (bản đã duyệt G1). Không đọc
`tasks.md`, `design.md` hay lịch sử nhánh khác. Mã UI chỉ được đọc để biết cách điều khiển
harness (chọn ô, đặt locale, nhập giá trị).

Giai đoạn: **trước khi cài đặt (red)**. Kết quả dưới đây chưa phải kết quả QA được chấp nhận.
Cần chạy lại trên bản đã build sau khi cài đặt, và người duyệt phải xem lại bằng chứng.

## Phiên bản được kiểm thử

- Commit gốc: `5f3fe86` (`docs: record G1 approval for add-status-bar-aggregates`), nhánh
  `add-status-bar-aggregates`. Các test được thêm trong commit
  `test: independent scenario tests for add-status-bar-aggregates (red before implementation)`.
- Máy chạy: Windows 11, profile test `optimized + debuginfo` của workspace.

## Lệnh chạy

```sh
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo test -p vietcell-ui --test it -- status_aggregates
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo clippy -p vietcell-ui --tests -- -D warnings
cargo fmt -p vietcell-ui
```

Clippy với `-D warnings` và `cargo fmt` đều sạch.

## Scenario, test và kết quả hiện tại

Tất cả nằm trong `crates/ui/tests/it/status_aggregates.rs`.

| Scenario (delta) | Test | Kết quả hiện tại | Lý do thất bại |
|---|---|---|---|
| Bật thêm Lớn nhất và giữ sau khi mở lại | `enabling_maximum_from_the_status_menu_survives_reopening_the_application` | FAILED (red) | Process con đầu tiên (`phase enable`): `aggregate label absent: the status bar does not show "Đếm: 2" to right-click; it shows []`. Thanh trạng thái chưa hiện tổng hợp nào nên không có chỗ để mở menu chuột phải. |
| Tắt Tổng | `turning_sum_off_hides_it_and_keeps_average_and_count` | FAILED (red) | Như trên: chưa có "Đếm: 2" để nhấp chuột phải. |
| Vùng có cả số và chữ theo vi-VN | `a_mixed_range_under_vi_vn_shows_average_count_and_sum_in_vietnamese_notation` | FAILED (red) | `aggregate label absent: the status bar must show "Trung bình: 617,25" for A1:A3; it shows []` |
| (Requirement "Số SHALL được định dạng theo locale đang dùng", ngoài ví dụ vi-VN) | `aggregate_numbers_follow_the_locale_in_use_not_a_fixed_notation` | FAILED (red) | `aggregate label absent: under en-US the status bar must show "Trung bình: 617.25"; it shows []` |
| Chỉ có chữ thì chỉ hiện Đếm | `a_text_only_range_shows_only_the_count` | FAILED (red) | `aggregate label absent: two non-empty text cells must show "Đếm: 2": []` |
| Một ô thì không hiện tổng hợp | `a_single_cell_selection_shows_no_aggregates` | FAILED (red) | Phần đối chứng: `a two-number selection must show aggregates, or the single-cell check below proves nothing: []`. Thiếu đối chứng thì test này sẽ qua sai khi chưa cài đặt. |
| Chọn cả cột | `selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds` | FAILED (red) | `aggregate label absent: the whole of column A must sum to its five numbers, "Tổng: 15,5": []`. Chưa tới bước đo thời gian. |

Mọi lần thất bại đều đúng lý do: không có nhãn tổng hợp. Các bước dựng dữ liệu đều đã qua:
locale, giá trị ô (ví dụ `234,5` thành số 234,5) và vùng chọn (A1:A3, cả cột A tới hàng
1.048.576) đều có assert riêng trước bước kiểm tra chính.

Test thêm `aggregate_numbers_follow_the_locale_in_use_not_a_fixed_notation` không phải một
scenario trong delta. Nó lấy từ câu requirement "Số SHALL được định dạng theo locale đang dùng",
để chặn cách cài đặt viết cứng định dạng vi-VN. Người duyệt có thể bỏ test này nếu thấy vượt
phạm vi.

## Giả định (người cài đặt cần khớp hoặc báo lại QA)

1. **Chữ hiển thị**: mỗi phép là một nhãn riêng dạng `<Tên>: <số>`, với `Tên` là một trong
   "Trung bình", "Đếm", "Đếm số", "Nhỏ nhất", "Lớn nhất", "Tổng". Dấu hai chấm theo sau là một
   khoảng trắng, đúng như chữ trong delta: "Trung bình: 617,25", "Đếm: 3", "Tổng: 1.234,5",
   "Lớn nhất: 8". Test đọc nhãn từ cây accessibility, ở cả `value` (egui đặt chữ của
   `Role::Label` vào đây) lẫn `label`. Nếu chữ bị tách thành hai nhãn ("Tổng:" và "1.234,5")
   thì test sẽ thất bại.
2. **Định dạng số**: dạng General, không thêm số 0 cuối: "Trung bình: 20" chứ không phải
   "20,00"; "Tổng: 15,5"; "Tổng: 150". Dưới en-US là "Tổng: 1,234.5" và "Trung bình: 617.25".
3. **Menu chuột phải**: nhấp chuột phải vào chính một nhãn tổng hợp trên thanh trạng thái (test
   dùng "Đếm: 2") sẽ mở menu. Mục trong menu mang đúng tên phép: "Lớn nhất", "Tổng"; test tìm
   theo tên accessibility hoặc value khớp chính xác. Bấm vào mục là bật/tắt phép đó; sau đó test
   nhấn Escape để đóng menu.
4. **Lưu lựa chọn và mô phỏng mở lại**: không có sẵn cơ chế cài đặt ứng dụng hay seam khởi động
   lại trong bộ test UI. Seam gần nhất đã dùng là hai process con chạy lần lượt, chung một thư
   mục hồ sơ người dùng tạm (biến `VIETCELL_STATUS_AGGREGATES_PHASE` chọn bước):
   - Process 1 (`enable`): dựng shell bằng `Shell::from_session_with_assistant` (constructor mà
     `apps/vietcell` dùng), bật "Lớn nhất", gọi `eframe::App::on_exit` (đường đóng ứng dụng
     thật), rồi thoát.
   - Process 2 (`reopen`): mở lại từ đầu, chọn A1:A2 và phải thấy "Lớn nhất: 8".

   Hai process chỉ chung thư mục hồ sơ, nên lựa chọn chỉ giữ trong bộ nhớ (kể cả `static`
   toàn process) không thể làm test này qua.
   - Mỗi test chạy trong process con. Các biến `APPDATA`, `LOCALAPPDATA`, `XDG_CONFIG_HOME`,
     `XDG_DATA_HOME`, `HOME`, `USERPROFILE` của process con trỏ vào một thư mục tạm mới. Nếu cài
     đặt lấy thư mục từ các biến này, lựa chọn đã lưu sẽ không lọt sang test khác hay vào cài đặt thật của người chạy test (theo mẫu
     `headless.rs`, vì `set_var` trong process là `unsafe`, workspace cấm).
   - **Giới hạn cần người cài đặt biết**: test giả định cài đặt nằm dưới thư mục cấu hình nền
     tảng, lấy từ các biến môi trường trên (như `vietcell_assist` đang làm). Có ba cách cài đặt
     khiến test này không quan sát được việc lưu:
     - Đọc thư mục qua API hệ điều hành bỏ qua biến môi trường (ví dụ `dirs` trên Windows). Khi
       đó còn ghi vào cài đặt thật của máy chạy test.
     - Chỉ nạp cài đặt trong `Shell::new`.
     - Lưu qua `eframe::Storage` (`App::save`). Harness không có storage này.

     Nếu chọn cách khác, cần một seam kiểm thử tương đương. Phiên QA (không phải người cài đặt)
     sẽ chỉnh test cho khớp seam đó.
5. **Locale**: test đặt locale rõ ràng bằng `data.setLocale` thay vì dựa vào `LC_ALL`/`LANG`.
   Với en-US, giá trị được nhập trước dưới vi-VN rồi mới đổi locale, vì `cell.set` vẫn đọc
   `234.5` thành chữ khi locale là en-US.
6. **Chọn vùng**: nhấp "Ô A1" rồi Shift+Mũi tên xuống. Chọn cả cột: nhấp tiêu đề "Cột A".
7. **Ngưỡng 50 ms**: đo phần thời gian thêm của 3 frame ngay sau khi nhấp tiêu đề cột, so với 3
   frame thường (chọn một ô trống C1). Lấy trial tốt nhất trong 3 trial, vì các test khác chạy
   song song chỉ có thể làm chậm thêm. Mức nền đo được trước khi cài đặt: phần thêm khoảng
   **5–11 ms** (frame cột 7–17 ms, frame thường 2–6 ms), còn khoảng 40 ms cho phép tính tổng
   hợp. Ngưỡng chính là 50 ms của spec, test không nới thêm.

## Kết quả khác trong lúc chạy (có từ trước, không do change này)

`documented::every_test_in_this_suite_is_named_in_the_document` đã thất bại ở commit gốc
`5f3fe86`. `docs/interface-testing.md` chưa nêu khoảng 170 test có sẵn (ví dụ
`clicking_a_column_header_selects_the_whole_column`, các test `reaches_*`). Bảy test mới đều đã
được thêm vào tài liệu, ở mục "Asserted on the status bar's selection aggregates", và không có
trong danh sách thiếu. Đây là nợ có từ trước, cần ghi vào sổ lỗi; change này không sửa nó.

## Việc còn lại

- Chạy lại toàn bộ `status_aggregates` trên bản đã cài đặt (verify sau build) và cập nhật bảng
  trên với kết quả, commit và số đo thời gian thực tế.
- Người duyệt xem bằng chứng QA. Báo cáo này chưa phải bằng chứng chấp nhận.
