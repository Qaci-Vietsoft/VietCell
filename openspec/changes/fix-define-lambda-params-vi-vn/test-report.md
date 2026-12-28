# Báo cáo kiểm thử độc lập — `fix-define-lambda-params-vi-vn` (RT-CALC-03)

- Ngày: 2026-12-29.
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: **bằng chứng QA do agent tạo, chưa phải nghiệm thu của con người.** Báo cáo này không
  thay thế phê duyệt G1, việc người duyệt bằng chứng QA, phê duyệt PR hay kết quả G2/G3/G4.
- Đầu vào đã đọc: `proposal.md`, delta `specs/model/defined-names-and-tables/spec.md`, `evidence/*.md`,
  `docs/commands.md`, `vietcell-cli list --json`, mục CALC-03 trong `qa/retest-2026-12-21/cong-thuc.md`,
  `docs/huong-dan-su-dung/README.md` (sản phẩm bàn giao ghi trong proposal). **Không** đọc `design.md`,
  `tasks.md`, diff cài đặt hay lịch sử git của mã sản phẩm.

## Bản được kiểm thử

| Mục | Giá trị |
| --- | --- |
| Nhánh / HEAD | `fix-define-lambda-params-vi-vn` @ `a331ec66416534d2c45a20f32129dbc453739819` |
| Cây làm việc | sạch trước và sau khi kiểm thử, trừ các tệp QA ghi dưới đây |
| CLI bản sửa (`cli-B.exe`, build debug) | sha256 `7a5fa9023d1f9ef614d94e385dacdbf71556148d290d517d52ad9c9de9dc0974` |
| CLI đối chiếu `main` (`cli-main.exe`, build từ `plan/wt-main` @ `acd5dc5`) | sha256 `a64eec001674ff9ed09959247c9b30967ed33de17ed647eed68078a8760146a1` |
| Gốc chung của nhánh với `main` | `4558b36` |
| Tệp scenario test độc lập | `crates/engine/tests/define_lambda_scenarios.rs`, sha256 `74f303fe8348c072cf1ec07f22985a0a82809481b02e97c8844567cfc490790e`, **trùng** với giá trị ghi trong `evidence/scenario-tests-pre-implementation.md` (không bị sửa) |

Build qua wrapper có khoá `cb.sh` trên lane `target/wt-clippy`; không gọi cargo trực tiếp.

## Đã chạy gì

1. `cargo test -p vietcell-engine --test define_lambda_scenarios` → **15 passed; 0 failed**
   (`evidence/qa/build-and-scenario-tests.log`).
2. `cargo test -p vietcell-engine --test qa_fuzz qa_fuzz_large_data_stays_within_time_bounds -- --exact
   --test-threads=1`, chạy riêng một lần → **ok, 1 passed**, mất 72,53 s (ngưỡng trong test: nhập < 120 s,
   lưu+đọc < 30 s). Không đo tải máy trong lúc chạy; khi test kết thúc thì khoá của lane build kia
   (`target/wt-impl.lock`) đang tồn tại (`evidence/qa/qa-fuzz-alone.log`). Thời gian chạy chiếm khoảng
   60 % ngưỡng 120 s, nên test có thể đỏ thất thường khi máy tải nặng, đúng như ghi nhận trước đây; lần
   chạy này đạt.
3. `cargo build -p vietcell-cli`, rồi kiểm thử hộp đen qua `vietcell-cli script --json`: 35 kịch bản chức
   năng, 16 ca từ chối (mỗi ca chạy ở một tiến trình riêng) và 24 ca so sánh việc kiểm tên giữa
   `formulas.defineLambda` và `formula.defineName` ở en-US/vi-VN (`evidence/qa/cases_B*.py`). Mỗi kịch
   bản chạy trên cả bản sửa và bản `main`. Kết quả thô ở `evidence/qa/outB*.jsonl` và `outB*_main.jsonl`.

## Kết luận theo scenario

Delta *A named lambda is defined from parameters and a body*:

