# Báo cáo kiểm thử độc lập — fix-time-only-value-display (RT-X-03)

- Ngày lập: 2026-12-28 (các lần chạy trên `79709ed` kết thúc sáng 2026-12-29).
- Người thực hiện: **agent kiểm thử độc lập** (phiên riêng, không phải agent cài đặt).
- Trạng thái: **bằng chứng QA của agent, chưa phải nghiệm thu của người.** Cần người xem lại
  bằng chứng trước khi coi là QA được chấp nhận. Báo cáo này không ghi nhận phê duyệt G2/G3/G4 nào.
- Revision kiểm thử: **`79709edd315de3dcfa0c05464fa4a3b14fc99bd0`** (nhánh
  `fix-time-only-value-display`, commit "Gộp main mới"; gồm bản sửa RT-X-03 cộng các change đã
  vào `main`: khoá trang tính, chèn đẩy dữ liệu ra ngoài lưới).
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, Windows 11, Git Bash.
- Thư mục build: `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-qa` (profile `dev`).

### Về revision

Đề bài ban đầu là `120f1d6`. Trong lúc build lần đầu, người điều phối gộp `upstream/main` vào nhánh
(HEAD thành `79709ed`). Lần build đó chồng lên thời điểm gộp nên **không giữ kết quả nào của
`120f1d6`**. Agent đã build lại CLI trên `79709ed` (`evidence/qa/build-79709ed.txt`). **Mọi kết quả
trong báo cáo này đều chạy trên `79709ed`.**

### Đầu vào đã dùng

`proposal.md`; delta `specs/localization/number-format-codes/spec.md`; các mục X-03, CALC-23 và
EDIT-02 trong `qa/retest-2026-12-21/` (README.md, cong-thuc.md, chinh-sua.md,
`repro/chinh-sua/repro-EDIT-02.txt`); tệp scenario test độc lập và bằng chứng của nó; bản build.
Không đọc `design.md`, `tasks.md`, mã nguồn sản phẩm hay diff/lịch sử mã sản phẩm.

## 1. Tóm tắt

| Hạng mục | Kết quả |
|---|---|
| Scenario test độc lập `time_only_display_scenarios` | **8 đạt / 0 lỗi** |
| Toàn bộ test `vietcell-engine` (`--no-fail-fast`) | **658 đạt / 0 lỗi / 0 bỏ qua** (59 nhóm kết quả, gồm doc-test) |
| Tái hiện CALC-23 (2 lần) | Giờ đã hiện: `12:30:00`, `12:00`, `23:58`, `00:01` (trước đây A1 và A3 trống) |
| Tái hiện EDIT-02 (2 lần) | `12:30:00`, `12:30:15`, `21/12/2026 08:15:00` (trước đây hai ô đầu trống) |
| Ma trận hộp đen (18 giá trị × 14 mã × 2 locale, cộng 14 mã bổ sung, 1904, công thức, xuất tệp) | Không còn ô trống nào với giá trị `0 ≤ sê-ri < 1`. Phần giờ giống giá trị đối chứng `n + phần lẻ` ở mọi mã. Nhưng hai mẫu `mm:ss` và giây lẻ hiển thị **sai ở cả hai đường** (D1, D2) |
| Lỗi do chính phần sửa gây ra | Không thấy. Tuy vậy, với giá trị giờ thuần, D1 và D2 nay hiện ra thành **giá trị sai** chứ không còn ô trống |
| Lỗi phát hiện thêm | 6: 1 Cao (D1), 1 Trung bình (D2), 4 Thấp (D3–D6). Không có Chặn. Xem mục 5 |

**Kết luận của agent (cần người xem lại):**

- **ĐẠT** cho hai scenario của delta ("A time without a date is shown", "Day zero with a date
  code"), cho các repro CALC-23/EDIT-02 và cho các điểm khác của proposal (1904, giá trị âm, ≥ 1,
  TEXT, xuất CSV/PDF, lưu/mở XLSX).
- **CHƯA ĐẠT** cho câu trong proposal "Phần giờ hiển thị đúng với **mọi** mẫu giờ/phút/giây và
  AM/PM" (S16). `mm:ss` hiện tháng thay cho phút (D1, đề xuất Cao), và mẫu giây lẻ làm tròn giây
  rồi bỏ phần lẻ (D2, Trung bình). Nguyên nhân là lỗi có sẵn của bộ định dạng: giá trị ≥ 1 cũng bị.
  Nhưng với giá trị giờ thuần, trước đây ô trống, nay hiện số sai mà không có cảnh báo.
- PIC quyết định một trong hai hướng: sửa D1/D2 ngay trong change này, hoặc thu hẹp câu chữ
  proposal rồi mở change riêng cho D1/D2. Nếu giữ mức Cao cho D1 thì theo quy trình, chưa merge được
  khi D1 còn mở.

## 2. Test tự động

### 2.1 Scenario test độc lập

- SHA-256 của `crates/engine/tests/time_only_display_scenarios.rs` tại `79709ed`:
  `398e2f777034d2352cacf10891186b89cc31a2591978cbbce38cafa3fab11e7e`, **khớp** giá trị đã ghi trong
  `evidence/scenario-tests-pre-implementation.md` (mục đính chính). Tệp không bị sửa (`git status`
  sạch ngoài `evidence/qa/`).
