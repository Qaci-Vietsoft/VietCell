# Báo cáo kiểm thử độc lập — fix-array-constant-display-separators (RT-CALC-06)

- Ngày: 2026-12-29
- Người thực hiện: **agent kiểm thử độc lập (agent QA)**, chạy trong phiên riêng, không phải agent
  cài đặt.
- Trạng thái: **đây là bằng chứng QA do agent lập, chưa phải nghiệm thu của người.** Người cần xem
  lại báo cáo. Báo cáo không ghi phê duyệt G1, chữ ký, phê duyệt PR hay kết quả G2/G3/G4 nào.
- Revision kiểm thử: `dcbf9ae590624ce93e80b6760045ad73e731eb84` (worktree
  `plan/wt-fix-array-constant-display-separators`). Trước và sau khi chạy, `git status` chỉ có các
  tệp QA mới.
- Máy: Windows 11, Git Bash, cargo/rustc 1.100.1.
- `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy` (dùng chung), bản debug.
- Bản CLI của lượt chạy sạch: build lúc 01:19 ngày 2026-12-29 từ revision trên, SHA-256
  `e3a7ab0a2d935eb725d24de05073bca4a67f8d7e9faf2198df3438b472ace24a`. Log build có dòng
  `Compiling …` của mọi crate trong workspace, từ đường dẫn của worktree này. Mọi lệnh chạy trên bản
  sao exe đặt trong thư mục nháp.

## 1. Đầu vào đã dùng

Đã đọc:

- `proposal.md`.
- Hai delta `specs/calc/formula-syntax/spec.md` và `specs/calc/formula-printing/spec.md`.
- Mục CALC-06 và dòng L-08 trong `qa/retest-2026-12-21/cong-thuc.md`.
- Tệp test `crates/engine/tests/array_constant_display_scenarios.rs`, chỉ đọc.
- `evidence/scenario-tests-pre-implementation.md`.

Để phân loại lỗi có sẵn, tôi đọc thêm mục CALC-20 trong cùng tệp kiểm thử lại.

Không đọc: `design.md`, `tasks.md`, `evidence/kiem-chung-cai-dat.md`, mã nguồn sản phẩm, diff hay
lịch sử git của mã sản phẩm.

| Tệp | SHA-256 | Khớp bằng chứng trước cài đặt |
|---|---|---|
| `crates/engine/tests/array_constant_display_scenarios.rs` | `2dde633ab75da79c5510b3bd6f3118d9b4ee7ca2070379ed5caf8c32d9f6a81a` | có |
| `proposal.md` | `c512b8386c6899edb5c54773145c1f1e213aa49cdcbb8af11eed3b1839caa7fb` | có |
| `specs/calc/formula-syntax/spec.md` | `1d77b4342d020ee8cb129f1b1297402fdc16798c47597497a10a5a287f97931f` | có |
| `specs/calc/formula-printing/spec.md` | `35e6ce1fc5541cbbefa49b442da3188aaeb937e9411789fb66a86d791dd0ec99` | có |

## 2. Test tự động

Kết quả dưới đây lấy từ lượt chạy sạch cuối, là căn cứ cho kết luận.

| Lệnh | Thời điểm (giờ máy) | Kết quả |
|---|---|---|
| `cargo test -p vietcell-engine --test array_constant_display_scenarios` | 01:42 đến 01:44 | **9 passed; 0 failed; 0 ignored** |
| `cargo test -p vietcell-engine --no-fail-fast` | 01:44 đến 01:50 | **59 tệp chạy test, 659 passed; 0 failed; 0 ignored**, exit 0 |

**Các lần chạy trước được làm lại vì rủi ro build.** `CARGO_TARGET_DIR` dùng chung cho nhiều
worktree của cùng repo, và tên artifact của các worktree trùng nhau. Cargo xét "Fresh" theo mtime,
nên có thể liên kết crate build từ worktree khác mà không báo. Điều phối viên đã xác nhận có build
của nhánh khác chạy cùng thư mục trong lúc kiểm thử.

