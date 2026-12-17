# Báo cáo kiểm thử (QA RED Baseline) — `add-go-to-special`

- **Trạng thái hiện tại:** **RED (trước khi cài đặt)**. Mọi test theo scenario đều biên dịch được và
  đều thất bại ở đúng bước đi tới / đi tới mục đặc biệt vì lệnh chưa được đăng ký hoặc giao diện
  chưa có hộp thoại/nút.
- **Bản build đã kiểm (commit):** `f29b1217290f8eec01efe9032f6cedd10d0ece81` (nhánh
  `add-go-to-special`, sau ghi nhận G1).
- **Hệ điều hành / toolchain:** Windows 11 (`x86_64-pc-windows-msvc`), `rustc 1.100.1`.
- **Thời điểm chạy:** `2026-12-17 08:39 +07:00`.
- **Đầu vào duy nhất:** `proposal.md` và `specs/engine/editing-operations/spec.md` của change này.
  Không đọc `tasks.md`, `design.md` hay lịch sử nhánh khác.
- **Người/agent kiểm:** agent kiểm thử độc lập (phiên riêng). Kết quả này là baseline RED, chưa
  phải QA được chấp nhận; cần người duyệt chéo xem lại.

## Lệnh đã chạy

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo test -p vietcell-engine --test goto_scenarios
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo test -p vietcell-cli --test it goto_automation
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo test -p vietcell-ui --test it goto::
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target cargo test -p vietcell-ui --test it documented
cargo clippy -p vietcell-engine --test goto_scenarios -- -D warnings   # sạch
cargo clippy -p vietcell-ui --test it -- -D warnings                   # sạch
cargo clippy -p vietcell-cli --test it -- -D warnings                  # sạch
```

Kết quả: engine `0 passed; 12 failed`; CLI `0 passed; 1 failed`; UI `0 passed; 4 failed`.

## File test

- `crates/engine/tests/goto_scenarios.rs` — tầng lệnh, qua `Session::execute`.
- `apps/vietcell-cli/tests/it/goto_automation.rs` (đăng ký trong `tests/it/main.rs`) — tự động hóa
  qua `vietcell_cli::open` + `vietcell_cli::script`, cùng đường chạy với `vietcell-cli script`.
- `crates/ui/tests/it/goto.rs` (đăng ký trong `tests/it/main.rs`) — giao diện với egui_kittest; bốn
  tên test đã được ghi vào `docs/interface-testing.md`.

## Bảng truy vết scenario

| Requirement | Scenario | Tên test | Kết quả hiện tại | Lý do |
|---|---|---|---|---|
| Đi tới một ô, vùng hoặc tên vùng | Đi tới tên vùng trên trang tính khác | `scenario_go_to_a_name_on_another_sheet_activates_that_sheet_and_selects_the_range` (engine) | Không đạt (RED) | `edit.goTo is not registered yet` |
| | | `ctrl_g_goes_to_a_name_on_another_sheet` (UI, Ctrl+G) | Không đạt (RED) | `edit.goTo is not registered yet, so there is no go-to dialog` |
| Đi tới một ô, vùng hoặc tên vùng | Đi tới ô bằng F5 | `scenario_go_to_a_cell_makes_it_the_active_cell` (engine) | Không đạt (RED) | `edit.goTo is not registered yet` |
| | | `f5_goes_to_x200_and_scrolls_the_grid_to_it` (UI, F5 + cuộn lưới) | Không đạt (RED) | `edit.goTo is not registered yet, so there is no go-to dialog` |
| Đi tới một ô, vùng hoặc tên vùng | Đích không tồn tại | `scenario_go_to_an_unknown_name_is_refused_and_keeps_the_selection` (engine) | Không đạt (RED) | `edit.goTo is not registered yet` |
| | | `ctrl_g_to_an_unknown_name_keeps_the_selection_and_reports_it` (UI) | Không đạt (RED) | `edit.goTo is not registered yet, so there is no go-to dialog` |
| Đi tới mục đặc biệt chọn các ô theo loại | Chọn mọi ô trống trong bảng | `scenario_blanks_inside_the_selection_select_exactly_a3_and_b2` (engine) | Không đạt (RED) | `edit.goToSpecial is not registered yet` |
| | | `home_go_to_special_blanks_selects_exactly_a3_and_b2` (UI, nút ở Home) | Không đạt (RED) | `the Home tab has no "Đi tới mục đặc biệt" button` |
| Đi tới mục đặc biệt chọn các ô theo loại | Chọn ô công thức trên cả trang tính | `scenario_formulas_from_a_single_cell_selection_search_the_used_range` | Không đạt (RED) | `edit.goToSpecial is not registered yet` |
| Đi tới mục đặc biệt chọn các ô theo loại | Không có ô nào khớp | `scenario_no_error_cells_keeps_the_selection_and_reports_nothing_found` | Không đạt (RED) | `edit.goToSpecial is not registered yet` |
| Đi tới mục đặc biệt chọn các ô theo loại | Ô cuối cùng đã dùng | `scenario_last_cell_is_the_farthest_used_row_and_column` | Không đạt (RED) | `edit.goToSpecial is not registered yet` |
| Đi tới mục đặc biệt chọn các ô theo loại | Chạy từ tự động hóa | `goto_automation::scenario_automation_go_to_special_blanks_reports_the_selected_areas` (CLI) | Không đạt (RED) | `Không có lệnh edit.goToSpecial` |

Test thêm theo câu chữ của requirement (không phải scenario riêng):

| Requirement | Nội dung | Tên test | Kết quả hiện tại | Lý do |
|---|---|---|---|---|
| Đi tới một ô, vùng hoặc tên vùng | Vùng có tên trang tính kích hoạt trang đó | `requirement_go_to_a_sheet_qualified_range_activates_the_sheet` | Không đạt (RED) | `edit.goTo is not registered yet` |
| Đi tới mục đặc biệt | Hằng số | `requirement_constants_select_values_but_not_formulas_or_blanks` | Không đạt (RED) | `edit.goToSpecial is not registered yet` |
| Đi tới mục đặc biệt | Ô lỗi (có khớp) | `requirement_errors_select_cells_holding_an_error` | Không đạt (RED) | `edit.goToSpecial is not registered yet` |
| Đi tới mục đặc biệt | Ô có ghi chú | `requirement_notes_select_cells_carrying_a_note` | Không đạt (RED) | `edit.goToSpecial is not registered yet` |
| Đi tới mục đặc biệt | Vùng dữ liệu hiện tại | `requirement_current_region_selects_the_data_block_around_the_active_cell` | Không đạt (RED) | `edit.goToSpecial is not registered yet` |

Mọi bước chuẩn bị (đổi tên/thêm/kích hoạt trang tính, `formula.defineName` với
`='Tổng hợp'!$B$2:$B$13`, `insert.note`, `selection.set`, `cell.set`) đều được khẳng định hoàn tất;
mọi panic đều nằm ở chốt kiểm tra lệnh đã đăng ký (engine: dòng 36 và 127 của
`goto_scenarios.rs`, đếm được 8 và 4), không ở bước chuẩn bị.

## Cách chống "xanh giả"

- Mọi lời gọi `edit.goTo` / `edit.goToSpecial` đi qua một helper kiểm tra lệnh có trong registry
  trước; nếu không, test dừng với thông báo "… is not registered yet". Nhờ đó hai scenario "vùng
  chọn không đổi" không thể đạt chỉ vì một lệnh lạ bị từ chối.
- Tham số được dựng bằng `ParamValues::from_text` theo schema của lệnh (như tự động hóa làm), nên
  `kind=blanks` chạy được dù `kind` khai báo là Choice hay Text.
- Vùng chọn được so như tập ô A1, không phụ thuộc thứ tự vùng con hay việc gộp ô kề nhau.
- Dữ liệu được đặt để phân biệt đúng/sai: ô trống: có D6 ngoài vùng chọn (vùng đã dùng có ô trống
  ngoài bảng); công thức: hằng số ở A1, B2, D6, E12 ngoài khối C5:D9; ô cuối: dữ liệu ở B40 và F3
  nên F40 tự nó trống; F5: kiểm tra trước rằng hàng 200 và ô X200 chưa được vẽ.

## Giả định (cần người duyệt xác nhận)

1. **Tham số của `edit.goTo`:** giả định tên là `reference`; nếu không có, test dùng tham số văn bản
   duy nhất của lệnh, rồi tới tham số bắt buộc duy nhất. Hộp thoại giao diện được giả định gắn nhãn
   ô nhập bằng nhãn dịch của tham số đó, như các hộp thoại lệnh khác.
2. **`edit.goToSpecial`:** tham số `kind` với giá trị `blanks`, `constants`, `formulas`, `errors`,
   `notes`, `currentRegion`, `lastCell` (theo proposal).
3. **"Hệ thống báo …":** không ghim câu chữ tiếng Việt. Với đích không hợp lệ: kết quả không hoàn
   tất và có thông báo không rỗng. Với "không tìm thấy ô nào": kết quả không phải `Done` trơn và có
   thông báo không rỗng (có thể là thất bại hoặc hoàn tất kèm cảnh báo). Cả hai đều kiểm vùng chọn
   (cả `Selection`) và nội dung sổ tính không đổi.
4. **Ô cuối cùng:** hiểu như Excel — giao của hàng đã dùng xa nhất và cột đã dùng xa nhất ("hàng 40
   và cột F"), kể cả khi ô đó trống.
5. **Vùng dữ liệu hiện tại:** khối dữ liệu liền kề quanh ô hiện tại, giới hạn bởi hàng/cột trống;
   khối tách rời (F8) không thuộc vùng.
6. **Ô hiện tại sau khi chọn nhiều vùng:** phải nằm trong một vùng con đã chọn (bất biến mà
   `selection.set` đã áp dụng); không ghim là ô nào.
7. **Ghi chú:** ô có ghi chú được đặt trong vùng đã dùng của dữ liệu (có E6) để không phụ thuộc vào
   việc vùng đã dùng có tính ghi chú hay không.
8. **Tự động hóa "giống giao diện":** so danh sách ô được nêu trong kết quả (dạng người đọc và dạng
   JSON `--json`) với vùng chọn thực của phiên — chính vùng chọn lưới hiển thị — và với {A3, B2}.
   Kết quả phải nêu đúng các ô đã chọn, không nêu ô nào khác.
9. **Nút ribbon:** proposal đặt "Đi tới mục đặc biệt..." trong nhóm Find & Select ở Home; test tìm
   nút có nhãn chứa "Đi tới mục đặc biệt", chọn "Ô trống" (hiện trực tiếp hoặc sau hộp chọn
   `kind`) rồi xác nhận bằng nút Áp dụng nếu có, nếu không thì Enter.

## Ghi chú khác

- `documented::every_test_in_this_suite_is_named_in_the_document` **đỏ vì nợ có sẵn**: mọi tên bị
  báo thiếu đều là test có từ trước change này (hơn 150 test UI chưa được ghi trong `docs/interface-testing.md`, ví dụ
  `ctrl_b_toggles_bold`, `reaches_view_zoom`). Bốn test mới của change này không nằm trong danh
  sách thiếu đó. `documented::nothing_listed_as_hand_checked_has_an_automated_test` đạt.
- Chưa kiểm được ở giai đoạn này (cần bản build có cài đặt): độ tự nhiên của nhãn tiếng Việt, đọc
  bằng trình đọc màn hình, hành vi hoàn tác (spec không nêu).