- Lệnh: `cargo test -p vietcell-engine --test time_only_display_scenarios`
- Kết quả: `test result: ok. 8 passed; 0 failed; 0 ignored` (`evidence/qa/scenario-tests-79709ed.txt`).

| Test | Scenario | Kết quả |
|---|---|---|
| `time_only_half_day_with_hh_mm_shows_12_00` | A time without a date is shown | ok |
| `time_only_0_999_with_hh_mm_shows_23_58` | như trên | ok |
| `time_only_typed_12_30_with_hh_mm_shows_12_30` | như trên | ok |
| `time_only_typed_12_30_with_its_default_format_is_not_empty` | như trên | ok |
| `time_only_half_day_with_hh_mm_ss_shows_12_00_00` | như trên | ok |
| `time_only_half_day_with_h_mm_am_pm_shows_12_00_ch_under_vi_vn` | như trên | ok |
| `day_zero_quarter_day_with_date_and_time_code_shows_00_01_1900_06_00` | Day zero with a date code | ok |
| `control_one_and_a_half_days_with_hh_mm_shows_12_00` | đối chứng ≥ 1 | ok |

### 2.2 Toàn bộ test engine

- Lệnh: `cargo test -p vietcell-engine --no-fail-fast`
- Kết quả: tổng **658 passed, 0 failed, 0 ignored**, mã thoát 0
  (`evidence/qa/engine-suite-79709ed.txt`). Gồm cả các test của change đã gộp từ `main`
  (`protection_*`, `insert_off_grid_scenarios`).

## 3. Kết quả theo scenario

Mọi lệnh CLI: `target/wt-qa/debug/vietcell-cli.exe script --json < <script>`, với
`VIETCELL_RECOVERY_DIR` trỏ vào thư mục nháp. Văn bản hiển thị được đọc từ tệp `file.exportCsv`.

| # | Scenario / mục kiểm | Bước | Mong đợi | Thực tế | Kết luận |
|---|---|---|---|---|---|
| S1 | A time without a date is shown: `0,5` với `hh:mm` | ma trận `m-vi-00` | `12:00` | `12:00` | ĐẠT |
| S2 | như trên: `0,999` với `hh:mm` | repro CALC-23, ô A3 | `23:58` | `23:58` | ĐẠT |
| S3 | như trên: gõ `12:30`, áp `hh:mm` | scenario test | `12:30` | `12:30` | ĐẠT |
| S4 | như trên: `0,5` với `hh:mm:ss` | `m-vi-02` | `12:00:00` | `12:00:00` | ĐẠT |
| S5 | như trên: `0,5` với `h:mm AM/PM`, vi-VN | `m-vi-05` | `12:00 CH` | `12:00 CH` | ĐẠT |
| S6 | như trên: "never an empty cell" với mọi giá trị 0 ≤ sê-ri < 1 đã thử | ma trận vi-VN và en-US, 14 mã | không trống | không ô nào trống | ĐẠT |
| S7 | Day zero with a date code: `0,25` với `dd/mm/yyyy hh:mm` | `m-vi-07` | `00/01/1900 06:00` | `00/01/1900 06:00` | ĐẠT |
| S8 | Proposal: ngày 0 là thứ Bảy | `m-vi-08`, `m-en-08`, `x-04` | `Thứ Bảy` / `Saturday` / `T7` | `Thứ Bảy` / `Saturday` / `T7` | ĐẠT (xem D3 về ngày 1–59) |
| S9 | Proposal: hệ 1904 không đổi (sê-ri 0 = 01/01/1904) | XLSX 1904 tạo bằng openpyxl, `epoch-1904` | `01/01/1904`, `12:00`, `Thứ Sáu` | `01/01/1904`, `12:00`, `Thứ Sáu`; lưu lại vẫn giữ 1904 | ĐẠT |
| S10 | Proposal: giá trị âm hiển thị như cũ | ma trận, hàng `-0,5` | không đổi | trống với mã ngày/giờ; `[h]:mm` ra `-12:00`. Chỉ ghi lại hành vi hiện tại: agent không có bản build trước khi sửa để so | ĐẠT (theo thiết kế; Excel hiện `#####`) |
| S11 | Proposal: giá trị ≥ 1 vẫn đúng | hàng `1`, `1,25`, `1,5`, `1,999988`, `46070,5` | như trước | `1,5` → `12:00`, `46070,5` → `17/02/2026 12:00` | ĐẠT |
| S12 | Proposal: TEXT không đổi | `=TEXT(0,5;"hh:mm")` | `12:00` | `12:00` | ĐẠT |
| S13 | Proposal Impact: CSV/PDF xuất | PDF của `m-vi-00/05/07/08`, `m-en-05` (pdftotext) | giống CSV | giống CSV (`00/01/1900 06:00`, `12:00 CH`, `Thứ Bảy`…) | ĐẠT |
| S14 | Lưu XLSX rồi mở lại | `m-vi-*-reopen`, `typed-vi-reopen` | hiển thị giữ nguyên | CSV sau khi mở lại trùng khớp; XLSX lưu đúng sê-ri và mã (`hh:mm`, `dd/mm/yyyy hh:mm`…) | ĐẠT |
| S15 | Lưới giao diện và thanh công thức | — | — | **KHÔNG CHẠY**: không có công cụ điều khiển giao diện trong phiên này, và đề bài không cho build `vietcell-ui` | GAP |
| S16 | Proposal "What Changes": phần giờ hiển thị đúng với **mọi** mẫu giờ/phút/giây và AM/PM | `repro-D1-mmss`, `x-05`, `x-06`, `m-vi-04` | gõ `0:05:30` với `mm:ss` → `05:30`; `0,5000058` với `hh:mm:ss.000` → `12:00:00.501` | `01:30` (tháng 01, 30 giây); `12:00:01.000` | **CHƯA ĐẠT** (D1, D2; lỗi có sẵn của bộ định dạng) |

