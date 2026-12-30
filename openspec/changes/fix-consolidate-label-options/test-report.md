# Báo cáo kiểm thử: fix-consolidate-label-options (RT-ANA-04, RT-ANA-22)

> **Bằng chứng của agent kiểm thử độc lập, chưa phải nghiệm thu của người.** Báo cáo không ghi và
> không thay cho phê duyệt G1, xem xét bằng chứng QA của người, phê duyệt PR hay G2/G3/G4.
> Mọi mức lỗi dưới đây chỉ là mức **đề nghị**. Người quyết định mức, đóng lỗi và chấp nhận rủi ro.

## 1. Bản build và môi trường

| Mục | Giá trị |
|---|---|
| Worktree / nhánh | `plan/wt-fix-consolidate-label-options` / `fix-consolidate-label-options` |
| Revision đã kiểm | `5b3cb1c1f497dc75f3552f674ac21fac3771f233` (HEAD lúc bắt đầu; agent QA không đổi nhánh, không commit) |
| Lệnh build | `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-c cargo build -p vietcell-cli`, exit 0 |
| Exe | `target/wt-c/debug/vietcell-cli.exe`, sha256 `9bb6896731cdac4bcd42180dfa88cd82871e8288e5346fb3e7c74cf5a35e428f` |
| Công cụ | rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 |
| Hệ điều hành | Windows 11 Home Single Language, 10.0.26300.10251 |
| Thời điểm chạy | 2026-12-30, khoảng 11:20–11:45 (+07:00) |
| Cách chạy | `vietcell-cli script --json < <kịch bản>.vcs`, mỗi kịch bản một tiến trình mới, `VIETCELL_RECOVERY_DIR` là thư mục tạm của phiên QA |

Đầu vào (sha256, chi tiết trong `evidence/qa/build-info.txt`):

- `proposal.md`: `f55f14fe…`. Bản này **khác** bản agent viết test trước cài đặt đã dùng (`4e69f6…`),
  vì có đoạn bổ sung ngày 29/12 đưa RT-ANA-22 vào phạm vi. Xem mục 6.
- Delta `specs/analysis/data-tools/spec.md`: `58efb699…`, trùng bản lúc viết test trước cài đặt.
- `crates/engine/tests/consolidate_label_scenarios.rs`: `37e87bd3…`, trùng giá trị ghi trong
  `evidence/scenario-tests-pre-implementation.md`. Tệp test độc lập không bị sửa.

Đã đọc: proposal, delta spec, `openspec/specs/analysis/data-tools/spec.md` (requirement hợp nhất và
requirement "Every data tool…"), `qa/retest-2026-12-21/phan-tich.md` (mục ANA-04, ANA-22),
`repro/phan-tich/R25.vcs` và `R26.vcs`, `evidence/scenario-tests-pre-implementation.md`.
Không đọc: `design.md`, `tasks.md`, `evidence/impl/`, mã nguồn sản phẩm, diff, lịch sử git của code,
và tệp test `consolidate_label_options_impl.rs` của bên cài đặt.

## 2. Lệnh đã chạy

| Lệnh | Kết quả |
|---|---|
| `cargo build -p vietcell-cli` | exit 0 |
| `cargo test -p vietcell-engine --test consolidate_label_scenarios` | exit 0, **8 đạt / 0 lỗi** (`evidence/qa/cargo-test-consolidate.txt`). Trước cài đặt, bộ này có 4 lỗi. |
| `cargo test -p vietcell-engine --test whatif_solver_scenarios` | exit 0, 18 đạt (`evidence/qa/cargo-test-whatif.txt`) |
| `python -I tools/gen.py scripts`, rồi `python -I tools/run.py <exe> scripts out` | 32 kịch bản qua `run.py` và `R26_goc` chạy trực tiếp, cả 33 đều exit 0 (`evidence/qa/out/*/exit.txt`) |
| `python -I tools/verify_big.py out/L1_vung_lon` | 15 000 nhãn, 0 sai (`out/L1_vung_lon/verify.txt`) |

Không chạy toàn bộ `cargo test -p vietcell-engine` (68 tệp test, ổ C chỉ còn khoảng 15 GB). Kết luận
dựa trên kiểm hộp đen qua CLI ở dưới.