1. **Lần 1 (00:32), không hợp lệ.** Kết quả: scenario 3 passed; 6 failed, bộ đầy đủ 653 passed;
   6 failed. Cargo không biên dịch lại `vietcell-engine` (`Finished … in 5.68s`). Sáu lỗi giống hệt
   kết quả trước khi sửa, tức test binary được build từ mã của worktree khác.
2. **Lần 2 (00:41 đến 01:06), sau khi `touch` các tệp nguồn.** Kết quả: scenario 9/0/0, bộ đầy đủ
   659/0/0.
3. **Lần sạch (01:19 đến 01:50), sau khi điều phối viên ngừng build.** `touch` lại toàn bộ `crates/`
   và `apps/`. Lệnh `touch` chỉ đổi mtime, không đổi nội dung, và `git status` không thấy thay đổi
   mã. Sau đó build lại CLI, rồi chạy lại test, ma trận round trip và mọi probe. Kết quả trùng lần 2.

Log của cả ba lần được lưu ở mục 8.

## 3. Kết luận theo scenario

### Delta `calc/formula-syntax`: requirement "Entry uses the locale's separators; storage uses the interchange form"

| Scenario | Kết luận | Bằng chứng |
|---|---|---|
| Semicolon-separated arguments under vi-VN | **ĐẠT** | `=SUM(INDEX({1\2;3\4};2;0);MAX({5;6});A1:A2)` cho 16, lưu `SUM(INDEX({1,2;3,4},2,0),MAX({5;6}),A1:A2)`. Xem thêm v12, v38, v46 và test `scenario_round_trip_function_arguments_and_array`. |
| Comma decimal under vi-VN | **ĐẠT** | `=SUM({1,5\-2,5;3\-4})` cho −2, lưu `SUM({1.5,-2.5;3,-4})`. `=SUM(A1:A3;1,5)` cho 7,5. |
| Ambiguous separator is refused with guidance | **CHƯA ĐẠT, do lỗi có sẵn CALC-13, không phải do change này** | `=VLOOKUP(A2,B1:C5,2,FALSE)` và `=IF(A2>0,1,2)` bị từ chối, nhưng thông báo là tiếng Anh `Invalid formula at position 10/11` và không nêu dấu `;`. Delta giữ nguyên scenario này. Không quan sát được vế "ô giữ nội dung cũ" qua CLI, vì script dừng ở lệnh lỗi đầu tiên. |
| Interchange form parses regardless of locale | **ĐẠT** | Mở lại XLSX chứa `COLUMNS({1,2,3})` và `SUM({1,2;3,4})` ở vi-VN, Show Formulas hiện `=COLUMNS({1\2\3})` và `=SUM({1\2;3\4})` (a13). Đổi vi-VN → en-US → vi-VN thì hiển thị đúng theo từng locale (a10). |
| Array constant separators under vi-VN | **ĐẠT** | `=COLUMNS({1\2\3})` = 3, `=ROWS({1;2;3})` = 3. XLSX lưu `COLUMNS({1,2,3})` và `ROWS({1;2;3})`. |

### Delta `calc/formula-printing`: requirement "Dialect controls separators and decimal marks"