## 4. Kiểm thử hộp đen chi tiết

Bảng đầy đủ: `evidence/qa/matrix-table.md`. CSV gốc: `evidence/qa/out/`. Script và JSON kết quả:
`evidence/qa/raw/`. Script tạo: `evidence/qa/probe.py`, `probe2.py`, `tabulate.py`, `harness.py`.

Cách làm: mỗi mã định dạng chạy trong một script riêng. Script nhập 18 giá trị vào A1:A18 dưới vi-VN,
áp mã bằng `home.numberFormat`, rồi xuất CSV. Bản en-US đổi `data.setLocale locale=en-US` trước khi
xuất. Giá trị đối chứng `n + phần lẻ` (≥ 1, vốn đúng từ trước) dùng làm thước đo cho phần giờ.

### 4.1 Trích ma trận vi-VN (đủ bảng ở `matrix-table.md`)

| Giá trị | `hh:mm` | `h:mm` | `hh:mm:ss` | `[h]:mm` | `h:mm AM/PM` | `dd/mm/yyyy` | `dd/mm/yyyy hh:mm` | `dddd` | `d/m` | `General` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `00:00` | `0:00` | `00:00:00` | `0:00` | `12:00 SA` | `00/01/1900` | `00/01/1900 00:00` | `Thứ Bảy` | `0/1` | `0` |
| 0,0000116 (≈1 s) | `00:00` | `0:00` | `00:00:01` | `0:00` | `12:00 SA` | `00/01/1900` | `00/01/1900 00:00` | `Thứ Bảy` | `0/1` | `0,0000116` |
| 0,25 | `06:00` | `6:00` | `06:00:00` | `6:00` | `6:00 SA` | `00/01/1900` | `00/01/1900 06:00` | `Thứ Bảy` | `0/1` | `0,25` |
| 0,5 | `12:00` | `12:00` | `12:00:00` | `12:00` | `12:00 CH` | `00/01/1900` | `00/01/1900 12:00` | `Thứ Bảy` | `0/1` | `0,5` |
| 0,999988 | `23:59` | `23:59` | `23:59:59` | `23:59` | `11:59 CH` | `00/01/1900` | `00/01/1900 23:59` | `Thứ Bảy` | `0/1` | `0,999988` |
| 0,99999999 | `00:00` | `0:00` | `00:00:00` | `24:00` | `12:00 SA` | `00/01/1900` | `00/01/1900 00:00` | `Thứ Bảy` | `0/1` | `0,99999999` |
| 1,5 (đối chứng) | `12:00` | `12:00` | `12:00:00` | `36:00` | `12:00 CH` | `01/01/1900` | `01/01/1900 12:00` | `Thứ Hai` | `1/1` | `1,5` |
| 1,99999999 (đối chứng) | `00:00` | `0:00` | `00:00:00` | `48:00` | `12:00 SA` | `01/01/1900` | `01/01/1900 00:00` | `Thứ Hai` | `1/1` | `1,99999999` |

- Dưới en-US: cùng kết quả, chỉ báo buổi là `AM`/`PM`, tên thứ tiếng Anh (`Saturday`), số General
  dùng dấu chấm (`0.5`).
- Các mã bổ sung trên ngày 0 (`x-*.csv`): `yyyy` → `1900`; `mmmm` → `Tháng Một`; `mmm` → `Th1`;
  `d` → `0`; `ddd` → `T7`; `[mm]:ss` với 0,5 → `720:00`; `[ss]` → `43200`; `hh:mm;@` → `12:00`;
  `h:mm:ss AM/PM` → `12:00:00 CH`; `dd/mm/yy h:mm` → `00/01/00 12:00`; `m/d/yyyy h:mm` →
  `1/0/1900 12:00`. Các kết quả này khớp ngữ nghĩa Excel cho ngày 0.
- Làm tròn sang 24:00: 0,99999999 cho `hh:mm:ss` → `00:00:00`, `[h]:mm:ss` → `24:00:00`, giống
  Excel. Riêng phần ngày không được cộng thêm, xem D4 (lỗi có sẵn, đường ≥ 1 cũng bị).
- Sê-ri lớn: `2958465,5` → `31/12/9999 12:00`, `Thứ Sáu` (đúng). `2958466` (quá năm 9999) trống với
  mã ngày/giờ, `60` cũng trống: ghi nhận, ngoài phạm vi (Excel hiện `#####` và `29/02/1900`).

### 4.2 Giờ gõ tay (vi-VN, `typed-vi`, `typed-one-*`)

