# Báo cáo kiểm thử độc lập: add-autofit-rows-columns

Người viết: agent kiểm thử độc lập (phiên riêng, không phải agent triển khai).
Đầu vào duy nhất: `proposal.md` và `specs/ui/grid-view/spec.md` của change này, đọc sau ghi nhận G1
(commit `7402267`). Agent không đọc `tasks.md`, `design.md` hay lịch sử triển khai. Mã UI chỉ được
đọc để điều khiển harness: vị trí tiêu đề, vùng biên ±4 px, cách đặt chữ trong ô và nhãn menu.

Trạng thái: **ĐỎ trước khi triển khai**, như yêu cầu. Đây chưa phải kết quả QA đã chấp nhận. Sau
khi triển khai, cần chạy lại trên revision đã build và một người phải xem xét bằng chứng.

## Revision đã kiểm thử

- Mã sản phẩm: `7402267e407e275d7581d03825881fd0a3c78c33` (nhánh `add-autofit-rows-columns`,
  chưa có phần triển khai).
- Các test nằm trong commit
  `test: independent scenario tests for add-autofit-rows-columns (red before implementation)`.

## Lệnh chạy

```
CARGO_TARGET_DIR=<shared target> cargo test -p vietcell-engine --test autofit_scenarios
CARGO_TARGET_DIR=<shared target> cargo test -p vietcell-ui --test it -- autofit documented
CARGO_TARGET_DIR=<shared target> cargo clippy -p vietcell-ui -p vietcell-engine --tests -- -D warnings   # sạch
```

## Kịch bản → test → kết quả hiện tại

| Kịch bản (spec) | Test | Hiện tại | Lý do đỏ |
|---|---|---|---|
| Cột vừa khít chữ dài nhất | `ui: autofit::double_clicking_a_column_boundary_fits_its_longest_text` | ĐỎ | Sau khi nhấn đúp biên B, cột B vẫn 64 px; cần 168,4 px (chưa có autofit khi nhấn đúp) |
| Áp cho nhiều cột được chọn | `ui: autofit::double_clicking_a_selected_column_boundary_fits_every_selected_column_to_its_own_text` | ĐỎ | Đã chọn được A:C; cột A vẫn 64 px, cần 123,7 px |
| Cột trống trở về độ rộng chuẩn | `ui: autofit::double_clicking_an_empty_column_boundary_restores_the_standard_width` | ĐỎ | Cột D vẫn 192 px, mong đợi 64 px |
| Văn bản cực dài bị giới hạn (chuột) | `ui: autofit::double_clicking_a_column_of_5000_characters_clamps_to_the_maximum_width` | ĐỎ | Cột E vẫn 64 px, mong đợi 1785 px |
| Văn bản cực dài bị giới hạn (lệnh) | `engine: column_format_autofit_of_5000_characters_is_clamped_to_the_documented_maximum` | ĐỎ | `parameter autofit: not declared by this command` |
| Hàng vừa khít chữ ngắt dòng có dấu | `ui: autofit::double_clicking_a_row_boundary_fits_three_wrapped_lines_with_stacked_diacritics` | ĐỎ | Hàng 1 vẫn vẽ cao 20 px, cần 64,3 px |
| Vừa khít từ dòng lệnh | `engine: column_format_autofit_from_the_command_line_widens_beyond_standard_and_succeeds` | ĐỎ | `parameter autofit: not declared by this command` |
| Hoàn tác vừa khít (từ ribbon) | `ui: autofit::reaches_home_autofit_column_width_and_undoes_it_in_one_step` | ĐỎ | Home > Định dạng chưa có mục "Tự động vừa khít độ rộng cột" |
| Hoàn tác vừa khít (mức lệnh) | `engine: one_undo_restores_the_width_before_a_command_autofit` | ĐỎ | Bước thiết lập `size=100` chạy được; lệnh autofit bị từ chối vì chưa khai báo `autofit` |
| Requirement: `row.format` nhận `autofit` | `engine: row_format_accepts_autofit_and_fits_a_wrapped_multi_line_row` | ĐỎ | `parameter autofit: not declared by this command` |
| Requirement: ribbon có "Tự động vừa khít chiều cao hàng" | `ui: autofit::reaches_home_autofit_row_height` | ĐỎ | Menu chưa có mục này |
| Đối chứng dương cho thao tác nhấn đúp của harness | `ui: autofit::double_clicking_a_cell_still_opens_the_editor` | XANH | Harness gửi được một lần nhấn đúp mà egui nhận ra, và hành vi nhấn đúp ô sẵn có vẫn mở trình sửa |

Mọi test đỏ đều dừng ở assertion của kịch bản, sau khi bước thiết lập và điều kiện ban đầu đã đạt.
Không test nào hỏng vì helper. Helper nhấn đúp kiểm tra
`button_double_clicked` trước khi đọc kết quả.