| Scenario | Kết luận | Bằng chứng |
|---|---|---|
| Display dialect under vi-VN | **ĐẠT** | Mọi ca vi-VN dùng `;` ngăn đối số và dấu phẩy thập phân, ví dụ `=ROUND(SUM({1,25\2,25});1)+0,5`. |
| Interchange dialect for saving | **ĐẠT, kèm lỗi có sẵn QA-A-01 ngoài phạm vi** | XLSX lưu dấu phẩy và dấu chấm thập phân ở 68/68 ca. Riêng công thức tràn có văn bản mở bằng `{` và đóng bằng `}` thì bị mất cặp ngoặc ngoài (QA-A-01). Bản build không có change này cũng bị y hệt. |
| One formula, two surfaces, no drift | **KHÔNG KIỂM ĐƯỢC ĐẦY ĐỦ (hộp đen)** | Vế "cả hai gọi cùng một bộ in, có test khẳng định" là yêu cầu ở mức mã. Đối chiếu hộp đen: ở 45/58 ca vi-VN, văn bản hiển thị sau khi đổi dấu về dạng interchange trùng đúng công thức trong XLSX. 13 ca còn lại khác nhau chỉ vì chi tiết của định dạng tệp: tiền tố `_xlfn.`/`_xlpm.`, và cặp ngoặc bị bỏ của QA-A-01. Không có khác biệt nào ngoài các điểm đó. |
| Array constants print in the vi-VN entry form | **ĐẠT** | `COLUMNS({1,2,3})` hiển thị `=COLUMNS({1\2\3})`, `SUM({1,2;3,4})` hiển thị `=SUM({1\2;3\4})`. Gõ lại văn bản hiển thị cho cùng công thức lưu và cùng giá trị. |

### Test scenario độc lập (`array_constant_display_scenarios.rs`), lượt sạch: 9/9 ĐẠT

| Test | Kết quả |
|---|---|
| `scenario_array_constant_entry_under_vi_vn_columns_and_rows` | ĐẠT |
| `scenario_stored_array_constants_display_in_vi_vn_entry_form` | ĐẠT |
| `scenario_typed_array_formulas_display_as_typed_under_vi_vn` | ĐẠT |
| `scenario_round_trip_shape_sensitive_arrays` | ĐẠT |
| `scenario_round_trip_two_by_two_array_in_sum` | ĐẠT |
| `scenario_round_trip_function_arguments_and_array` | ĐẠT |
| `scenario_round_trip_decimals_inside_array` | ĐẠT |
| `scenario_function_arguments_and_decimals_outside_arrays_keep_vi_vn_display` | ĐẠT |
| `scenario_round_trip_without_arrays_is_unchanged` | ĐẠT |

## 4. Chạy lại tái hiện của đợt kiểm thử lại (CALC-06 / L-08)

Hai script `evidence/qa/probes/a01_retest_repro.txt` và `a02_retest_reenter.txt`, lượt sạch:

```text
cell.set cell=A1 text="=COLUMNS({1\2\3})"
cell.set cell=B1 text="=SUM({1\2;3\4})"
formulas.showFormulas enabled=true
→ A1: =COLUMNS({1\2\3})
  B1: =SUM({1\2;3\4})
Gõ lại đúng văn bản đang hiển thị vào A2, B2 → CSV: A2 = 3, B2 = 10 (giống A1, B1);
XLSX: A1, A2 = COLUMNS({1,2,3}); B1, B2 = SUM({1,2;3,4})
```

Trước khi sửa, A1 hiển thị `=COLUMNS({1;2;3})` và gõ lại thì ra 1. `{1;2\3;4}` gõ lại thì báo lỗi
cú pháp. **Lỗi CALC-06 không còn tái hiện.**

## 5. Thăm dò thêm (hộp đen, qua CLI, lượt sạch)

### 5.1 Round trip tự động: 68 ca, 68 ĐẠT

Công cụ: `evidence/qa/roundtrip/roundtrip.py`. Danh sách ca: `make_cases.py` và `cases.json`.

Mỗi ca chạy hai phiên:

1. Phiên 1: gõ công thức vào H1, đọc văn bản hiển thị D từ `formulas.showFormulas`, lưu XLSX, xuất
   CSV.
2. Phiên 2 (phiên mới): gõ lại công thức vào H1 và gõ D vào H20.

Ca ĐẠT khi thoả cả năm điều kiện:

- Công thức lưu trong XLSX ở H1 trùng H20.
- Khối giá trị 3×3 tại H1 trùng khối tại H20, nên mảng tràn được so cả khối.
- Văn bản hiển thị của H20 trùng D.
- Giá trị ở H1 đúng giá trị mong đợi.
- Với ba ca mà spec nêu chuỗi cụ thể, D phải đúng chuỗi đó.