| Gõ | Hiển thị (định dạng tự nhận) | Là số? | Giây | Với `hh:mm:ss` |
|---|---|---|---|---|
| `12:30` | `12:30:00` | TRUE | 45000 | `12:30:00` |
| `0:00` | `00:00:00` | TRUE | 0 | `00:00:00` |
| `23:59:59` | `23:59:59` | TRUE | 86399 | `23:59:59` |
| `00:00:01` | `00:00:01` | TRUE | 1 | `00:00:01` |
| `12:30:15` | `12:30:15` | TRUE | 45015 | `12:30:15` |
| `8:05` | `08:05:00` | TRUE | 29100 | `08:05:00` |
| `12:30 CH` / `12:30 SA` | giữ nguyên chữ | FALSE (văn bản) | `#VALUE!` | giữ nguyên chữ |
| `12:30 PM` | giữ nguyên chữ | FALSE (văn bản) | 45000 (ép kiểu khi tính) | giữ nguyên chữ |
| `24:00` | giữ nguyên chữ | FALSE (văn bản) | 86400 | giữ nguyên chữ |

Dưới en-US: `12:30` → `12:30:00`, `0:00` → `00:00:00`, `23:59:59` → `23:59:59`,
`12:30 PM` → `12:30 PM`. Giờ gõ tay đều hiển thị; sê-ri 0 (`0:00`) lưu là số 0 và không trống.

### 4.3 Công thức (vi-VN, `formulas-vi`, `formulas2-vi`)

| Công thức | Mã | Kết quả | Nhận xét |
|---|---|---|---|
| `=TIME(12;30;0)` | General | `0,520833333333333` | chưa tự nhận định dạng: RT-CALC-25, ngoài phạm vi |
| `=TIME(12;30;0)` | `hh:mm` | `12:30` | ĐẠT |
| `=A1+TIME(1;0;0)` (A1 = gõ 12:30) | `hh:mm` | `13:30` | ĐẠT |
| `=TEXT(0,5;"hh:mm")` | — | `12:00` | ĐẠT |
| `=HOUR(A1)` / `=MINUTE(A1)` | — | `12` / `30` | ĐẠT |
| `=TEXT(0;"dd/mm/yyyy")` | — | `00/01/1900` | ĐẠT |
| `=A1-TIME(13;0;0)` | `hh:mm` | trống | âm, giữ nguyên theo thiết kế |
| `=TIME(23;59;59)+TIME(0;0;1)` | `hh:mm:ss` / `[h]:mm:ss` | `00:00:00` / `24:00:00` | ĐẠT |
| `=A1*2` | `hh:mm` | `01:00` | ĐẠT |
| `=SUM(A1;A1)` | `[h]:mm` | `25:00` | ĐẠT |
| `=TIME(25;0;0)` | `hh:mm` | `01:00` | ĐẠT |
| `=WEEKDAY(0)` / `=DAY(0)` | — | `7` / `0` | khớp Excel |
| `=TEXT(0,25;"dddd")`, `=TEXT(0,5;"h:mm AM/PM")` | — | `Saturday`, `12:00 PM` | xem D5 (tiếng Anh dưới vi-VN) |

## 5. Lỗi và ghi nhận

Không thấy lỗi nào do chính phần sửa gây ra. Các mục dưới đây là lỗi có sẵn (đường giá trị ≥ 1 cũng
bị) hoặc ngoài phạm vi. Riêng D1 và D2 nằm ngay trong câu "mọi mẫu giờ/phút/giây" của proposal
(S16). Mức độ chỉ là **đề xuất**; người phụ trách quyết định.

### D1 — Cao (đề xuất) — `mm` trước `ss` bị hiểu là tháng, nên giờ thuần hiện phút sai (có sẵn)

- Requirement "Date and time patterns format a serial": "Minute and month SHALL be disambiguated by
  position relative to a time pattern". Theo Excel, `m`/`mm` đứng ngay trước `ss` là phút.
  `mm:ss` và `mm:ss.0` là mã dựng sẵn của Excel, hay dùng cho thời lượng.
- Tái hiện (`evidence/qa/repro-D1-mmss.script.txt`):
  ```
  file.new
  data.setLocale locale=vi-VN
  cell.set cell=A1 text="0:05:30"
  cell.set cell=A2 text="1,0038194444"
  cell.set cell=A3 text="0:45:10"
  selection.set cell=A1 range=A1:A3
  home.numberFormat code="mm:ss"
  cell.set cell=B1 text="=MINUTE(A1)"
  file.exportCsv path=d1.csv
  ```
- Mong đợi `05:30`, `05:30`, `45:10`. Thực tế `01:30`, `01:30`, `01:10` (phần trước dấu `:` là tháng
  01), trong khi `=MINUTE(A1)` = `5`. `46070,5` → `02:00` (tháng 2). `mm:ss.0` cũng vậy. Bằng chứng:
  `repro-D1-mmss.csv`, `out/m-vi-04.csv`, `out/x-12.csv`.
- Lý do đề xuất Cao: giá trị ≥ 1 cũng sai như vậy, nên lỗi có từ trước. Nhưng với giá trị giờ thuần,
  trước change ô trống (RT-X-03 xếp mức Cao), nay ô hiện số phút sai mà trông hợp lý và không có cảnh
  báo. Như vậy ít nhất cũng nặng như lỗi cũ. Nếu PIC thu hẹp phạm vi proposal và chuyển lỗi này
  sang change riêng thì có thể hạ mức, nhưng cần ghi lý do.