## Giả định và đại lượng thay thế

1. **"Hiện trọn, không bị cắt hay tràn sang C" của cột.** Độ rộng cột phải
   ≥ độ rộng chữ dàn trang + 2 × 2 pt lề trong ô (2/0,75 px mỗi bên). Độ rộng chữ lấy từ hợp của
   hộp dàn trang và hộp mực của galley egui. Galley dùng font harness đã cài, cỡ `font.size / 0,75`
   px, họ Proportional, giống cách lưới vẽ ô. Cho phép sai 0,5 px vì độ rộng cột làm tròn tới pixel.
2. **"Hàng đủ cao để cả ba dòng và các dấu hiện trọn".** Chiều cao hàng đã vẽ được đo bằng
   hình chữ nhật của nút accessibility "Hàng 1". Nó phải ≥ chiều cao hợp hộp dàn trang và hộp mực của
   ba dòng + 2 × lề trong ô. Cách đo này chấp nhận cả hai kiểu triển khai: lưu chiều cao cụ thể, hoặc
   xoá chiều cao để trở về tự co giãn.
   - Hiệu chuẩn: với cùng ô nhưng hàng không có chiều cao lưu sẵn, chiều cao tự động hiện tại của
     lưới là 71,4 px. Ngưỡng của test là 64,3 px, nên ngưỡng không chặt hơn cách app tự đo.
   - Hộp mực vượt lên trên hộp dàn trang 2 px. Phần này chính là dấu chồng của "Ở", "Ặ", "Ấ".
3. **Điều kiện ban đầu thêm cho kịch bản hàng.** Hàng chưa có chiều cao lưu sẵn đã tự giãn khi vẽ
   (cơ chế sẵn có). Nếu giữ nguyên, kịch bản sẽ xanh ngay cả khi chưa có gì được triển khai. Vì vậy
   test đặt hàng 1 về chiều cao chuẩn 20 px bằng `row.format size=20` rồi mới nhấn đúp.
4. **Độ rộng tối đa cho phép = `MAX_COLUMN_SIZE` = 1785 px.**
   - `docs/axis-formatting.md` ghi giới hạn này cho lệnh. Thao tác kéo biên trong UI cũng chặn ở
     1785. Giá trị này giữ độ rộng XLSX trong giới hạn 255 ký tự.
   - **Phát hiện cần người xem:** `Sheet::autofit_col` trong model chặn ở `MAX_COL_WIDTH` = 1787.
     Nếu dùng hàm này mà không sửa, kết quả là 1787 và hai test giới hạn sẽ đỏ.
5. **Kịch bản "Vừa khít từ dòng lệnh" chạy không có màn hình.** Test chỉ khẳng định điều spec nói:
   lệnh thành công và cột rộng hơn `default_col_width`. Lời gọi chỉ truyền `range=A:A` và
   `autofit=Logical(true)`, không truyền `size`.
6. **Kịch bản "Cột trống".** Kiểm tra độ rộng vẽ ra (`col_width`) bằng `default_col_width`.
   Việc trả `size` về `None` hay về 64 đều được chấp nhận.
7. **Kịch bản nhiều cột.** Mỗi cột phải chứa vừa chữ của chính nó. Độ rộng phải tăng theo độ dài
   chữ, A < B < C, để loại trường hợp đặt cả ba cột theo cột rộng nhất. Một lần hoàn tác phải trả cả
   ba cột về độ rộng chuẩn, theo yêu cầu "Mỗi lần vừa khít SHALL là một bước hoàn tác".
8. **Nhấn đúp trong harness.** `Harness::event` chạy một frame cho mỗi sự kiện, mỗi frame 0,25 s.
   Như vậy hai lần thả nút cách nhau quá ngưỡng 0,3 s của egui. Helper đưa bốn sự kiện nút vào cùng
   một frame và khẳng định egui nhận đó là nhấn đúp. Vị trí nhấn là cạnh phải hoặc cạnh dưới của nút
   tiêu đề "Cột X" / "Hàng N".
9. **Mục ribbon.** Test tìm mục trong menu Home > "Định dạng" theo đúng nhãn tiếng Việt của spec:
   "Tự động vừa khít độ rộng cột" và "Tự động vừa khít chiều cao hàng".

## Ghi chú khác

- `documented::every_test_in_this_suite_is_named_in_the_document` đã đỏ từ trước change này.
  Hơn 150 test hiện có chưa được nêu trong `docs/interface-testing.md`, ví dụ
  `clicking_a_column_header_selects_the_whole_column` trên `upstream/main`. Danh sách lỗi không có
  test nào của change này: cả 8 tên mới đã được thêm vào tài liệu.
  `nothing_listed_as_hand_checked_has_an_automated_test` xanh.
- Phần triển khai không được sửa, tắt hay bỏ qua các test này.