| Điều kiện | Bằng chứng (CLI, vi-VN trừ khi ghi khác) | Bản sửa | Main | Kết quả |
| --- | --- | --- | --- | --- |
| Ví dụ chuẩn: `Cong`, `a;b`, `a+b*2` → `=Cong(1;2)` = 5 | B01, scenario test | 5; `listNames`: `=LAMBDA(a,b,a+b*2)` | "Invalid formula at position 10" | **ĐẠT** |
| Ngăn bằng dấu phẩy / khoảng trắng / `; ` | B02, B03, B04 | 5 / 5 / 5 | lỗi | **ĐẠT** |
| Phần rỗng bị bỏ: `;a;;b;`; trộn `a, b; c`; khoảng trắng và tab thừa | B09, B10, B11 | 12; 123; 123 | lỗi | **ĐẠT** |
| Đúng thứ tự tham số: `a;b;c`, `a-b-c*10` → `=Tru3(100;20;3)` | B05 | 50 | lỗi | **ĐẠT** |
| Nhiều tham số (10 tên không chứa chữ số: `mot;hai;…;muoi`, thân `mot+hai*2+…+muoi*10`) | B35 | `=Muoi(1;…;1)` = 55, `=Muoi(0;…;0;1)` = 10 | lỗi | **ĐẠT** |
| Một tham số: `x`, `x*2` → 42 | B06 | 42 | lỗi (đúng mô tả RT-CALC-03) | **ĐẠT** |
| Không tham số (bỏ `params` / `params=""`) | B07, B08 | 2 / 2 | 2 / 2 | **ĐẠT** |
| Thân hàm theo dạng công thức locale: `IF(a>0;a*1,5;0)`, chuỗi chứa `;` và `,` (`s&";x,y"`) | B14, B13 | 3 và 0; `q;x,y` | lỗi | **ĐẠT** |
| Gọi từ ô với tham chiếu ô, tính lại khi ô đổi, lồng trong hàm khác | B15 | `=Cong(A1;A2)` = 14 sau A1 = 10; `=SUM(Cong(1;1);Cong(A1;0))` = 13 | lỗi | **ĐẠT** |
| Tên/tham số tiếng Việt có dấu | B18 (`TổngHai`, `đơn_giá;số_lượng`) | 12 | lỗi | **ĐẠT** |
| Đối chứng en-US cùng thân hàm với `,` | B21 (`a,b`), B24 (`IF(a>0,a*1.5,0)`) | 5; 3 | 5; 3 | **ĐẠT** |
| en-US ngăn bằng khoảng trắng (hành vi mới) | B22 | 5 | `#VALUE!` (`LAMBDA(a b,…)`) | **ĐẠT** |
| en-US với `a;b` (proposal chấp nhận cả ba dấu) | B23 | 5 | lỗi | Quan sát, khớp lựa chọn trong proposal |
| en-US, thân hàm viết dạng vi-VN | B25 | từ chối rõ ràng ("Invalid formula at position 16") | giống | Đúng như mong đợi (thân hàm theo locale đang dùng) |
| Định nghĩa ở vi-VN rồi dùng ở en-US và ngược lại (lần chạy B26 trong `outB.jsonl` hỏng do kịch bản đổi locale trước khi nhập `=Cong(1;2)`, lỗi của kịch bản chứ không phải của sản phẩm; B26b thay thế) | B26b, B32 | `=Cong(1;2)` = 5, sau đổi locale `=Cong(3,4)` = 11; định nghĩa en-US, gọi vi-VN = 5 | vi-VN lỗi | **ĐẠT** |
| Lưu XLSX / mở lại | B29–B31 | `workbook.xml`: `_xlfn.LAMBDA(_xlpm.a,_xlpm.b,_xlpm.a+_xlpm.b*2)`, `_xlfn.LAMBDA(_xlpm.x,_xlpm.x*2)`, `_xlfn.LAMBDA(1+1)` (dấu phẩy, đúng dạng Excel). Mở lại ở vi-VN và en-US: giá trị lưu sẵn 5; 42; 2. Sau `formula.recalculate` vẫn 5; 42; 2, và `=Nhan(5)+Hai()` = 12 ở cả hai locale (B30b, B31b). Gọi mới `Cong(2;3)` / `Cong(2,3)` = 8, nhập lại `=Cong(10;20)` = 50, `=Nhan(7)` = 14 (B36) | không định nghĩa được | **ĐẠT** (chưa mở bằng Excel thật) |
| Thay định nghĩa: `replace=true` / không có `replace` | B27, B28 | đổi thành `a*b` (= 2); không có `replace` thì từ chối "Tên đã tồn tại…" | lỗi | **ĐẠT** |
| Sai số đối số (`Cong(1)`, `Cong(1;2;3)`, `Cong()`) | B16 | `#VALUE!` ×3, không treo | lỗi | **ĐẠT** |
| Biến không khai báo trong thân hàm | B17 | `#NAME?` | lỗi | **ĐẠT** |
| Thân rỗng / sai cú pháp; tham số `1x`, `a(b`, `a"b` | N10, N12–N15 | từ chối, không để lại tên nào | — | **ĐẠT** |
| Proposal: bỏ cảnh báo "Định nghĩa LAMBDA đang lỗi" khỏi hướng dẫn | `docs/huong-dan-su-dung/README.md` | không còn cảnh báo (main còn ở dòng 236) | — | **ĐẠT** |
| Tham số `comment` | B19 | lệnh chạy được; `formulas.listNames` không hiển thị chú thích | — | KHÔNG KIỂM ĐƯỢC (không có lệnh CLI nào đọc chú thích) |

## Lỗi

Cả hai lỗi dưới đây nằm **ngoài** scenario delta và **có sẵn trên main** (đường en-US của cùng lệnh). Bản
sửa làm chúng xuất hiện thêm ở vi-VN, vì trước đây ở vi-VN lệnh luôn thất bại trước khi tới bước này.

