# Scenario test viết trước cài đặt: fix-csv-import-keeps-date-format (RT-FILE-06)

> Đây là bằng chứng của **agent kiểm thử độc lập**, không phải QA đã được chấp nhận. PIC chưa đọc
> các test này. Change **chưa có G1** (chưa có phê duyệt của người cho proposal/delta), nên mọi kết
> quả dưới đây chỉ là kiểm tra tạm (provisional).

- Ngày chạy: 30/12/2026, Windows 11, `rustc 1.100.1`.
- Commit gốc khi viết test: `43efef1aced4d9e6fb852df06760cc4ca8397db0` (nhánh
  `fix-csv-import-keeps-date-format`, chưa có code sửa lỗi).
- Đầu vào agent đã đọc: `proposal.md`, delta `specs/io/delimited-text/spec.md`, test có sẵn trong
  `crates/engine/tests/` (cách dựng session, đọc ô, `vietcell_model::display`), chữ ký tham số
  công khai của `file.importCsv`, `file.open`. Không đọc `design.md`, `tasks.md`, diff hay ghi chú
  của agent cài đặt.
- Tệp test: `crates/engine/tests/fix_csv_import_keeps_date_format_scenarios.rs`
  - sha256: `695113318832683de99cde3736adbb2def75b319f913006f94435648b3d837ce`

## Scenario ↔ test

| Scenario (delta) | Test | Kết quả trước cài đặt |
|---|---|---|
| Nhập CSV vào sổ đang mở giữ định dạng ngày | `scenario_nhap_csv_vao_so_dang_mo_giu_dinh_dang_ngay` | Đỏ |
| Nhập CSV vào trang mới cũng giữ định dạng ngày, giờ và phần trăm | `scenario_nhap_csv_vao_trang_moi_cung_giu_dinh_dang_ngay_gio_va_phan_tram` | Đỏ |
| Hoàn tác lần nhập CSV bỏ cả định dạng đã thêm | `scenario_hoan_tac_lan_nhap_csv_bo_ca_dinh_dang_da_them` (nhập vào trang đang mở, ô đích có sẵn nội dung và định dạng `0.00`) | Đỏ |
| Hoàn tác lần nhập CSV bỏ cả định dạng đã thêm | `scenario_hoan_tac_lan_nhap_csv_vao_trang_moi_bo_ca_dinh_dang_da_them` (lần nhập vào trang mới của scenario trước) | Đỏ |

Bốn scenario cũ (tiếng Anh) trong requirement không đổi nên không viết test mới.

Cách kiểm:

- Sổ mới, `data.setLocale locale=vi-VN`; tham số truyền dạng văn bản như dòng lệnh
  (`ParamValues::from_text`).
- Chữ hiển thị tính bằng `vietcell_model::display::value` với mã định dạng số của ô và quy ước
  vi-VN của phiên (cùng cách `qa_localization.rs` làm).
- Scenario 1: tệp `Tên;Ngày` với `21/12/2026`, `03/04/2025`. Kiểm `=DAY(B2)` = 21, `=MONTH(B2)` = 12,
  mã định dạng B2, B3 là `dd/mm/yyyy`, hiển thị `21/12/2026`, `03/04/2025`, và mã định dạng giống hệt
  khi mở cùng tệp bằng `file.open` trong phiên khác.
- Scenario 2: tệp phân cách `;` (vì `12,5%` chứa dấu phẩy thập phân) có cột A văn bản, B ngày, C giờ
  `08:30:00`, D phần trăm `12,5%`, **thêm cột E số thường** để mệnh đề "cột văn bản và số thường giữ
  General" có đối tượng kiểm. Nhập với `sheet=Mới`.
- Scenario 3: trước khi kiểm hoàn tác, test khẳng định lần nhập **đã** gán `dd/mm/yyyy` (điều kiện
  tiên quyết), để test không đạt "suông" trên code hiện tại.

## Lệnh đã chạy và kết quả

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-d \
  cargo test -p vietcell-engine --test fix_csv_import_keeps_date_format_scenarios
```

Kết quả: biên dịch được, `0 passed; 4 failed`. Lỗi chính (đều là assertion, không phải lỗi dựng test):

```
scenario_nhap_csv_vao_so_dang_mo_giu_dinh_dang_ngay: B2 must carry the date format the reader assigned
  left: "General"   right: "dd/mm/yyyy"
scenario_nhap_csv_vao_trang_moi_cung_giu_dinh_dang_ngay_gio_va_phan_tram: date cell
  left: "46377"     right: "21/12/2026"
scenario_hoan_tac_lan_nhap_csv_bo_ca_dinh_dang_da_them: precondition: the import must have added the date format
  left: "General"   right: "dd/mm/yyyy"
scenario_hoan_tac_lan_nhap_csv_vao_trang_moi_bo_ca_dinh_dang_da_them: precondition: the import must have added the date format
  left: "General"   right: "dd/mm/yyyy"
```

Kết quả đỏ khớp mô tả lỗi RT-FILE-06 (ô ngày hiện số sê-ri `46377`, định dạng General).

## Cần PIC xem / câu hỏi

1. **Hoàn tác lần nhập vào trang mới**: scenario nói "các ô đích trở lại đúng nội dung và định dạng
   trước khi nhập", nhưng trước lần nhập thì trang `Mới` chưa tồn tại. Hoàn tác có phải xoá luôn trang
   `Mới` không? Test hiện chỉ đòi: nếu trang còn thì không ô nào còn nội dung hay định dạng đã nhập; nó
   không bắt buộc xoá trang. Cần PIC chốt.
2. Test giả định mã định dạng phần trăm mà bộ đọc gán là `0.00%` (theo proposal) ở điều kiện tiên
   quyết của test hoàn tác. Nếu PIC chấp nhận mã khác hiển thị `12,50%`, cần sửa điều kiện đó.
3. Lựa chọn "ô nhập nhận đúng kiểu của bộ đọc, thay định dạng cũ của ô đích" (proposal, mục PIC cần
   xác nhận) không có trong delta nên không có test riêng; test hoàn tác chỉ kiểm việc trả lại định
   dạng cũ.
4. Đây là kiểm ở tầng lệnh (engine). Hiển thị trên lưới giao diện không được kiểm riêng; nó dùng cùng
   mã định dạng số của ô.