Ở mỗi kịch bản, sau lệnh hợp nhất có ô thăm dò `=ISNUMBER(x)`, `=ISTEXT(x)`, `=ISFORMULA(x)`,
`=IFERROR(FORMULATEXT(x);0)`, từ hàng 40 cột A–E. Lý do: CSV xuất ra bọc mọi giá trị trong ngoặc kép,
nên chỉ nhìn CSV không phân biệt được số với chữ. Bản tóm tắt dễ đọc của mọi kịch bản nằm ở
`evidence/qa/tom-tat-ket-qua.txt`.

## 3. Kết quả theo scenario

### Delta: requirement "Consolidation combines several ranges by position or by label"

| Scenario | Kịch bản / test | Kết quả | Bằng chứng |
|---|---|---|---|
| Consolidation by label aligns different orders | `S1a_khac_thu_tu_ca_hai_canh` (cả hai cạnh, đảo cả hàng lẫn cột); `S1b_khac_thu_tu_cot_trai`; test `scenario_consolidation_by_label_aligns_different_orders` | **Đạt** | S1a: Hà Nội 110 / 6, Đà Nẵng 220 / 8, Cần Thơ 330 / 7 dưới "Doanh thu" / "Chi phí", 6 ô đều là số. S1b: Hà Nội 11, Huế 22, Cần Thơ 33, đều là số. `out/S1a…/S1a.csv`, `out/S1b…/S1b.csv` |
| A label missing from one source is reported | `S2_nhan_thieu_ba_nguon` (3 nguồn, Cần Thơ chỉ ở nguồn 2); test `scenario_label_missing_from_one_source_is_reported` | **Đạt** | Hà Nội 9, Huế 7, Cần Thơ 9 (đều là số). Kết quả `done-with-text`: "Đã hợp nhất; có nhãn chỉ có ở một số vùng nguồn: Cần Thơ", kèm cảnh báo tương ứng. Huế và Hà Nội không bị báo. `out/S2…/` |
| Linked consolidation updates | `S3_lien_ket_cap_nhat`; `K1_lien_ket_o_chu_trang_khac`; test `scenario_linked_consolidation_updates` | **Đạt** | H1 = `=SUM(B1,E2)`, H2 = `=SUM(B2,E1)`, đúng ô theo nhãn. Đổi B1 10→15, E1 5→7 rồi `formula.recalculate`: Hà Nội 30→35, Huế 25→27. K1 (nguồn ở trang "Dữ liệu 2", có ô chữ): `=AVERAGE('Dữ liệu 2'!B1,E2)`, cập nhật 2→6 khi ô chữ đổi thành 10. `out/S3…/S3_truoc.csv`, `S3_sau.csv`, `out/K1…/` |
| Non-numeric cells are reported, not coerced (RT-ANA-22) | `S4a_o_chu_average`, `S4b_o_chu_theo_vi_tri`, `S4c_o_chu_trang_khac`, `R25_goc`, `V3_chu_dang_so`; test `scenario_non_numeric_cells_are_reported_not_coerced` | **Đạt** (lưu ý QA-06 về hàm `count`) | S4a (average): Huế = 2, không phải 1, nên ô chữ không bị tính thành 0. Báo "Ô không phải số, không đưa vào kết quả hợp nhất: B2". S4b (theo vị trí): G1 6, H1 6, G2 3, H2 12, báo A2, E1. S4c: báo `'Dữ liệu 2'!B2`, có tên trang vì khác trang đích. R25 dòng 8 (theo vị trí, như ANA-22 gốc): G10 để trống, không còn `0`; H10 = 109; báo A1, A2, B2, D1. V3 (chữ `'7`): bị loại và được báo B1. |
| Consolidation by left-column labels only (RT-ANA-04) | `S5_cot_trai_R26_tham_do`, `R26_goc` (tái hiện gốc nguyên văn), `U1`; test `scenario_consolidation_by_left_column_labels_only` | **Đạt** | G1:H3 = Hà Nội 100, Huế 51, Cần Thơ 9. G1 là chữ, H1:H3 là số, I1 trống, không có hàng tiêu đề. Báo "có nhãn chỉ có ở một số vùng nguồn: Cần Thơ, Hà Nội". `out/R26_goc/R26.csv`, `out/S5…/S5.csv` |