### QA-B-01 — Trung bình (đề xuất) — `formulas.defineLambda` không kiểm tra tên hợp lệ

- Hiện tượng: lệnh nhận các tên `1abc`, `A1`, `AB12`, `F1`, `R1C1`, `Cong Hai` (có khoảng trắng) và tên dài
  300 ký tự. Với cùng các tên này, `formula.defineName` từ chối: "Nhập tên hợp lệ, không dùng địa chỉ ô
  hoặc tham chiếu R1C1". Tên sai được ghi vào XLSX nguyên văn
  (`<definedName name="Cong Hai">`, `<definedName name="A1">`), và tệp mở lại vẫn chứa các tên đó. Theo
  quy tắc đặt tên của Excel, các tên này không hợp lệ, nên có thể Excel sẽ đòi sửa tệp. Chưa kiểm bằng
  Excel thật. `=1abc(4)` không nhập được ("Invalid formula at position 1"). Tên `SUM` được cả hai lệnh
  nhận, nhưng `=SUM(4)` vẫn gọi hàm có sẵn (= 4), không gọi lambda.
- Tái hiện: `file.new`; `data.setLocale locale=vi-VN`;
  `formulas.defineLambda name="Cong Hai" params="a" body="a"` → `done`;
  `formulas.defineLambda name=A1 params="a" body="a"` → `done`; `file.saveAs path=b33.xlsx`; mở
  `xl/workbook.xml` (B33/B34, V_*_dl_* trong `outB2.jsonl`).
- Spec: vi phạm requirement gốc *Defined names have scope and validity rules* trong
  `openspec/specs/model/defined-names-and-tables/spec.md`. Requirement này quy định tên SHALL bắt đầu
  bằng chữ cái, `_` hoặc `\`, SHALL NOT là địa chỉ ô ở cả hai kiểu ghi, SHALL NOT chứa khoảng trắng.
  Scenario *A name that looks like a reference is rejected* cũng yêu cầu lệnh thất bại và giải thích.
- Có trên main: **có**, ở en-US (V_en_dl_1abc, V_en_dl_A1 cho `done` trên `cli-main.exe`). Ở vi-VN,
  trước đây lỗi bị che vì lệnh luôn thất bại. Nay lỗi xuất hiện thêm ở vi-VN.

### QA-B-02 — Thấp (đề xuất) — Tham số không hợp lệ được nhận, lambda luôn trả `#VALUE!`

- Hiện tượng: lệnh nhận tham số là địa chỉ ô (`A1`, `p1;p2;…;p8` — `p1` là địa chỉ ô; `x1` cùng loại nhưng chưa thử riêng), tham
  số trùng (`a;a`) và `TRUE`. `formula.defineName` từ chối cùng các định nghĩa đó. Kết quả là một lambda
  luôn trả `#VALUE!`. Tên tham số còn bị viết hoa (`LAMBDA(P1,P2,…)`) và ghi vào XLSX thiếu tiền tố
  `_xlpm.` (`_xlfn.LAMBDA(P1,P2,P1+P2)`). Người dùng hay đặt tên kiểu `p1`, `x1`, nên dễ gặp mà không có
  gợi ý nào.
- Tái hiện: vi-VN, `formulas.defineLambda name=Tong8 params="p1;p2;p3;p4;p5;p6;p7;p8" body="p1+p2*2+…"`
  → `done`; `=Tong8(1;1;1;1;1;1;1;1)` → `#VALUE!` (B12; N07, N09, N16; B33).
- Có trên main: **có**, ở en-US (V_en_dl_pA1, V_en_dl_pdup, V_en_dl_pTRUE cho `done` trên main).

Đề xuất: xử lý QA-B-01 và QA-B-02 trong một change riêng (kiểm tên và tham số giống `formula.defineName`).
Không chặn change này: delta không quy định cách xử lý tên hay tham số không hợp lệ, và cả hai lỗi đã có
sẵn trên main (QA-B-01 vi phạm một requirement gốc đã có từ trước).

## Kết luận chung

**ĐẠT** (bằng chứng QA của agent) cho scenario delta và các ý trong proposal. 15/15 scenario test độc lập
đạt, tệp test không bị sửa. Test thời gian `qa_fuzz_large_data_stays_within_time_bounds` chạy riêng thì
đạt (72,53 s/120 s). Có 2 lỗi ngoài phạm vi, có sẵn trên main: QA-B-01 (Trung bình) và QA-B-02 (Thấp).
Không có lỗi Chặn/Cao. Báo cáo này chưa phải nghiệm thu: vẫn cần người duyệt bằng chứng QA, phê duyệt PR
và CI xanh theo quy trình.

## Tệp bằng chứng

`evidence/qa/`: `h.py`, `show.py` (harness), `cases_B.py` … `cases_B4.py` (kịch bản),
`outB*.jsonl` (kết quả bản sửa), `outB*_main.jsonl` (kết quả main), `build-and-scenario-tests.log`,
`qa-fuzz-alone.log`, `binaries.sha256`.