### D2 — Trung bình — Mẫu giây lẻ luôn ra `.0`/`.000`, giây bị làm tròn trước (có sẵn)

- Requirement nói code SHALL support "fractional-second patterns".
- Tái hiện: nhập `0,5000058` (12:00:00,501), áp `hh:mm:ss.000`, xuất CSV.
- Mong đợi (Excel) `12:00:00.501`; với `hh:mm:ss.0` là `12:00:00.5`. Thực tế `12:00:01.000` và
  `12:00:01.0`: sai nửa giây và mất phần lẻ. `1,5000058` cũng vậy; `0,0000116` (1,002 s) ra
  `00:00:01.000`. Bằng chứng: `out/x-05.csv`, `out/x-06.csv`, `out/m-vi-13.csv`.

### D3 — Thấp — Thứ của sê-ri 1–59 lệch Excel một ngày, nên ngày 0 → ngày 1 nhảy từ thứ Bảy sang thứ Hai (có sẵn)

- Tái hiện: nhập `0`, `1`, `7` và áp `dddd`.
- Thực tế: `Thứ Bảy`, `Thứ Hai`, `Chủ Nhật`. Theo Excel: `Thứ Bảy`, `Chủ Nhật`, `Thứ Bảy`.
  `=WEEKDAY(1)` = 1 (Chủ Nhật) và `=TEXT(1;"dddd")` = `Sunday` cũng theo Excel, nên hiển thị ô mâu
  thuẫn với hàm trong cùng sổ. Sê-ri `60` (29/02/1900 kiểu Excel) hiển thị trống với mã ngày.
- Ngày 0 hiển thị đúng như proposal. Phần lệch ở sê-ri 1–59 có từ trước, nhưng change này làm nó
  dễ thấy hơn (giá trị giờ thuần kèm mã `dddd`). Bằng chứng: `out/m-vi-08.csv`, `out/x-04.csv`,
  `out/formulas2-vi.csv`.

### D4 — Thấp — Giờ làm tròn lên 24:00 không cộng sang ngày (có sẵn)

- Tái hiện: nhập `0,99999999` (còn 0,0009 s là hết ngày) và `1,99999999`, áp `dd/mm/yyyy hh:mm:ss`.
- Thực tế: `00/01/1900 00:00:00` và `01/01/1900 00:00:00`. Excel làm tròn cả sê-ri trước khi tách,
  nên mong đợi `01/01/1900 00:00:00` và `02/01/1900 00:00:00` (theo ngữ nghĩa Excel; agent chưa đối
  chiếu trực tiếp bằng Excel). Đường < 1 và ≥ 1 cho kết quả như nhau, nên không do change này.
  Bằng chứng: `out/m-vi-11.csv`.

### D5 — Thấp — `TEXT()` dưới vi-VN dùng tên thứ và chỉ báo buổi tiếng Anh (ngoài phạm vi)

- `=TEXT(0,25;"dddd")` → `Saturday`; `=TEXT(0,5;"h:mm AM/PM")` → `12:00 PM`. Cùng mã đó ở hiển thị ô
  cho `Thứ Bảy` và `12:00 CH`. Proposal ghi TEXT đúng cho `hh:mm`; còn phần tên/chỉ báo buổi theo
  locale chưa được change nào nêu. Bằng chứng: `out/formulas-vi.csv`, `out/formulas2-vi.csv`.

### D6 — Thấp — Nhập giờ có `SA`/`CH`/`PM` hoặc `24:00` dưới vi-VN bị lưu thành văn bản (ngoài phạm vi)

- Tái hiện: `cell.set cell=A1 text="12:30 CH"`, rồi `=ISNUMBER(A1)` → `FALSE`; `=A1*86400` →
  `#VALUE!`. `12:30 PM` và `24:00` cũng lưu thành văn bản. Đây là phần nhập liệu, không phải hiển
  thị. Bằng chứng: `out/typed-vi.csv`.

### Ghi nhận khác (không phải lỗi của change)

- Gõ `12:30` thì ô tự nhận mã `hh:mm:ss` và hiện `12:30:00`. Mục tái hiện CALC-23 ghi mong đợi
  `12:30` cho A1; Excel sẽ tự áp `h:mm`. Spec chỉ yêu cầu "as the codes require", và scenario test
  cho trường hợp này đạt. Nếu muốn giống Excel thì cần change riêng (Thấp).
- Giá trị âm và sê-ri quá năm 9999 trống với mã ngày/giờ (Excel hiện `#####`). Proposal giữ nguyên
  hành vi với giá trị âm.
- Lưu XLSX khi đang ở en-US rồi mở lại thì locale trở về vi-VN (`12:00 PM` thành `12:00 CH`). Locale
  không đi theo tệp; không liên quan RT-X-03.
- Agent không có Excel để đối chiếu trực tiếp. Giá trị mong đợi lấy từ spec, proposal và ngữ nghĩa
  Excel (ngày 0 = 00/01/1900, thứ Bảy).

## 6. Lệnh đã chạy