### Requirement liên quan trong spec chính: "Every data tool is a command available headless and reports its effect"

| Scenario | Kịch bản | Kết quả | Bằng chứng |
|---|---|---|---|
| Each operation is one undo step | `U1_hoan_tac_lam_lai`, `U2_hoan_tac_lien_ket` (createLinks=true), `U3_hoan_tac_ghi_de`, `L1_vung_lon` | **Đạt** (giá trị hiển thị; trạng thái đầy đủ dựa vào test) | Một lần `history.undo` cho CSV (giá trị hiển thị của trang đang mở) trùng từng byte với ảnh chụp trước (`cmp` cho U1, U2, U3; L1: A:D trùng nguồn, F:G trống). CSV không so công thức, định dạng hay trang khác. Phần đó dựa vào test `proposal_one_undo_restores_left_column_consolidation`: test so ảnh chụp nội dung và đạt (8/8). `history.redo` cho CSV trùng bản sau hợp nhất (U1). Sau redo, công thức liên kết vẫn chạy: B2 50→60 thì Huế 61 (U2). |
| A partial outcome is not reported as success | S2, S4a–c, R25, V4 | **Không đạt một phần** (QA-04) | Ô chữ và nhãn thiếu được nêu tên, trạng thái `done-with-text`. Riêng giá trị có **nhãn trống** bị bỏ mà không báo (V4), xem QA-04. |
| Automation receives the full effect report | T1, T2, L1 | **Đạt có lưu ý** (QA-07) | Văn bản ghi 20 mục rồi "… (+N)". Mảng `warnings` chỉ có 20 mục, không có mục báo phần còn lại. |

## 4. Trường hợp ngoài spec đã thử

