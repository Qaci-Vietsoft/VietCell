# Scenario test viết trước cài đặt: fix-checkbox-on-number-cell-display (RT-EDIT-14)

> Đây là bằng chứng của **agent kiểm thử độc lập**, không phải QA đã được chấp nhận. PIC chưa đọc
> các test này. Change **chưa có G1** (chưa có phê duyệt của người cho proposal/delta), nên mọi kết
> quả dưới đây chỉ là kiểm tra tạm (provisional).

- Ngày chạy: 30/12/2026, Windows 11, `rustc 1.100.1`.
- Commit gốc khi viết test: `ba9bdb4164ee327e685d4b41e70c43993b4804d6` (nhánh
  `fix-checkbox-on-number-cell-display`, chưa có code sửa lỗi).
- Đầu vào agent đã đọc: `proposal.md`, delta
  `specs/model/conditional-formatting-and-validation/spec.md`, test có sẵn trong
  `crates/engine/tests/` và `crates/ui/tests/it/` (harness `egui_kittest`, `support/mod.rs`, test ô
  chọn có sẵn trong `insert.rs`), chữ ký tham số của `insert.checkbox`, `cell.toggleCheckbox`,
  `file.exportCsv`, và tên trợ năng mà lưới đặt cho ô (`Ô A1`, `Ô chọn A1`). Không đọc `design.md`,
  `tasks.md`, diff hay ghi chú của agent cài đặt.
- Tệp test (sha256):
  - `crates/engine/tests/fix_checkbox_on_number_cell_display_scenarios.rs`:
    `ee1e864b00d8b6306932fc60c97f2d944a08e2c414835bb45afa85f3830dfc56`
  - `crates/ui/tests/it/fix_checkbox_on_number_cell_display_scenarios.rs`:
    `7372d35e5548764d0dc9a5f7125212bb167ec68633bdcf6973178a4afbc329b8`
  - `crates/ui/tests/it/main.rs` (chỉ thêm `mod fix_checkbox_on_number_cell_display_scenarios;`):
    `494ecf066f39c76fbd21f4f920432d4fe178d45eb3bf677f5525fd0c2864650f`

## Scenario ↔ test

| Scenario (delta) | Test | Kết quả trước cài đặt |
|---|---|---|
| Ô chọn trên ô có số và văn bản xuất ra đúng giá trị | engine `scenario_o_chon_tren_o_co_so_va_van_ban_xuat_ra_dung_gia_tri` | Đỏ |
| Ô chọn trên ô có số thập phân và số âm hiển thị theo General | engine `scenario_o_chon_tren_o_co_so_thap_phan_va_so_am_hien_thi_theo_general` | Đỏ |
| Ô chọn giữ TRUE/FALSE không đổi cách hiển thị (phần CSV) | engine `scenario_o_chon_giu_true_false_khong_doi_cach_hien_thi_khi_xuat` | **Đạt ngay** (giữ hồi quy) |
| Ô chọn giữ TRUE/FALSE không đổi cách hiển thị (phần lưới, trình đọc màn hình) | ui `fix_checkbox_on_number_cell_display_scenarios::scenario_o_chon_giu_true_false_khong_doi_cach_hien_thi_tren_luoi` | **Đạt ngay** (giữ hồi quy) |
| Lưới hiện số thay cho hộp kiểm trên ô chọn có số | ui `fix_checkbox_on_number_cell_display_scenarios::scenario_luoi_hien_so_thay_cho_hop_kiem_tren_o_chon_co_so` | Đỏ |

Cách kiểm:

- Sổ mới, `data.setLocale locale=vi-VN`; đặt ô chọn bằng `selection.set` + `insert.checkbox` (như
  nút Chèn → Ô chọn). Xuất bằng `file.exportCsv delimiter=semicolon`, đọc lại tệp với
  `vietcell_io::text::read` (mọi cột là văn bản).
- Scenario 2: "giống hệt khi xuất hai ô đó với định dạng General" được kiểm bằng cách xuất cùng dữ
  liệu ở một sổ khác **không** có ô chọn rồi so từng trường.
- Lưới: phiên được dựng bằng lệnh rồi mở trong `Shell` dưới `egui_kittest`. "Báo cho trình đọc màn
  hình" đọc từ cây trợ năng: ô chọn TRUE phải là nút `CheckBox` tên `Ô chọn C1` với trạng thái
  `Toggled::True`; ô A1 giữ 10 không được có nút `CheckBox` nào nêu A1, và phải có nút `Cell`
  `Ô A1`. "Ô A1 hiện chữ 10" đọc từ các hình chữ (text shape) mà khung hình đã vẽ có tâm nằm trong
  hình chữ nhật của `Ô A1` (tránh nhầm với số hàng `10` ở tiêu đề hàng).
- Kiểm tra cách đọc chữ đã vẽ: agent chạy tạm một test dò (không commit) trên ô thường A1 = 10 không
  có ô chọn; test dò đạt, tức là cách đọc chữ trong ô hoạt động, và kết quả đỏ của scenario 4 không
  do lỗi dựng test.

## Lệnh đã chạy và kết quả

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-d \
  cargo test -p vietcell-engine --test fix_checkbox_on_number_cell_display_scenarios
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-d \
  cargo test -p vietcell-ui --test it fix_checkbox_on_number_cell_display_scenarios
```

Engine: biên dịch được, `1 passed; 2 failed`:

```
scenario_o_chon_tren_o_co_so_va_van_ban_xuat_ra_dung_gia_tri:
  A1 must not show the checkbox marker as a number format: "c0eckbox"
scenario_o_chon_tren_o_co_so_thap_phan_va_so_am_hien_thi_theo_general:
  a checkbox cell holding a number exports exactly as General
  left: ("c12eckbox", "")   right: ("1234,5", "-3")
```

UI: biên dịch được, `1 passed; 1 failed` (366 test khác bị lọc):

```
scenario_luoi_hien_so_thay_cho_hop_kiem_tren_o_chon_co_so:
  A1 holds 10, so it must not be announced as a checkbox: ["Ô chọn A1"]
```

Kết quả đỏ khớp mô tả lỗi RT-EDIT-14 (`c0eckbox`; ô có số bị báo là ô chọn). Ghi thêm: với B2 = -3,
bản xuất hiện nay ghi trường **rỗng**, không chỉ sai chữ.

## Cần người xem

- Scenario 3: "lưới vẽ C1 là hộp kiểm đã chọn": test chỉ kiểm cây trợ năng (CheckBox, đã chọn), không
  kiểm hình vẽ hộp kiểm. Người xem cần nhìn lưới.
- Scenario 4: test kiểm có chữ `10` trong ô A1 và không có nút trợ năng ô chọn; việc "không vẽ hộp
  kiểm" (hình) cần người nhìn lưới xác nhận.
- Requirement nêu thêm "sao chép, in"; delta không có scenario cho hai đường này nên không có test.

## Câu hỏi cho PIC

1. Requirement đòi hiển thị đúng ở "sao chép, in" nhưng không có scenario nào cho hai đường đó. PIC có
   muốn thêm scenario để kiểm được không?
