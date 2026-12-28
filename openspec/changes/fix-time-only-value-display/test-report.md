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