| Kịch bản | Lệnh / dữ liệu | Thực tế | Đánh giá |
|---|---|---|---|
| `F1_bylabels_mot_minh` | `byLabels=true`, không nêu `topRow`/`leftColumn`; Q1,Q2 so với Q2,Q1, hàng đảo thứ tự | Hà Nội 11/22, Huế 33/44, đúng khi dùng cả hai cạnh. Cảnh báo lại ghi "Đã dùng mặc định: topRow = false", "leftColumn = false". | Giá trị đúng như proposal (giữ tương thích). Thông báo ngược với hành vi: QA-03. |
| `F2_chi_hang_dau` | `byLabels=true topRow=true leftColumn=false` | Q1 = 11, 33; Q2 = 22, 44; G1 chữ, G2/H2 số | Đạt theo proposal |
| `F3_bylabels_ca_hai_false` | `byLabels=true topRow=false leftColumn=false`, dữ liệu R26 | Vẫn dùng cả hai cạnh: G1 "", H1 "100" (chữ), I1 "9" (chữ), G2 Huế, H2 50, I2 1. Báo "nhãn chỉ có ở một số vùng nguồn: 100, 9". Hà Nội, Cần Thơ không còn trong kết quả. | Trái proposal ("nêu rõ thì quyết định"): QA-02 |
| `F4_khong_bylabels_cot_trai` | `leftColumn=true` (không có `byLabels`) | Hà Nội 100, Huế 51, Cần Thơ 9; có báo nhãn thiếu | Đúng |
| `F5_cot_trai_khong_neu_toprow` (+ `F5b` chạy lại lần 2), R25 dòng 7 | `byLabels=true leftColumn=true`, **không nêu** `topRow` | Hàng đầu bị coi là tiêu đề, y như RT-ANA-04: G1 "", H1 "100" chữ, I1 "9" chữ, G2 Huế, H2 50, I2 1. Hà Nội, Cần Thơ mất; Huế không thành 51. Cảnh báo lại ghi "Đã dùng mặc định: topRow = false". Hai lần chạy cho cùng kết quả. | **QA-01 (Cao)** |
| `F6_hang_dau_khong_neu_leftcol` | `byLabels=true topRow=true`, không nêu `leftColumn` | Cột trái số (1, 3, 20, 40) bị coi là nhãn hàng. Q1, Q2 không được cộng: kết quả có 4 hàng rời, Q1 chỉ có 10, 30. Cảnh báo ghi "leftColumn = false". | **QA-01 (Cao)** |
| `F7_khong_bylabels_toprow_true` | `byLabels=false topRow=true` | Q1 11, 33; Q2 22, 44 | Đúng |
| `N1_nfc_nfd` | Nguồn 1 NFC "Hà Nội", "Huế"; nguồn 2 cùng chữ dạng NFD | 4 hàng: hai "Hà Nội" (100 và 9), hai "Huế" (50 và 1), trông giống hệt nhau. Báo "Hà Nội, Huế, Huế, Hà Nội" chỉ có ở một số nguồn. | QA-05 |
| `N2_hoa_thuong_khoang_trang` | "HÀ NỘI", "huế", "Huế " (dấu cách cuối) | Gộp không phân biệt hoa thường và bỏ dấu cách: Hà Nội 109, Huế 53. Kết quả `done`, không báo đã gộp các nhãn viết khác nhau. | Spec không nói. Cần người xem (mục 6) |
| `N3_trung_nhan_trong_mot_nguon` | Huế hai lần trong nguồn 1 | Huế = 1+2+3 = 6, Hà Nội được báo nhãn thiếu | Hợp lý |
| `V1_o_trong_average` | Ô giá trị trống, `average` | Huế = 4: ô trống không tính, không bị báo là chữ | Đúng |
| `V2_o_loi` | Ô `=1/0` | Kết quả Hà Nội = `#DIV/0!` (lỗi lan sang, không thành 0). Trạng thái `done`, không cảnh báo. | Không thành 0 âm thầm. Có nên báo không: cần người xem |
| `V4_nhan_trong_co_gia_tri` | Hàng nhãn trống, giá trị 7 | Giá trị 7 biến mất khỏi kết quả, không có cảnh báo | **QA-04** |
| `V5_count_co_chu` | `function=count`, Huế có "abc" | Huế = 2: ô chữ được đếm, không bị báo | QA-06 |
| `T1_25_o_chu` | 25 ô chữ | Văn bản: B1…B20, "… (+5)". `warnings` có 20 mục. | QA-07 |
| `T2_25_nhan_thieu` | 50 nhãn thiếu | Văn bản: 20 tên, "… (+30)". Giá trị 50 hàng đều đúng. | QA-07 |
| `L1_vung_lon` | 10 000 + 10 000 dòng (mở từ CSV), 15 000 nhãn | 0,61 s cho cả kịch bản. 15 000 nhãn, 0 sai, không lặp. Văn bản "… (+9980)". Hoàn tác sạch. | Đạt |
| `S4c`, `K1` | Nguồn ở trang khác, tên có dấu và dấu cách | Tính đúng, báo `'Dữ liệu 2'!B2` | Đạt |
| `U3_hoan_tac_ghi_de` | Vùng đích G1:H3 có sẵn dữ liệu | Dữ liệu cũ bị ghi đè, không có cảnh báo. Hoàn tác khôi phục đúng. | QA-08 |

## 5. Lỗi tìm thấy

### QA-01 · Cao (đề nghị) · Chỉ nêu một cạnh nhãn thì cạnh kia vẫn bị coi là nhãn, mất dữ liệu như RT-ANA-04, và thông báo ghi ngược lại

- Bước tái hiện: chạy `evidence/qa/scripts/R25_goc.vcs` (tái hiện gốc của RT-ANA-22, dòng 7), hoặc
  `F5_cot_trai_khong_neu_toprow.vcs`:
  `data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true`
  (dữ liệu R26, **không** nêu `topRow`).
- Mong đợi: proposal ghi `byLabels=true` dùng cả hai cạnh chỉ khi **không nêu cả** `topRow` lẫn
  `leftColumn`. Ở đây đã nêu `leftColumn`. Chính lệnh cũng báo "Đã dùng mặc định: topRow = false",
  nên kết quả phải như scenario "left-column labels only": Hà Nội 100, Huế 51, Cần Thơ 9.
- Thực tế: G1 "", H1 "100" (chữ), I1 "9" (chữ), G2 Huế, H2 50, I2 1. Hà Nội và Cần Thơ mất, Huế
  không cộng thành 51, và lại báo "100", "9" là nhãn. Trường hợp ngược lại
  (`byLabels=true topRow=true`, không nêu `leftColumn`, F6) cũng sai: cột số bị coi là nhãn hàng,
  Q1/Q2 không được cộng.
