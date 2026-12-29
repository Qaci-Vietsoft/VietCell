# Báo cáo kiểm thử độc lập — `fix-calculate-sheet-dependency-order` (RT-CALC-05)

- Ngày: 2026-12-29.
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: **bằng chứng QA do agent tạo, chưa phải nghiệm thu của con người.** Báo cáo này không
  thay thế phê duyệt G1, việc người duyệt bằng chứng QA, phê duyệt PR hay kết quả G2/G3/G4.
- Đầu vào đã đọc: `proposal.md`, delta `specs/calc/dependency-recalculation/spec.md`, `evidence/*.md`,
  `docs/commands.md`, `vietcell-cli list --json`, mục CALC-05/CALC-07/CALC-09 trong
  `qa/retest-2026-12-21/cong-thuc.md`. **Không** đọc `design.md`, `tasks.md`, diff cài đặt hay lịch sử
  git của mã sản phẩm.

## Bản được kiểm thử

| Mục | Giá trị |
| --- | --- |
| Nhánh / HEAD | `fix-calculate-sheet-dependency-order` @ `a334136c6df34e62de858e088069cef9488c5008` |
| Cây làm việc | sạch trước và sau khi kiểm thử, trừ các tệp QA ghi dưới đây |
| CLI bản sửa (`cli-A.exe`, build debug) | sha256 `0228e0356ce3b3082221412b60f48b13ca81fffac9412154b809110268aabf24` |
| CLI đối chiếu `main` (`cli-main.exe`, build debug từ `plan/wt-main` @ `acd5dc5` lúc 02:58 ngày 2026-12-29 trong một phiên QA trước; tái hiện đúng lỗi gốc `3;30;11`) | sha256 `a64eec001674ff9ed09959247c9b30967ed33de17ed647eed68078a8760146a1` |
| Gốc chung của nhánh với `main` | `4558b36` (`main` hiện tại `acd5dc5` đi trước gốc này) |
| Tệp scenario test độc lập | `crates/engine/tests/calculate_sheet_scenarios.rs`, sha256 `998d21d207b1a11b78ad5b05c8b21344edabd266334ac780a9afc794d8e20535`, **trùng** với giá trị ghi trong `evidence/scenario-tests-pre-implementation.md` (không bị sửa) |

Build qua wrapper có khoá `cb.sh` trên lane `target/wt-clippy` (touch mọi tệp nguồn khi đổi worktree,
`CARGO_INCREMENTAL=0`); không gọi cargo trực tiếp.

## Đã chạy gì

1. `cargo test -p vietcell-engine --test calculate_sheet_scenarios` → **9 passed; 0 failed** (log:
   `evidence/qa/build-and-scenario-tests.log`).
2. `cargo build -p vietcell-cli`, rồi kiểm thử hộp đen qua `vietcell-cli script --json` với 26 kịch bản
   (`evidence/qa/cases_A*.py`; lần chạy đầu của A22 trong `cases_A2.py` dừng ngay vì gõ sai tên lệnh
   `formulas.calculationMode`, được chạy lại trong `cases_A3.py`, harness `evidence/qa/h.py`). Mỗi kịch bản chạy trên **cả** bản sửa và bản
   `main` để tách lỗi có sẵn. Giá trị đọc bằng `file.exportCsv` (trang đang chọn); kết quả thô ở
   `evidence/qa/outA*.jsonl` (bản sửa) và `outA*_main.jsonl` (main).

Khả năng quan sát "stale" qua CLI: không có lệnh nào trả trạng thái stale theo từng ô. Dấu hiệu gián
tiếp duy nhất là cảnh báo "Đang tính thủ công. Nhấn F9 để cập nhật kết quả" trong kết quả lệnh. Phần
"không còn báo stale" của scenario vì vậy được kiểm chủ yếu bằng scenario test (cờ `dirty`).

## Kết luận theo scenario