```
cd plan/wt-fix-time-only-value-display          # HEAD 79709ed
export CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-qa
cargo build -p vietcell-cli                     # evidence/qa/build-79709ed.txt
cargo test -p vietcell-engine --test time_only_display_scenarios   # scenario-tests-79709ed.txt
cargo test -p vietcell-engine --no-fail-fast    # engine-suite-79709ed.txt
vietcell-cli.exe script --json < evidence/qa/repro-CALC-23.script.txt   # 2 lần: repro-CALC-23.run{1,2}.out.jsonl, repro-CALC-23.run3.s17.csv (CSV của lần chạy thứ 3, chạy lại chỉ để giữ tệp)
vietcell-cli.exe script --json < evidence/qa/repro-EDIT-02.script.txt   # 2 lần: repro-EDIT-02.run{1,2}.out.jsonl, .time.csv
vietcell-cli.exe script --json < evidence/qa/repro-D1-mmss.script.txt    # repro-D1-mmss.out.jsonl, .csv
python -I -X utf8 evidence/qa/probe.py  <cli.exe> <thư mục nháp> evidence/qa/raw
python -I -X utf8 evidence/qa/probe2.py <cli.exe> <thư mục nháp> evidence/qa/raw
python -I -X utf8 evidence/qa/tabulate.py <thư mục nháp> vi en > evidence/qa/matrix-table.md
pdftotext -enc UTF-8 -layout <tệp>.pdf evidence/qa/out/<tệp>.pdf.txt
```

## 7. Việc còn mở cho người

- Người xem lại bằng chứng QA này (gate "independent QA evidence reviewed by a human").
- Kiểm tra lưới giao diện và thanh công thức (S15), vì agent không chạy được giao diện.
- Quyết định về S16/D1/D2: sửa trong change này, hay thu hẹp câu "mọi mẫu giờ/phút/giây" trong
  proposal rồi mở change riêng. Nếu D1 giữ mức Cao thì theo quy trình, chưa merge được khi D1 còn mở.
- PIC xác nhận mục "Agent đã chọn, PIC cần xác nhận" của proposal (ngày 0 là thứ Bảy). Lưu ý D3:
  trong ứng dụng, ngày 1 hiển thị thứ Hai, nên sê-ri 0 → 1 nhảy từ thứ Bảy sang thứ Hai, trong khi
  `WEEKDAY`/`TEXT` lại theo lịch Excel (ngày 1 là Chủ Nhật).
- Quyết định mức độ và change riêng cho D2–D6.

---

# Vòng 2 (2026-12-29, bản 8971958)

- Người thực hiện: **agent kiểm thử độc lập**. Đây vẫn là bằng chứng của agent, **chưa phải nghiệm
  thu của người**. Phần vòng 1 ở trên giữ nguyên, chạy trên `79709ed`.