- Chạy lại (F5b): cùng kết quả.
- Lý do đề nghị mức Cao: dữ liệu bị mất âm thầm như RT-ANA-04 (Cao), qua một cách gọi nằm ngay trong
  tái hiện gốc R25, và thông báo kết quả nói ngược với điều lệnh thực sự làm.
- Cách hiểu đúng của lệnh khi thiếu một cờ là việc PIC chọn (mục 6). Dù chọn thế nào, thông báo
  "đã dùng mặc định false" cũng không được đi cùng hành vi "true".

### QA-02 · Trung bình (đề nghị) · `topRow=false leftColumn=false` nêu rõ cùng `byLabels=true` vẫn dùng cả hai cạnh

- Bước tái hiện: `scripts/F3_bylabels_ca_hai_false.vcs`, tức
  `byLabels=true topRow=false leftColumn=false` trên dữ liệu R26.
- Mong đợi: proposal, mục What Changes ý 1, ghi "`topRow` và `leftColumn` được nêu rõ thì quyết định
  hàng đầu/cột trái có phải nhãn hay không, kể cả khi `byLabels=true`". Nêu rõ cả hai là false nghĩa
  là không cạnh nào là nhãn. Kết quả phải ghép theo vị trí, hoặc lệnh phải từ chối tổ hợp mâu thuẫn và
  nói rõ lý do.
- Thực tế: dùng cả hai cạnh, cho ra kết quả giống lỗi gốc (Hà Nội, Cần Thơ mất; báo "100, 9" là nhãn).
- Ghi chú: bản build **có** phân biệt "không nêu" với "false nêu rõ" khi cạnh kia là true.
  S5 (`topRow=false` nêu rõ) tôn trọng giá trị false; F5 (không nêu `topRow`) lại coi là true.
  Riêng khi cả hai được nêu rõ là false (F3), bản build gộp vào trường hợp "dùng cả hai".
  Nếu hộp thoại GUI luôn gửi đủ ba cờ thì "chỉ tick theo nhãn" rơi vào đúng trường hợp này. Delta spec
  không có scenario cho trường hợp này. Hành vi agent cài đặt chọn ("dùng cả hai") khớp ý "giữ tương
  thích" của proposal, nhưng trái ý "nêu rõ thì theo giá trị nêu". PIC cần chọn một (mục 6).

### QA-03 · Thấp (đề nghị) · Báo "Đã dùng mặc định: topRow/leftColumn = false" khi lệnh thực ra dùng cả hai cạnh

- Bước tái hiện: `scripts/F1_bylabels_mot_minh.vcs`, tức `byLabels=true` đứng một mình.
- Mong đợi: báo cáo nêu đúng điều đã làm (requirement "reports its effect").
- Thực tế: giá trị đúng (dùng cả hai cạnh), nhưng cảnh báo ghi hai cờ mặc định false. Người dùng CLI
  hoặc agent đọc báo cáo sẽ hiểu sai. Agent viết test trước cài đặt đã nêu nguy cơ này.

### QA-04 · Trung bình (đề nghị) · Giá trị có nhãn trống bị bỏ mà không báo

- Bước tái hiện: `scripts/V4_nhan_trong_co_gia_tri.vcs`. Nguồn 1: A1 Hà Nội | 10, A2 trống | 7.
  Nguồn 2: Hà Nội 20, Huế 4. Lệnh `byLabels=true topRow=false leftColumn=true`.
- Mong đợi: spec chính, requirement "Every data tool… reports its effect", scenario "A partial outcome
  is not reported as success": ô bị bỏ phải được nêu tên.
- Thực tế: kết quả Hà Nội 30, Huế 4. Số 7 ở B2 biến mất. Cảnh báo chỉ nói Huế là nhãn thiếu, không nhắc
  B2.
- Nằm ngoài delta, trong requirement chung của spec chính. PIC quyết định sửa trong change này hay tách
  lỗi riêng.

### QA-05 · Trung bình (đề nghị) · Nhãn tiếng Việt dạng NFC và NFD không được ghép

- Bước tái hiện: `scripts/N1_nfc_nfd.vcs`, cùng chữ "Hà Nội" / "Huế" ở hai dạng chuẩn hóa Unicode.
- Mong đợi: scenario "same Vietnamese row labels… combined correctly". Hai nhãn trông giống hệt nhau
  là cùng nhãn với người dùng. Lệnh đã gộp không phân biệt hoa thường và bỏ dấu cách (N2), nên việc
  không chuẩn hóa Unicode là không nhất quán.