| Scenario / điều kiện | Bằng chứng | Kết quả |
| --- | --- | --- |
| Delta *Calculating one sheet evaluates its chains in order*: A1 1→3, `formulas.calculateSheet` → B1 = 30, C1 = 31 | scenario test `scenario_calculate_sheet_evaluates_two_link_chain_in_order`; CLI A01: `3;30;31` (main: `3;30;11`) | **ĐẠT** |
| … mọi công thức của trang được tính sau công thức nó đọc (chuỗi dài, ngược địa chỉ, zig-zag, vùng) | scenario tests chuỗi dài/zig-zag/vùng; CLI A03 (`Z9→F1→E1→D5→A9→A1`: 80/81, main 48), A04 (SUM, AVERAGE, `SUM(B:B)`, SUMPRODUCT: 44; 52,8; 44; 292, main 30; 36; 30; 152) | **ĐẠT** |
| … công thức ở trang khác giữ giá trị đã có | scenario tests hai trang; CLI A05 (`Trang 2` giữ `12;24`), A06, A07 (`Trang 2`!A1 giữ 10) | **ĐẠT** |
| … công thức của trang không còn bị báo stale | scenario test (cờ `dirty`); CLI: kết quả `calculateSheet` không còn cảnh báo chế độ thủ công (main còn cảnh báo) | **ĐẠT** (qua scenario test; CLI chỉ quan sát gián tiếp) |
| Proposal: trang đang chọn đọc công thức trang khác bằng giá trị đã lưu | CLI A05 (tính `Trang 2` đọc `'Trang 1'!C1` = 31 → 32;64), A06 (đọc giá trị cũ 11 của trang chưa tính → 12;24), A07 (chuỗi sang trang khác rồi quay lại: B1 = 11 từ giá trị đã lưu 10; sau F9 31;62) | **ĐẠT** |
| Proposal: `NOW()`/`TODAY()` cùng đồng hồ với tính lại toàn bộ | CLI A10: `=HOUR(NOW())` = 21 và `=TODAY()` = 46384 qua cả `calculateSheet` và F9 | **ĐẠT** về tính nhất quán. Giờ là UTC (04:5x giờ máy UTC+7), đúng hạn chế đã khai báo, không tính là lỗi của change này |
| Gốc *Manual mode shows staleness* | `cell.set` ở chế độ thủ công vẫn trả cảnh báo "Đang tính thủ công…" (A20, A22, A24) | **ĐẠT** (không hồi quy) |
| Gốc *Full recalculation ignores the cache* (F9 làm đối chứng) | scenario tests `control_*`; CLI A02, A06, A07, A12 | **ĐẠT** (không hồi quy) |
| Gốc *Automation can set and read the mode* | không kiểm lại riêng (ngoài phạm vi delta) | KHÔNG KIỂM (ngoài phạm vi) |

## Ca biên đã chọn (bản sửa so với main)

| Ca | Bản sửa | Main | Nhận xét |
| --- | --- | --- | --- |
| A08 vòng tham chiếu, tính lặp tắt | `#CALC!;#CALC!;10;2`, giống F9 | giống | ĐẠT; không treo |
| A09 vòng tham chiếu, tính lặp bật | `#CALC!` giống F9 | giống | Lỗi có sẵn CALC-09 (tính lặp không được áp dụng), không phải của change này |
| A10/A19 hàm biến động `RAND`, `RANDBETWEEN` | `calculateSheet` cho đúng giá trị như F9; hai ô `RAND()` khác nhau | `calculateSheet` cho giá trị khác F9, hai ô `RAND()` **trùng nhau** (0,7187…) | Bản sửa nhất quán với F9. Có sẵn trên main: F9 và chế độ tự động luôn cho cùng một dãy RAND, không rút số mới. Ngoài phạm vi |
| A11/A20/A21 hoàn tác sau `calculateSheet` | undo lần 1 trả kết quả về giá trị cũ (A1 vẫn 3, B1/C1 = 10/11); undo lần 2 trả A1 = 1; tính lại → `1;10;11`; undo rồi redo → `3;30;31` | như vậy, nhưng giá trị sau tính là `3;30;11` | Giống hành vi của F9 trên main (A12). Không có hồi quy về giá trị |
| A26 `calculateSheet` khi không có giá trị nào đổi, sau undo | xoá ngăn redo ("Không có thao tác để làm lại") | redo vẫn chạy | Xem QA-A-02 |
| A13 chế độ tự động | `1;10;11` → sửa A1 = 5 → `5;50;51`; `calculateSheet` không đổi gì | giống | ĐẠT |
| A14 công thức nhập khi đang thủ công | D1 `=C1*2` được tính = 62 | 22 | ĐẠT |
| A15 tên chứa công thức, tên LAMBDA, `INDIRECT`, tham chiếu 3-D, `LET` | `7;90;31;103;61`, trùng F9 | `7;30;11;103;21` | ĐẠT |
| A16 quay lại tự động sau khi tính một trang | `Trang 2` được cập nhật = 32 | giống | ĐẠT |
| A17/A23 lưu XLSX rồi mở lại (cùng tiến trình và tiến trình mới) | `3;30;31` | `3;30;11` | ĐẠT |
| A18 lỗi lan truyền, `IFERROR`, văn bản | `2;1;1;duong` | `2;1;-1;am` | ĐẠT |
| A24 trang trống; công thức văn bản `&` | không lỗi; `xyz!` | giống | ĐẠT |