- Revision: **`8971958b8b74749a9898968683ffac13b88a0b6a`** ("Mã định dạng: m đứng ngay trước s là
  phút, như Excel"). Worktree sạch. `proposal.md` và delta spec không đổi so với vòng 1.
- Đầu vào và giới hạn giống vòng 1. Bằng chứng vòng 2 nằm trong `evidence/qa/r2/`.
- Build: lệnh `cargo build -p vietcell-cli` báo binary đã mới (`r2/build-8971958.txt`). Binary
  `vietcell-cli.exe` được một phiên khác build lúc 00:13:59, trước commit 8971958 (00:14:15), trong
  cùng thư mục `target/wt-qa`. Cargo kiểm fingerprint với mã nguồn HEAD (worktree sạch) nên binary
  khớp 8971958. Lưu ý quy trình: thư mục target của QA đã bị phiên khác dùng chung.
- SHA-256 tệp scenario test: `398e2f777034d2352cacf10891186b89cc31a2591978cbbce38cafa3fab11e7e`
  (khớp, không đổi).

## V2.1 Test tự động

| Lệnh | Kết quả | Bằng chứng |
|---|---|---|
| `cargo test -p vietcell-engine --test time_only_display_scenarios` | **8 đạt / 0 lỗi** | `r2/scenario-tests-8971958.txt` |
| `cargo test -p vietcell-engine --no-fail-fast` (lần 1) | 657 đạt / **1 lỗi**: `qa_fuzz_every_command_with_random_parameters_never_panics` báo "slow commands: file.save took 24.36s" | `r2/engine-suite-8971958.txt` |
| `cargo test -p vietcell-engine --test qa_fuzz` chạy lại 2 lần, máy rảnh | 8/0 và 8/0 (16,7 s; 21,9 s) | `r2/qa_fuzz-rerun{1,2}-8971958.txt` |
| `cargo test -p vietcell-engine --no-fail-fast` (lần 2, máy rảnh) | **658 đạt / 0 lỗi / 0 bỏ qua** (59 nhóm kết quả) | `r2/engine-suite-rerun-8971958.txt` |
| `cargo test -p vietcell-numfmt --no-fail-fast` | **95 đạt / 0 lỗi** (89 + 6 + 0 doc-test) | `r2/numfmt-8971958.txt` |

Lỗi ở lần 1 là lỗi về thời gian, không phải panic. Lúc đó agent đang chạy song song ma trận CLI, và
ổ C đầy 100% (còn khoảng 4 GB). Chạy lại khi máy rảnh thì đạt. Agent ghi nhận đây là test nhạy với
tải máy, không phải lỗi của change.

## V2.2 Tái hiện

| Repro | Vòng 1 (`79709ed`) | Vòng 2 (`8971958`) | Kết luận |
|---|---|---|---|
| D1: gõ `0:05:30`, `1,0038194444`, `0:45:10`, áp `mm:ss` (2 lần) | `01:30`, `01:30`, `01:10` | **`05:30`, `05:30`, `45:10`**; `=MINUTE(A1)` = 5 | ĐẠT |
| CALC-23 | `12:30:00`, `12:00`, `23:58`, `00:01` | giống vòng 1 | ĐẠT |
| EDIT-02 | `12:30:00`, `12:30:15`, `21/12/2026 08:15:00` | giống vòng 1 | ĐẠT |

## V2.3 Phút hay tháng (`r2/p3/minute-month-table.md`, `r2/p4/literal-table.md`, `r2/p5/escape-table.md`)

Giá trị thử: gõ `0:05:30`, `46070,0038194444` (17/02/2026 00:05:30), `46070,5`, `1,0038194444`, `0`,
`0,5`. Trích kết quả cho `0:05:30` / `46070,0038194444`:

| Mã | Kết quả | Excel | Kết luận |
|---|---|---|---|
| `mm:ss`, `m:ss`, `mm:ss.0` | `05:30`/`05:30`, `5:30`, `05:30.0` | phút | ĐẠT |
| `[mm]:ss` | `05:30` / `66340805:30` | phút trôi qua | ĐẠT |
| `mm ss`, `mm.ss`, `mmss` | `05 30`, `05.30`, `0530` | phút | ĐẠT |
| `mm:ss AM/PM`, `dd/mm/yyyy mm:ss`, `mm:ss dd/mm/yyyy` | `05:30 SA`, `17/02/2026 05:30`, `05:30 17/02/2026` | phút (tháng ở phần ngày) | ĐẠT |
| `h:mm`, `hh mm`, `h"h"mm`, `hh\hmm`, `h "giờ" mm "phút"`, `h:mm\:ss`, `dd/mm hh:mm` | `0:05`, `00 05`, `0h05`, `00h05`, `0 giờ 05 phút`, `0:05:30`, `17/02 00:05` | phút (sau giờ) | ĐẠT |
| `mm`, `m` (đứng riêng) | `02`, `2` | tháng | ĐẠT |
| `dd/mm/yyyy`, `mm/dd/yyyy`, `yyyy-mm`, `mm-yyyy`, `mmm`, `mmmm`, `dd\/mm\/yyyy` | `17/02/2026`, `02/17/2026`, `2026-02`, `02-2026`, `Th2`, `Tháng Hai`, `17/02/2026` | tháng | ĐẠT (không hồi quy) |
| `dd/mm/yyyy hh:mm:ss`, `yyyy-mm-dd hh:mm:ss` | `17/02/2026 00:05:30`, `2026-02-17 00:05:30` | tháng + phút | ĐẠT |
| `mm\:ss` (dấu `:` thoát), `mm"x"ss`, `mm" phút "ss" giây"`, `mm"m"ss"s"`, `mm-ss`, `mm/ss`, `mm""ss` | `01:30`/`02:30`, `01x30`, `01 phút 30 giây`, `01m30s`, `01-30`, `01/30`, `0130` | phút (theo Excel, ký tự chữ giữa `mm` và `ss` không làm mất quan hệ "đứng trước giây"; agent không có Excel để đối chiếu trực tiếp) | **CHƯA ĐẠT** (D1b) |
| `ss:mm` | `30:05` | tài liệu Excel chỉ nói "sau h hoặc trước s"; agent chưa xác định được | Ghi nhận, không tính lỗi |

Kết luận: tháng vẫn hiển thị là tháng ở mọi mã mà Excel coi là tháng. Không thấy hồi quy.

Ghi chú về công cụ: trong chuỗi ngoặc kép, CLI `script` bỏ thoát `\"` nhưng **không** bỏ thoát `\\`.
Lần chạy đầu của `probe3/4/5` gửi `\\` nên thấy dấu `\` hiện ra trong ô. Đó là lỗi của harness:
chạy lại với một dấu `\` thì đúng (`r2/p5/esc-quoting.*`). Các bảng trong `r2/p3`, `r2/p4`, `r2/p5`
là lần chạy lại đã sửa. Ma trận vòng 1 không có mã nào chứa `\`, nên không bị ảnh hưởng. Việc CLI
xử lý `\\` không nhất quán với `\"` là ghi nhận nhỏ về CLI, ngoài phạm vi.

## V2.4 Chạy lại ma trận vòng 1 để dò hồi quy

Agent chạy lại `probe.py` và `probe2.py` (ma trận vi-VN/en-US, giờ gõ tay, công thức, 1904, mã bổ
sung, xuất CSV/PDF, lưu/mở XLSX). Kết quả ở `r2/out/` và `r2/raw/`. So từng byte với `out/` của
vòng 1, gồm CSV và văn bản trích từ PDF: **chỉ 3 tệp khác**, đều là thay đổi mong muốn của bản sửa D1:

| Tệp | Mã | Vòng 1 → vòng 2 (ví dụ) |
|---|---|---|
| `m-vi-04.csv`, `m-en-04.csv` | `mm:ss` | `0,0000116`: `01:01` → `00:01`; `0,999988`: `01:59` → `59:59`; `46070,5`: `02:00` → `00:00` |
| `x-12.csv` | `mm:ss.0` | `0,5000058`: `01:01.0` → `00:01.0` |

Mọi tệp khác giống hệt vòng 1, nên các kết luận S1–S15 của vòng 1 vẫn đúng ở `8971958`.

## V2.5 Kết luận theo scenario (vòng 2)

| # | Mục | Vòng 2 |
|---|---|---|
| S1–S7 | Hai scenario của delta | ĐẠT (scenario test 8/0; CSV giống vòng 1) |
| S8–S14 | Các điểm khác của proposal | ĐẠT (không đổi so với vòng 1) |
| S15 | Lưới giao diện, thanh công thức | GAP (vẫn chưa chạy) |
| S16 | "Phần giờ hiển thị đúng với **mọi** mẫu giờ/phút/giây và AM/PM" | **CHƯA ĐẠT (một phần)**: `mm:ss`, `m:ss`, `mm:ss.0` nay đúng. Còn D1b (ký tự chữ giữa `mm` và `ss`) và D2 (giây lẻ). Proposal chưa thu hẹp câu chữ |

## V2.6 Trạng thái lỗi

| Mã | Vòng 1 | Vòng 2 | Mức đề xuất |
|---|---|---|---|
| D1 — `mm` trước `ss` thành tháng | Mở, Cao | **Đã sửa** cho `mm:ss`, `m:ss`, `mm:ss.0`, `mm ss`, `mm.ss`, `mmss`, `[mm]:ss`. Tháng không hồi quy | — |
| D1b (mới, phần còn lại của D1) — `mm` cách `ss` bởi ký tự thoát hoặc chữ (`mm\:ss`, `mm" phút "ss" giây"`, `mm"m"ss"s"`, `mm-ss`, `mm/ss`) vẫn thành tháng | — | Mở | **Trung bình** |
| D2 — giây lẻ | Mở, Trung bình | Mở, không đổi (`x-05`, `x-06` giống vòng 1). Theo người điều phối: lỗi có sẵn, theo dõi riêng | Trung bình |
| D3 — thứ của sê-ri 1–59 | Mở, Thấp | Mở, không đổi. Theo dõi riêng | Thấp |
| D4 — làm tròn 24:00 không sang ngày | Mở, Thấp | Mở, không đổi. Theo dõi riêng | Thấp |
| D5 — `TEXT()` tiếng Anh dưới vi-VN | Mở, Thấp | Mở, không đổi. Theo dõi riêng | Thấp |
| D6 — nhập giờ có SA/CH/PM, `24:00` thành văn bản | Mở, Thấp | Mở, không đổi. Theo dõi riêng | Thấp |

**D1b — tái hiện** (`r2/p4/lit-02.script.txt`, `r2/p5/esc-quoting.script.txt`):

```
file.new
data.setLocale locale=vi-VN
cell.set cell=A1 text="0:05:30"
selection.set cell=A1
home.numberFormat code=mm\:ss
file.exportCsv path=d1b.csv
```

Mong đợi `05:30`; thực tế `01:30`. `home.numberFormat code="mm\" phút \"ss\" giây\""` ra
`01 phút 30 giây` (mong đợi `05 phút 30 giây`). Mở tệp XLSX có mã `mm\:ss` (tạo bằng openpyxl) cũng
ra `01:30` (`r2/p5/escape-table.md`). Trong khi đó, chiều "sau giờ" đã bỏ qua ký tự chữ đúng:
`h"h"mm` ra `0h05`, `h "giờ" mm "phút"` ra `0 giờ 05 phút`.

Lý do đề xuất Trung bình, không phải Cao: các mã thời lượng dựng sẵn của Excel (`mm:ss`, `mm:ss.0`,
`[mm]:ss`) đã đúng. Phần còn lại chỉ gặp ở mã tự đặt hoặc mã có ký tự thoát, ít phổ biến hơn. Tuy vậy
lỗi vẫn hiện phút sai mà không có cảnh báo, và mẫu thời lượng tiếng Việt như
`mm" phút "ss" giây"` là thực tế, nên PIC có thể nâng lên Cao.

Ghi nhận khác, ngoài phạm vi: `mm_ss` hiện chữ `_` (`01_30`). Trong Excel, `_x` là khoảng trống bằng
bề rộng ký tự `x`. Mức Thấp; agent chưa đối chiếu cách hiển thị chính xác của Excel.

## V2.7 Kết luận vòng 2 (của agent, cần người xem lại)

- **ĐẠT**: hai scenario của delta, các repro CALC-23/EDIT-02/D1, và các điểm khác của proposal. Không
  hồi quy so với vòng 1. Test engine 658/0 (lần chạy khi máy rảnh), numfmt 95/0, scenario 8/0.
- **Không còn lỗi Chặn hay Cao đang mở** theo mức agent đề xuất. D1 (Cao) đã sửa cho các mã chính.
  Phần còn lại tách thành D1b, đề xuất Trung bình.
- **S16 vẫn CHƯA ĐẠT một phần** so với câu chữ "mọi mẫu" của proposal, vì D1b và D2. PIC cần chọn:
  thu hẹp câu chữ proposal, hoặc sửa D1b (và D2) trong change này.
- Việc còn mở cho người: xem lại bằng chứng QA; kiểm giao diện (S15); xác nhận ngày 0 là thứ Bảy
  (xem D3); quyết định mức của D1b; ghi D2–D6 (và D1b nếu tách) vào sổ lỗi để theo dõi riêng.