- Thực tế: kết quả có hai hàng "Hà Nội" và hai hàng "Huế" trông giống hệt nhau, Huế không được cộng
  thành 51. Báo "Hà Nội, Huế, Huế, Hà Nội" là nhãn thiếu.
- Văn bản NFD hay đến từ dữ liệu dán từ macOS hoặc web. Đây có thể là lỗi có từ trước, không do change
  này gây ra. Cần người xem về phạm vi.

### QA-06 · Thấp (đề nghị) · `function=count` đếm cả ô chữ và không báo

- Bước tái hiện: `scripts/V5_count_co_chu.vcs`.
- Mong đợi: scenario "Non-numeric cells are reported, not coerced" ghi "those cells are excluded and
  reported". Spec không loại trừ hàm `count`.
- Thực tế: Huế = 2, tức "abc" được đếm, kết quả `done` không có cảnh báo. Với `sum`/`average`, cùng ô
  đó bị loại và được báo.
- Excel đếm mọi ô không trống khi hợp nhất bằng Count, nên đây có thể là chủ ý. Cần PIC chốt nghĩa của
  `count`.

### QA-07 · Thấp (đề nghị) · Mảng `warnings` bị cắt ở 20 mục, không có mục báo phần còn lại

- Bước tái hiện: `scripts/T1_25_o_chu.vcs` (25 ô chữ), `T2_25_nhan_thieu.vcs`, `L1_vung_lon.vcs`.
- Thực tế: văn bản có "… (+5)" / "(+30)" / "(+9980)", nên người đọc biết tổng số. Mảng `warnings` thì
  chỉ có 20 mục và không có mục nào cho biết đã cắt. Địa chỉ B21–B25 không xuất hiện ở đâu.
- Mong đợi: scenario "Automation receives the full effect report… the skipped cells". Một client tự
  động chỉ đọc `warnings` sẽ hiểu là chỉ có 20 ô.

### QA-08 · Thấp (đề nghị, ngoài phạm vi change) · Ghi đè vùng đích có dữ liệu mà không báo

- Bước tái hiện: `scripts/U3_hoan_tac_ghi_de.vcs`. G1:H3 có sẵn chữ, hợp nhất vào G1.
- Thực tế: dữ liệu cũ bị thay, kết quả không nhắc gì. Một lần hoàn tác khôi phục đúng.
- Giống RT-ANA-05 (`analysis.describe`). Đề nghị tách lỗi riêng nếu PIC thấy cần.

## 6. Cần người xem

1. **QA-01 và QA-02: nghĩa của các cờ.** Có 4 tổ hợp: không nêu cạnh nào; nêu một cạnh, cạnh kia
   không nêu; nêu rõ cả hai false; nêu rõ cả hai. Proposal chỉ định nghĩa trường hợp đầu và trường hợp
   "nêu rõ". Bản build xử lý "nêu một cạnh" như "cả hai" (QA-01) và "cả hai false" như "cả hai" (QA-02).
   PIC cần chốt, tốt nhất bằng scenario trong delta, rồi agent kiểm thử viết thêm test theo đó.
2. **GUI.** Agent QA chỉ kiểm qua CLI, chưa kiểm hộp thoại Hợp nhất. Cần người xem: khi chỉ tick "theo
   nhãn", hoặc "theo nhãn" + "cột trái", hộp thoại gửi những cờ nào. Nếu gửi `topRow=false` nêu rõ thì
   tick "cột trái" sẽ đúng. Nếu không gửi thì người dùng GUI gặp QA-01.
3. Gộp nhãn không phân biệt hoa thường và bỏ dấu cách thừa (N2) mà không báo. Có chấp nhận không, có cần
   báo "đã gộp 'HÀ NỘI' vào 'Hà Nội'" không.