## Lỗi / quan sát

### QA-A-01 — Trung bình (đề xuất) — Kết quả `calculateSheet` không còn báo còn công thức stale ở trang khác

- Hiện tượng: sau `formulas.calculateSheet` trên `Trang 1`, công thức ở `Trang 2` vẫn giữ giá trị cũ
  (đúng spec), nhưng kết quả lệnh là `done` và không có cảnh báo "Đang tính thủ công. Nhấn F9…".
  Watch window cho `'Trang 2'!A1: 12` (giá trị cũ) cạnh `'Trang 1'!C1: 31`, không có dấu hiệu stale.
  Lệnh sửa đổi tiếp theo (`cell.set`) lại có cảnh báo.
- Tái hiện (A22): `file.new`; A1=1, B1=`=A1*10`, C1=`=B1+1`; `sheet.add name="Trang 2"`; ở `Trang 2`
  A1=`='Trang 1'!C1+1`; về `Trang 1`; `formula.calculationMode mode=manual`; A1=3;
  `formulas.calculateSheet` → `{"status":"done", "warnings":[]}`.
- Spec: delta chỉ yêu cầu công thức của *trang đó* hết stale. Requirement gốc yêu cầu báo stale ở chế
  độ thủ công "until a recalculation is requested". Chưa rõ việc tính một trang có tính là "đã yêu cầu
  tính lại" cho cả sổ hay không. Cờ `dirty` của trang kia vẫn đúng (scenario test
  `derived_other_sheet_formulas_remain_stale_after_calculating_active_sheet` đạt). Chỉ có báo cáo trong
  kết quả lệnh là mất. PIC cần quyết định.
- Có trên main: **không — phát sinh trong nhánh này.** Trên main, lệnh luôn cảnh báo vì đánh dấu lại
  stale cả trang vừa tính.
- Lý do đề xuất Trung bình: theo cách đọc thông thường của requirement gốc, chưa có yêu cầu tính lại nào
  cho trang kia, mà người dùng thấy giá trị cũ không kèm cảnh báo, cùng loại hậu quả với RT-CALC-05.
  Không chặn: giá trị và cờ `dirty` đúng, lệnh sửa đổi kế tiếp lại cảnh báo.

### QA-A-02 — Thấp (đề xuất, quan sát) — `calculateSheet` xoá ngăn redo cả khi không có giá trị nào đổi

- Tái hiện (A26): chuỗi trên, `mode=manual`, A1=3, `history.undo`, `formulas.calculateSheet`,
  `history.redo` → "Không thực hiện được: Không có thao tác để làm lại…". Trên main thì redo chạy (A1 = 3).
- Đây là hành vi giống F9 (`formula.recalculate`) đã có trên main (A25 cho cùng thông báo ở cả hai bản).
  Không vi phạm delta. Ghi lại để PIC biết có thay đổi hành vi hoàn tác.

### Không tính là lỗi của change này

- CALC-09 (tính lặp không có tác dụng), CALC-07 (`NOW`/`TODAY` theo UTC, hạn chế đã khai báo): có sẵn.
- `RAND` không đổi khi F9: có sẵn trên main. Bản sửa chỉ làm `calculateSheet` khớp với F9.
- `formulas.calculationOptions` gọi không tham số báo "Chế độ tính: Tự động" dù trước đó đã đặt thủ
  công (A22). Cả hai bản đều vậy. Nhiều khả năng lệnh này áp tham số mặc định `mode`. Chưa điều tra.

## Kết luận chung

**ĐẠT** (bằng chứng QA của agent). Scenario delta và các ý trong proposal đều đạt trên bản đã build.
9/9 scenario test độc lập đạt, tệp test không bị sửa. Không có lỗi Chặn/Cao. QA-A-01 (Trung bình, phát sinh
trong nhánh này) và QA-A-02 (Thấp, hành vi mới giống F9) cần PIC xem. Báo cáo này chưa phải nghiệm thu: vẫn cần người duyệt
bằng chứng QA, phê duyệt PR và CI xanh theo quy trình.

## Tệp bằng chứng

`evidence/qa/`: `h.py`, `show.py` (harness), `cases_A.py`, `cases_A2.py`, `cases_A3.py` (kịch bản),
`outA*.jsonl` (kết quả bản sửa), `outA*_main.jsonl` (kết quả main), `build-and-scenario-tests.log`,
`binaries.sha256`.