Ma trận chạy ba lần, mỗi lần với một bản exe khác nhau (lần 1, lần 2, lần sạch). Kết quả giống hệt
nhau. Bảng chi tiết nằm ở `evidence/qa/roundtrip/roundtrip_table.md`.

| Nhóm | Ca (ID) | Kết quả |
|---|---|---|
| Hình dạng 1×N, N×1, 2×2, 3×3; mảng tràn; ROWS/COLUMNS của hình dạng ngược; mảng 20 phần tử | v01–v10, v41, v42 | 12/12 ĐẠT |
| Số thập phân, số âm, số mũ, TRUE/FALSE, `#N/A`, chuỗi rỗng | v11–v15, v40 | 6/6 ĐẠT |
| Chuỗi chứa `;` `\` `,` `{` `}` trong và ngoài mảng; dấu nháy kép thoát `""` | v16–v29, v43, v47 | 16/16 ĐẠT, chuỗi không bị đổi |
| Mảng lồng trong hàm có đối số: SUMPRODUCT, MMULT, VLOOKUP, MATCH, COUNTIF, XLOOKUP, SORT, LET, LAMBDA, IF, STDEV.S | v30–v39, v48–v50 | 13/13 ĐẠT |
| Hồi quy: toán tử hợp `(A1:A2;B1:B2)`, toán tử giao `A1:B2 A2:B3`, công thức không có mảng | v44, v45, v46 | 3/3 ĐẠT |
| Tên trang có ký tự đặc biệt (`'Q;1,{x}'!`, `'Bảng {a;b}'!`) | v51, v52 | 2/2 ĐẠT, tên trang không bị đổi |
| Tên định nghĩa chứa hằng mảng (`Arr = {1\2\3;4\5\6}`) | v53 | ĐẠT |
| Tham chiếu có cấu trúc (`BangGia[Giá]`, `[[#Headers];[Giá]]`, `[[Giá]:[SL]]`, kèm mảng) | v54–v58 | 5/5 ĐẠT |
| en-US: `{1,2,3}`, `{1;2;3}`, `{1,2;3,4}`, 3×3, thập phân/âm, chuỗi có dấu, tên trang đặc biệt, tham chiếu có cấu trúc | e01–e10 | 10/10 ĐẠT |

Ở mọi ca có bước đánh giá, dòng đầu của `formulas.evaluateFormula` (công thức hiển thị) trùng văn
bản của Show Formulas.

### 5.2 Các bề mặt khác

| Bề mặt | Kết quả |
|---|---|
| Đổi locale khi đã có công thức (a10) | **ĐẠT.** en-US hiển thị `=COLUMNS({1,2,3})`, `=SUM({1,2;3,4},5)`, `=INDEX({"a;b","c,d"},1,2)`. vi-VN hiển thị `{1\2\3}`, `{1\2;3\4};5`, `{"a;b"\"c,d"};1;2`. Gõ ở en-US hay ở vi-VN đều cho cùng công thức lưu. |
| Mở lại XLSX (a13) | **ĐẠT.** Show Formulas và Evaluate Formula hiển thị dạng vi-VN đúng. |
| Nhập CSV với `interpretFormulas=true` (a14) | Quan sát: công thức trong CSV được phân tích theo locale vi-VN, và văn bản hiển thị gõ lại cho cùng công thức. |
| Xuất CSV, ODS, PDF | Cả ba không mang văn bản công thức. CSV và ODS chỉ chứa giá trị. PDF in giá trị kể cả khi bật Show Formulas. Vì vậy không có bề mặt "xuất công thức" nào để kiểm. |
| Định dạng có điều kiện và ràng buộc dữ liệu có hằng mảng (a11, a12) | **Không kiểm được.** CLI không có bề mặt hiển thị công thức của quy tắc: `home.manageRules` chỉ hiện `0: formula (E1:E2)`. Xem quan sát O-4. |
| `formulas.listNames`, `formulas.watchWindow` | Hiện dạng interchange (`Arr [Workbook]: ={1,2,3;4,5,6}`, `=COLUMNS({1,2,3})`). Đây là lỗi có sẵn **CALC-20**: hai lệnh này không dùng bộ hiển thị theo locale. Change này không gây ra lỗi đó và cũng không nhận sửa. |

## 6. Lỗi và quan sát

### Lỗi

| Mã | Mức đề xuất | Mô tả | Liên quan change |
|---|---|---|---|
| QA-A-01 | **Cao** | **Lưu XLSX làm hỏng công thức mảng tràn có văn bản mở bằng `{` và đóng bằng `}`.** Gõ `={1\2\3}` hoặc `={1\2\3}*{4;5}` rồi `file.saveAs`, XLSX ghi `<f t="array" ref="A1:C1">1,2,3</f>` và `<f t="array" ref="A3:C4">1,2,3}*{4;5</f>`. Cặp ngoặc ngoài bị bỏ như thể là ngoặc của công thức mảng CSE. Mở lại, công thức thành `=1;2;3` và `=1;2;3}*{4;5`: sai nghĩa, mất dữ liệu. `=SUM({1\2})` không bị ảnh hưởng. | **Lỗi có sẵn, ngoài phạm vi.** Tái hiện y hệt trên bản build không có change này (exe sạch của worktree `fix-local-time-now-today`, `probes/baseline-without-fix/`). Proposal không đổi bộ ghi tệp, nên lỗi không tính vào kết luận của change. Cần mở mã lỗi mới. |
| (CALC-13) | Trung bình (theo đợt kiểm thử lại) | Lỗi cú pháp báo bằng tiếng Anh và không hướng dẫn dùng `;`. Lỗi này làm scenario "Ambiguous separator is refused with guidance" CHƯA ĐẠT. | Lỗi có sẵn, đã có mã. Không do change này. |
| (CALC-20) | Thấp (theo đợt kiểm thử lại) | Danh sách tên và cửa sổ theo dõi hiện dạng interchange ở vi-VN, kể cả hằng mảng. | Lỗi có sẵn, đã có mã. |

Tái hiện QA-A-01 (`evidence/qa/probes/a15_xlsx_array_braces.txt`, `a15_reopen.txt`):

```text
cell.set cell=A1 text='={1\2\3}'
cell.set cell=A3 text='={1\2\3}*{4;5}'
cell.set cell=A6 text='=SUM({1\2})'
file.saveAs path="…\a15.xlsx"
→ xl/worksheets/sheet1.xml: <f t="array" ref="A1:C1">1,2,3</f>, <f t="array" ref="A3:C4">1,2,3}*{4;5</f>, <f>SUM({1,2})</f>
file.open path="…\a15.xlsx" ; formula.recalculate ; formulas.showFormulas enabled=true
→ A1: =1;2;3   A3: =1;2;3}*{4;5   A6: =SUM({1\2})
```

**Change này không gây ra lỗi mới nào.**

### Quan sát (không phải lỗi)

- O-1: Trong tham chiếu có cấu trúc, gõ `BangGia[[#Headers];[Giá]]` được chấp nhận nhưng hiển thị
  là `BangGia[[#Headers],[Giá]]`, tức dấu phẩy trong ngoặc vuông. Gõ lại cũng được chấp nhận và cho
  cùng công thức, nên nghĩa vẫn giữ. PIC có thể xem có cần hiển thị `;` như Excel vi-VN không.
- O-2: Số dạng mũ được chuẩn hoá khi hiển thị: `{1E3\2,5E-1}` thành `{1000\0,25}`. Nghĩa không đổi.
- O-3: Không lái được GUI (thanh công thức, lưới khi bật Show Formulas). Bề mặt này chỉ được phủ
  gián tiếp: test scenario gọi `display_formula(_, true)`, và theo bằng chứng trước cài đặt thì đó
  là hàm thanh công thức và lưới dùng. Qua CLI, Show Formulas và Evaluate Formula đều đúng.
- O-4: Nguồn công thức của quy tắc định dạng có điều kiện được lưu trong tên ẩn `_vc_cf` ở dạng gõ
  theo vi-VN (`"source":"SUM({1\\2;3\\4})=10"`), còn `cfRule` trong XLSX ghi dạng interchange
  `SUM({1,2;3,4})=10`. Bản build không có change này cũng y hệt. Điểm này nằm ngoài phạm vi hiển
  thị, nhưng nên xem lại cho trường hợp mở tệp ở locale khác.
- O-5: Tên trang chứa `\` bị từ chối ("Tên trang tính chứa ký tự cấm \"), giống Excel.

## 7. Kết luận

- **RT-CALC-06: ĐẠT (agent QA).**
  - 9/9 test scenario độc lập đạt.
  - 68/68 ca round trip hộp đen đạt, cả vi-VN lẫn en-US. Văn bản hiển thị gõ lại cho cùng công thức
    lưu và cùng giá trị; chuỗi và tên trang không bị đổi.
  - Bộ test engine đầy đủ xanh (659/0/0), lấy từ lượt chạy sạch đã build lại toàn bộ từ worktree
    này.
- **Scenario chưa đạt nhưng không do change này:** "Ambiguous separator is refused with guidance",
  vì CALC-13.
- **Không kiểm được đầy đủ:** "One formula, two surfaces, no drift" (yêu cầu ở mức mã), và phần hiển
  thị công thức trong định dạng có điều kiện và ràng buộc dữ liệu.
- **Lỗi mới phát hiện, có sẵn và ngoài phạm vi:** QA-A-01 (Cao).
- Kết luận này do agent đưa ra. Người cần xem lại bằng chứng trước khi dùng cho cổng nghiệm thu.

## 8. Bằng chứng (`evidence/qa/`)

- `logs/tests-final-clean-scenario-and-full.txt`: lượt sạch cuối, gồm test scenario (9/0/0) và bộ
  đầy đủ (659/0/0), kèm dòng `Compiling`/`Dirty` của từng crate.
- `logs/cli-build-clean.txt`: build CLI của lượt sạch và SHA-256 của exe.
- `logs/tests-run2-scenario-rebuilt.txt`, `logs/tests-run2-full-rebuilt.txt`: lần 2.
- `logs/tests-run1-stale-artifact.txt`: lần 1, không hợp lệ vì dùng artifact của worktree khác. Giữ
  lại để minh bạch.
- `roundtrip/`:
  - Công cụ: `roundtrip.py`, `make_cases.py`, `nodrift.py`, `run.sh`, cùng `cases.json`.
  - Kết quả: `roundtrip_report.json` (lượt sạch), `roundtrip_report_rebuiltexe.json` (lần 2),
    `roundtrip_report_firstexe.json` (lần 1), `roundtrip_table.md`, `nodrift_output.txt`.
  - `rt/`: script cùng đầu ra JSON và CSV của từng ca.
- `probes/`: script và đầu ra JSON/CSV của các nhóm sau.

  | Script | Nội dung |
  |---|---|
  | a01, a02 | Tái hiện CALC-06 |
  | a10 | Đổi locale |
  | a11, a12 | Tên, định dạng có điều kiện |
  | a13 | Mở lại tệp |
  | a14 | Nhập CSV |
  | a15 | QA-A-01, kèm `a15.xlsx` |
  | a16 | Dấu phân tách mơ hồ |

- `probes/baseline-without-fix/`: a15 và a12 chạy trên bản build không có change này.

Các đường dẫn trong script trỏ tới thư mục nháp của phiên
(`C:\Users\VUHUY\AppData\Local\Temp\claude\s\079701148534\scratchpad\qa-calc\A`). Muốn chạy lại:

1. Sửa đường dẫn trong script.
2. Đặt `VIETCELL_RECOVERY_DIR` vào một thư mục tạm.
3. Chạy `vietcell-cli.exe script --json < script.txt`.