4. Ô lỗi (`#DIV/0!`) lan sang kết quả với trạng thái `done` không cảnh báo (V2). Có cần báo không.
5. Nghĩa của `count` (QA-06), và có tính QA-04, QA-05, QA-08 vào change này không.
6. `proposal.md` đã đổi sau khi viết test trước cài đặt (sha `4e69f6…` → `f55f14…`, thêm RT-ANA-22).
   Theo `evidence/scenario-tests-pre-implementation.md`, G1 ghi trong sổ là phê duyệt chung ngày
   28/12, có trước đoạn bổ sung này, và PIC chưa xem đúng proposal/delta. Agent QA **không** coi G1 của
   bản proposal hiện tại là đã có. Người cần xem lại và ghi G1 cho đúng bản này.
7. **Trạng thái kết quả.** Mọi lần hợp nhất có bỏ ô hoặc có nhãn thiếu đều trả `status:
   "done-with-text"`, `success: true`, có `warnings`. Cùng CLI có trạng thái riêng `done-with-warnings`
   (thấy ở `file.open` trong L1). Spec cho phép "success with warnings or partial", nên có thể chấp
   nhận. Nhưng client tự động chỉ xét `status` sẽ hiểu là thành công trơn. Test trước cài đặt cố ý
   không ràng buộc loại kết quả, nên chưa ai kiểm điểm này. Không chặn.
8. Bằng chứng ở đây là của agent. Người cần xem lại bằng chứng QA trước khi tính là QA đã chấp nhận.

## 7. Kết luận của agent

- 5/5 scenario trong delta **Đạt** trên bản `5b3cb1c`, có bằng chứng. Tái hiện gốc R26 (RT-ANA-04)
  cho kết quả đúng. Phần theo vị trí của R25 (RT-ANA-22: chữ thành 0) đã hết. Bộ test độc lập 8/8 đạt.
- Kết luận chung: **CHƯA ĐẠT**, vì QA-01 (đề nghị mức Cao): dòng 7 của chính tái hiện gốc R25
  (`byLabels=true leftColumn=true`, không nêu `topRow`) vẫn mất dữ liệu đúng như RT-ANA-04, và thông
  báo ghi ngược lại. Ngoài ra còn QA-02, QA-04, QA-05 mức Trung bình.
- Theo bằng chứng này, chưa nên ghi đóng RT-ANA-04 hay RT-ANA-22. Lời gọi còn lỗi là dòng 7 của R25,
  tái hiện gốc của RT-ANA-22.
- Đánh giá lựa chọn "chỉ tick theo nhãn thì dùng cả hai cạnh" của agent cài đặt:
  - Không chấm được theo delta, vì delta không có scenario cho trường hợp này.
  - Theo proposal: hợp ý "giữ tương thích" nếu GUI không gửi `topRow`/`leftColumn`; trái ý "nêu rõ thì
    theo giá trị nêu" nếu GUI gửi cả hai là false (QA-02).
  - Chưa kiểm GUI.
- Nếu PIC chốt nghĩa cờ để QA-01 không còn là lỗi, ví dụ yêu cầu luôn nêu đủ cả hai cờ, thì phải ghi
  quyết định đó vào delta, và thông báo "Đã dùng mặc định… = false" vẫn phải sửa cho khớp hành vi.

## 8. Tệp bằng chứng (`evidence/qa/`)

- `build-info.txt`: revision, sha256 exe, rustc/cargo, hệ điều hành, sha256 đầu vào.
- `cargo-test-consolidate.txt`, `cargo-test-whatif.txt`: nhật ký test.
- `tools/gen.py` (sinh kịch bản), `tools/run.py` (chạy), `tools/show.py` (tóm tắt),
  `tools/gen_big.py`, `tools/verify_big.py`, `tools/R25.vcs` (bản sao tái hiện gốc).
- `scripts/*.vcs`: 33 kịch bản, gồm `R26_goc.vcs` nguyên văn và `F5b` (chạy lại F5).
- `out/<kịch bản>/`: JSONL kết quả từng lệnh, CSV xuất, `exit.txt` (mã thoát, thời gian).
  `out/L1_vung_lon/` chỉ giữ JSONL và `verify.txt`. `big.csv`, `L1.csv`, `L1_hoantac.csv` (khoảng
  2 MB) không lưu, vì sinh lại được bằng `gen_big.py` rồi `run.py`.
- `tom-tat-ket-qua.txt`: lệnh không phải `cell.set` kèm kết quả JSON và các hàng CSV có dữ liệu, cho
  mọi kịch bản trừ L1.
