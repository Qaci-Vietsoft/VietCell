# Báo cáo kiểm thử độc lập — fix-local-time-now-today (RT-CALC-07)

- Ngày: 2026-12-29
- Người thực hiện: **agent kiểm thử độc lập (agent QA)**, chạy trong phiên riêng, không phải agent cài đặt.
- Trạng thái: **bằng chứng QA của agent, chưa phải nghiệm thu của người.** Người cần xem lại báo cáo này. Báo cáo không ghi phê duyệt G1, chữ ký, phê duyệt PR hay kết quả G2/G3/G4 nào.
- Revision kiểm thử: `5caddeb06c17a21489a03ddbf3dc52c562472f3e`, worktree `plan/wt-fix-local-time-now-today`. Trước và sau khi chạy, `git status` chỉ có các tệp QA mới.
- Máy: Windows 11, múi giờ hệ điều hành `SE Asia Standard Time` (UTC+7), Git Bash. Toolchain cargo/rustc 1.100.1. `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy` (dùng chung), bản debug.
- Bản CLI dùng cho lượt chạy sạch: build lúc 01:13 ngày 2026-12-29 từ revision trên, SHA-256 `d3e1e1e334069b1859d488cf0f4b8c7003d9a1784528eb091525cf92fa692d57`. Log có dòng `Compiling …` cho mọi crate của workspace từ đường dẫn của worktree này. Mọi lệnh đều chạy trên bản sao exe để trong thư mục nháp.
- **Thời điểm kiểm thử có giá trị đặc biệt.** Mọi lượt chạy diễn ra từ 00:01 đến 01:34 giờ máy ngày 29/12/2026, tức 17:01 đến 18:34 UTC ngày 28/12/2026. Trong suốt khoảng này **ngày địa phương đã sang hôm sau so với ngày UTC**. Đây là vế mà bằng chứng trước cài đặt chưa kiểm được. Với lỗi cũ, `TODAY()` sẽ ra 46384 (28/12); giá trị đúng là 46385 (29/12).

## 1. Đầu vào đã dùng

Đã đọc:

- `proposal.md`
- delta `specs/calc/evaluation/spec.md`
- mục CALC-07 và dòng C-12 trong `qa/retest-2026-12-21/cong-thuc.md`
- tệp test `crates/engine/tests/local_time_now_scenarios.rs` (chỉ đọc)
- `evidence/scenario-tests-pre-implementation.md`

Không đọc: `design.md`, `tasks.md`, `evidence/kiem-chung-cai-dat.md`, mã nguồn sản phẩm, diff hay lịch sử git của mã sản phẩm.

| Tệp | SHA-256 | Khớp bằng chứng trước cài đặt |
|---|---|---|
| `crates/engine/tests/local_time_now_scenarios.rs` | `6292f80be782e690bb0f1f8a6b14d4cf1e814fdc77860deb16ccfdf547bb88e7` | có |
| `proposal.md` | `2659aaf142fc166e94963f3304a7680aa0ec955bf1aa8e272193e9e301033d07` | có |
| `specs/calc/evaluation/spec.md` | `45fc43d0df4972ac6e759f77792fda957bb5298851f94d18e549afbf2e7457c4` | có |

## 2. Test tự động

Kết quả của lượt chạy sạch, là lượt dùng để kết luận:

| Lệnh | Thời điểm (giờ máy / UTC) | Kết quả |
|---|---|---|
| `cargo test -p vietcell-engine --test local_time_now_scenarios -- --nocapture` | 01:14:01 đến 01:14:13 / 18:14 ngày 28 | **2 passed; 0 failed; 0 ignored** |
| `cargo test -p vietcell-engine --no-fail-fast` | 01:14:13 đến 01:17:23 / 18:17 ngày 28 | **59 tệp chạy test, 652 passed; 0 failed; 0 ignored**, exit 0 |

**Các lần chạy trước được làm lại vì có rủi ro build.** Thư mục target dùng chung giữa nhiều worktree của cùng repo. Cargo coi artifact là "Fresh" theo mtime, nên có thể liên kết crate đã build từ worktree khác mà không báo gì. Điều phối viên xác nhận trong lúc tôi chạy đã có build của nhánh khác trên cùng thư mục. Vì vậy:

1. Lần chạy đầu lúc 00:10 (scenario 2/0/0) và 00:18 đến 00:27 (đầy đủ 652/0/0) không chứng minh được nguồn gốc của mọi crate. Khi đó chỉ `vietcell-engine` được biên dịch từ worktree này.
2. Tôi `touch` mọi tệp trong `crates/` và `apps/`, rồi chạy lại hai lần. Việc `touch` chỉ đổi mtime, không đổi nội dung. Lần build lại lúc 01:09 cho 2/0/0 và 652/0/0. Lượt sạch lúc 01:13 đến 01:17 cho kết quả ở bảng trên. Cả hai lần đều có `Compiling` từ đường dẫn của worktree này cho mọi crate bị đổi.
3. Các lệnh CLI dưới đây được chạy lại bằng exe của lượt sạch. Kết quả trùng với lần đầu, trừ giờ phút do thời gian trôi.

## 3. Kết luận theo scenario (delta `calc/evaluation`)

Requirement: "Evaluation is deterministic and side-effect free".

| Scenario | Kết luận | Bằng chứng |
|---|---|---|
| Same state gives the same result | **KHÔNG KIỂM RIÊNG** | Delta không đổi scenario này. Chỉ có bằng chứng hồi quy gián tiếp: bộ test engine đầy đủ xanh. |
| Evaluation does not write | **KHÔNG KIỂM RIÊNG** | Như trên. Đây là khẳng định ở mức mã/corpus, hộp đen không kiểm được. |
| Independent cells are order-insensitive | **KHÔNG KIỂM RIÊNG** | Như trên. |
| NOW and TODAY use local time | **CHƯA ĐẠT** (lỗi QA-B-01) | Các đường đạt và đường lỗi chi tiết ở mục 3.1. |
| One instant per recalculation | **ĐẠT** | Test `every_now_cell_in_one_recalculation_shows_the_same_instant` đạt (150 ô `=NOW()` và 150 ô `=NOW()+0` bằng nhau từng bit). Qua CLI, A1 và B1 cùng chứa `=NOW()` cho cùng giá trị `46385,0514999812` (b04). |
| (Vế "fallback UTC khi không xác định được độ lệch") | **KHÔNG KIỂM ĐƯỢC** | Không giả lập được việc hệ điều hành không trả được múi giờ. |

### 3.1 Chi tiết scenario "NOW and TODAY use local time"

Các đường sau **ĐẠT** khi ngày địa phương đi trước ngày UTC:

- nhập công thức (tự động tính lại)
- F9 (`formula.recalculate`) ở chế độ thủ công và tự động
- `formulas.calculateSheet` ở chế độ tự động
- Goal Seek, Scenario, Solver
- chèn hàng, hoàn tác, làm lại, trang thứ hai
- mở lại tệp rồi tính lại
- hệ ngày 1904

Một đường **CHƯA ĐẠT**: `formulas.calculateSheet` (Tính trang) ở **chế độ tính thủ công** vẫn dùng giờ UTC. Chi tiết ở QA-B-01.

| Test | Kết quả |
|---|---|
| `now_and_today_return_the_local_date_and_time_not_utc` | ĐẠT (lượt sạch 01:14 giờ máy, ngày địa phương 29, ngày UTC 28). Test chỉ đi qua đường nhập ô và F9. |
| `every_now_cell_in_one_recalculation_shows_the_same_instant` | ĐẠT |

## 4. Chạy lại tái hiện của đợt kiểm thử lại (CALC-07 / C-12)

Script `evidence/qa/probes/b01_basic.txt`, lượt sạch lúc 01:14:03 giờ máy (18:14:03 UTC):

| Ô | Công thức | Kết quả | Mong đợi (giờ máy) |
|---|---|---|---|
| A1 | `=HOUR(NOW())` | `1` | 1 (UTC sẽ ra 18) |
| A2 | `=TEXT(NOW();"hh:mm")` | `01:14` | 01:14 (UTC sẽ ra 18:14) |
| A3 | `=TODAY()` | `46385` | 46385 = 29/12/2026 (UTC sẽ ra 46384) |
| A4 | `=DAY(TODAY())` | `29` | 29 |
| A5 | `=TEXT(TODAY();"dd/mm/yyyy")` | `29/12/2026` | 29/12/2026 |
| A6 | `=NOW()` | `46385,0514471174` | ứng với 01:14:05 ngày 29/12 |
| A7 | `=TEXT(NOW();"yyyy-mm-dd hh:mm:ss")` | `2026-12-29 01:14:05` | khớp `date` của hệ điều hành |
| A8 | `=INT(NOW())=TODAY()` | `TRUE` | TRUE |

**Lỗi CALC-07 không còn tái hiện trên đường nhập ô.** Lần chạy đầu lúc 00:07 cũng ra `HOUR` = 0, `00:07` và `TODAY` = 46385.

## 5. Thăm dò thêm (CLI; lượt sạch trừ các dòng ghi "lần đầu")

| Đường | Script | Kết quả | Kết luận |
|---|---|---|---|
| Chế độ thủ công, nhập rồi F9 | b02, b05 | Trước F9 các ô trống (đúng chế độ thủ công). Sau F9: `46385,0514…`, `2026-12-29 01:14:06`, `46385`, giờ 1 | ĐẠT |
| **Chế độ thủ công, `formulas.calculateSheet`** | b02, b05 (2 lần), b18 | `46384,7600009375`, TODAY `46384`, HOUR `18`. Sau đó F9 lại ra `46385,05…`, `46385`, `1` | **CHƯA ĐẠT, QA-B-01** |
| Chế độ tự động, `formulas.calculateSheet` | b04 | `46385,0515…`, `46385`, `1` | ĐẠT |
| Lưu XLSX, mở lại, tính lại | b02, b03, b04 | Lúc mở, ô hiện giá trị đã lưu đúng như cảnh báo "Chọn Tính lại để cập nhật". Sau `formula.recalculate`: `46385,0514…`, `46385` | ĐẠT |
| Goal Seek (`C2 = C1 + HOUR(NOW())`, đích 10) | b06 | C1 = 9, C2 = 10 (giờ máy 1; với UTC C1 sẽ là −8) | ĐẠT |
| Scenario (C1 = 5) | b06 | C2 = 6 | ĐẠT |
| Solver (`C2 = C1 + HOUR(NOW())*100`, đích 10, cho phép âm) | b15 | C1 = −90 (giờ máy 1; với UTC sẽ là −1790) | ĐẠT |
| Thiết lập "Múi giờ" của sổ tính = America/New_York | b15 | HOUR vẫn là 1, TODAY vẫn là 46385. Theo proposal ("Không làm"), giờ lấy theo múi giờ của hệ điều hành | Đúng phạm vi, quan sát |
| Chèn hàng, hoàn tác, làm lại, trang thứ hai | b18 | HOUR 1, TODAY 46385 ở mọi bước | ĐẠT |
| Hệ ngày 1904 (XLSX sửa tay `date1904="1"`) | b16 | TODAY = `44923` = DATE(2026;12;29) trong hệ 1904. NOW = `44923,052…`, TEXT = `2026-12-29 01:15` | ĐẠT |
| Cửa sổ theo dõi | b06 | `'Trang 1'!A3: 1 (=HOUR(NOW()))` | ĐẠT |
| **Evaluate Formula** (`formulas.evaluateFormula`) | b06 | `=NOW()` → `46384,7601693519`, `=TODAY()` → `46384`, `=HOUR(NOW())` → `=HOUR(46384,76…)` → `18`, đều là UTC | **Quan sát, không phải lỗi.** Proposal khai báo đây là hạn chế đã biết |
| `formulas.evalLet` | b06 | `=LET(x;HOUR(NOW());x)` → `18`, `=TODAY()` → `46384`, đều là UTC | **QA-B-02 (Thấp)**. Proposal không nêu tên lệnh này, xem mục 6 |
| Định dạng có điều kiện dựa trên TODAY (lần đầu, 00:10) | b13, b14 | Quy tắc được tạo (`0: formula (E1:E2)`). CLI không có bề mặt nào cho biết ô nào khớp quy tắc: PDF không tô màu kể cả với quy tắc hằng | **KHÔNG KIỂM ĐƯỢC** |
| Ràng buộc dữ liệu dựa trên TODAY (b07 và b12_custom_false chạy lại ở lượt sạch; b08, b11, b12_date_* chỉ chạy lần đầu, 00:10–00:15) | b07, b08, b11, b12 | Kiểu `custom` không bao giờ được áp dụng khi nhập qua `cell.set`: công thức `=FALSE` vẫn cho nhập. Bản build không có sửa đổi của change này cũng vậy. Kiểu `date` từ chối `min`/`max` là công thức (`max không phải là số hợp lệ: =TODAY()`) | **KHÔNG KIỂM ĐƯỢC**. Ghi O-3 |
| Đối số hàm tiếng Việt chứa NOW (lần đầu, 00:16) | b17 | `formulas.vnFunction function=docso input="=HOUR(NOW())"` bị từ chối "Giá trị số không hợp lệ" | Không tới được. Proposal đã khai báo là hạn chế |

**Bản build đối chứng không có sửa đổi của change này** (`evidence/qa/probes/baseline-without-fix/`): đây là bản build từ worktree `fix-array-constant-display-separators`, chưa có bản sửa RT-CALC-07. Chạy b05 lúc 01:34 giờ máy (18:34 UTC), cả `calculateSheet` lẫn F9 đều ra `46384,77…`, TODAY `46384`, HOUR `18`. Như vậy trước change, mọi đường đều dùng UTC. Change đã sửa đường nhập ô và F9, nhưng **chưa sửa đường "Tính trang" ở chế độ thủ công**. QA-B-01 là phần RT-CALC-07 còn sót, không phải hồi quy mới.

## 6. Lỗi và quan sát

### Lỗi

| Mã | Mức đề xuất | Mô tả |
|---|---|---|
| QA-B-01 | **Cao** | **`formulas.calculateSheet` (lệnh "Tính trang") ở chế độ tính thủ công vẫn trả giờ UTC.** Đây là phần RT-CALC-07 còn sót. Lúc 01:14 giờ máy ngày 29/12, kết quả là `NOW()` = 46384,76 (18:14 ngày 28/12), `TODAY()` = 46384 (**hôm qua**), `HOUR(NOW())` = 18. Ngay sau đó F9 trong cùng phiên lại cho giờ máy. Giá trị UTC được ghi vào XLSX khi lưu (b02 → b04 mở lại thấy 46384,7597893056). Lỗi vi phạm câu "The clock a recalculation reads SHALL be the computer's local date and time" của delta. Proposal chỉ khai báo hạn chế cho Evaluate Formula và đối số hàm tiếng Việt, không nói tới đường này. Đã tái hiện 3 lần (b05 hai lần, b18), cả trước và sau khi build lại. |
| QA-B-02 | Thấp | `formulas.evalLet` (Evaluate LET/LAMBDA) trả giờ UTC: `=LET(x;HOUR(NOW());x)` → 18, `=TODAY()` → 46384 lúc 01:14 giờ máy. Có thể lệnh này dùng chung đường "đánh giá một công thức riêng lẻ" mà proposal đã khai báo là hạn chế. Nếu PIC xác nhận lệnh thuộc hạn chế đó thì đóng thành hạn chế đã biết và bổ sung tên lệnh vào proposal hoặc tài liệu. |

Tái hiện QA-B-01 (`evidence/qa/probes/b05_manual_calcsheet_min.txt`). Lỗi chỉ thấy được khi giờ UTC khác giờ máy. Ngày bị sai chỉ thấy được từ 00:00 đến 07:00 giờ máy:

```text
formula.calculationMode mode=manual
cell.set cell=A1 text="=NOW()"
cell.set cell=A2 text="=TODAY()"
cell.set cell=A3 text="=HOUR(NOW())"
formulas.calculateSheet
file.exportCsv path="…\b05_calcsheet.csv"   → "46384,7600009375" "46384" "18"   (giờ máy 01:14 ngày 29/12)
formula.recalculate
file.exportCsv path="…\b05_f9.csv"          → "46385,0516681607" "46385" "1"
formulas.calculateSheet
file.exportCsv path="…\b05_calcsheet2.csv"  → "46384,7600017593" "46384" "18"
```

### Quan sát (không phải lỗi của change này)

- O-1: Evaluate Formula hiển thị NOW/TODAY theo UTC. Đây là hạn chế proposal đã khai báo, chỉ ghi lại để PIC biết: người dùng bấm Evaluate Formula sẽ thấy giá trị khác ô, lệch 7 giờ, và lệch một ngày từ 00:00 đến 07:00.
- O-2: Thiết lập "Múi giờ" của sổ tính (`workbook.settings timezone`) không ảnh hưởng NOW/TODAY. Đúng mục "Không làm" của proposal.
- O-3: Ràng buộc dữ liệu kiểu `custom` không được áp dụng khi nhập qua `cell.set` (CLI), kể cả công thức `=FALSE`. Kiểu `date` không nhận công thức ở `min`/`max`. Bản build không có sửa đổi của change này cũng vậy, nên đây là lỗi có sẵn, ngoài phạm vi. Đề nghị mở mã lỗi riêng, mức đề xuất Trung bình. Hệ quả là phần "data validation dựa trên TODAY" không kiểm được.
- O-4: Không lái được GUI. Định dạng có điều kiện dựa trên TODAY chưa được kiểm.
- O-5: Lúc mở tệp, ô `NOW()`/`TODAY()` hiện giá trị đã lưu cho tới khi người dùng chọn Tính lại, đúng như cảnh báo. Nếu tệp được lưu sau một lần "Tính trang" ở chế độ thủ công thì giá trị đó là UTC (hệ quả của QA-B-01).

## 7. Kết luận

- **RT-CALC-07: CHƯA ĐẠT (agent QA).**
- Phần đã sửa:
  - Nhập ô, F9, Tính trang ở chế độ tự động, Goal Seek, Scenario, Solver, hoàn tác/làm lại, mở lại rồi tính lại và hệ 1904 đều trả giờ và ngày địa phương. Kết quả này đúng cả trong khoảng giờ mà ngày địa phương đã sang hôm sau so với UTC, là vế trước đây chưa kiểm được.
  - Hai test scenario độc lập đạt. Bộ test engine đầy đủ xanh (652/0/0).
- Phần chưa đạt: **QA-B-01 (Cao)**. "Tính trang" ở chế độ thủ công vẫn dùng UTC, nên `TODAY()` trả ngày hôm qua từ 00:00 đến 07:00. Đó đúng là hệ quả mà RT-CALC-07 mô tả.
- Còn **QA-B-02 (Thấp)** chờ PIC phân loại.
- Không kiểm được:
  - định dạng có điều kiện và ràng buộc dữ liệu dựa trên TODAY
  - vế fallback UTC
  - ba scenario không đổi: chỉ có hồi quy gián tiếp
- Kết luận này là của agent. Người cần xem lại bằng chứng trước khi dùng cho cổng nghiệm thu.

## 8. Bằng chứng (`evidence/qa/`)

- `logs/cli-build-clean.txt`: build CLI của lượt sạch, có dòng `Compiling` cho từng crate và SHA-256 của exe.
- `logs/tests-clean-scenario-and-full.txt`: lượt sạch, gồm test scenario (2/0/0) và bộ đầy đủ (652/0/0), kèm giờ máy và giờ UTC.
- `logs/tests-second-rebuilt-run.txt`: lần build lại lúc 01:09 (2/0/0, 652/0/0).
- `logs/tests-first-scenario-run.txt`, `logs/tests-first-full-run.txt`: lần chạy đầu lúc 00:10 và 00:18. Nguồn gốc artifact không chứng minh được; giữ lại để minh bạch.
- `probes/`: script `b01`–`b18`, đầu ra JSON (`*_out*.json`, `*_summary*.txt`), các CSV đã xuất, `b02.xlsx`, `b16_1904.xlsx` và `run.sh`.
- `probes/first-pass/`: đầu ra lần thăm dò đầu (00:07 đến 00:18), kèm các thử định dạng có điều kiện (b13/b14).
- `probes/baseline-without-fix/`: b05 và b12 chạy trên bản build không có sửa đổi của change này.

Các đường dẫn trong script trỏ tới thư mục nháp của phiên (`C:\Users\VUHUY\AppData\Local\Temp\claude\s\079701148534\scratchpad\qa-calc\B`). Để chạy lại:

1. Sửa đường dẫn trong script.
2. Đặt `VIETCELL_RECOVERY_DIR` tới một thư mục tạm.
3. Chạy `vietcell-cli.exe script --json < script.txt`.

## 9. Kiểm tra lại sau bản sửa QA-B-01 (2026-12-29)

- Người thực hiện: **agent kiểm thử độc lập (agent QA)**, phiên mới, không phải agent cài đặt.
- Trạng thái: **bằng chứng QA tạm thời của agent, người chưa xem lại.** Mục này không ghi phê duyệt G1, chữ ký, phê duyệt PR hay kết quả G2/G3/G4 nào.
- Đầu vào đã đọc: `proposal.md`, delta `specs/calc/evaluation/spec.md`, các mục 1–8 của báo cáo này và `evidence/qa/`. Không đọc `design.md`, `tasks.md`, mã nguồn sản phẩm, diff hay lịch sử git của mã sản phẩm. Chỉ biết commit mới qua dòng tiêu đề HEAD.
- Revision kiểm thử: `409e228424873984e302d89317c9f58dd491b0ef` ("Tính trang dùng giờ địa phương cho NOW/TODAY (QA-B-01)"), worktree `plan/wt-fix-local-time-now-today`. `git status --short` trống lúc bắt đầu build (07:49) và sau khi chạy xong các thăm dò (07:56). HEAD không đổi trong suốt quá trình.
- Bản build: `cargo build -p vietcell-cli` chạy qua script build dùng chung có khoá, `CARGO_TARGET_DIR=target/wt-impl`, bản debug. Build xong lúc 07:55:54 giờ máy, `rc=0`. Log có `Compiling` từ đường dẫn của worktree này cho `vietcell-engine`, `vietcell-cli` và các crate phụ thuộc trong workspace. Exe được script build tự chép sang thư mục nháp trước khi nhả khoá. SHA-256 `9b65122908a54cd78b1d5c62e98fa22b347cf05288a2ec185cff6aa21070bbe5`.
- Đối chứng: chạy cùng bộ script trên **bản build của lần QA trước** (revision `5caddeb`, SHA-256 `d3e1e1e3…2d57`, đúng exe của lượt sạch ở mục 2). Bản này đã có bản sửa chính của change nhưng chưa có bản sửa QA-B-01. Chạy lúc 07:53:59 đến 07:54:41 giờ máy.
- Máy: Windows 11, múi giờ `SE Asia Standard Time` (UTC+7). Bản mới chạy từ 07:56:03 đến 07:56:29 giờ máy, tức 00:56 UTC. Giờ máy và giờ UTC được ghi trước và sau từng script trong `runall.log`.

### 9.1 Giới hạn của lần kiểm tra lại

- **Lần này ngày địa phương trùng ngày UTC.** Lúc kiểm, giờ máy là 07:56 còn UTC là 00:56, cùng ngày 29/12. Vì vậy `TODAY()` = 46385 đúng cho cả giờ địa phương lẫn UTC. Giá trị này **không** dùng để phân biệt. Chỉ `HOUR(NOW())` (7 nếu theo giờ máy, 0 nếu theo UTC) và `TEXT(NOW();…)` phân biệt được.
- Vế "TODAY() trả ngày địa phương khi ngày địa phương đã sang hôm sau so với UTC" **chưa quan sát lại** cho đường "Tính trang" ở chế độ thủ công. Kết luận cho vế này được suy ra từ hai điểm. Thứ nhất, `NOW()` của đường này đã lệch +7 giờ, theo giờ máy. Thứ hai, ô `=INT(NOW())=TODAY()` cho `TRUE` trong cùng lần tính, nên TODAY lấy từ cùng đồng hồ địa phương với NOW. Không đổi múi giờ hệ điều hành để thử, vì máy dùng chung với phiên khác.
- Không chạy lại `cargo test`. Lần này chỉ build CLI theo yêu cầu, nên hai test scenario và bộ test engine đầy đủ chưa được chạy lại trên `409e228`. Kết quả ở mục 2 là của `5caddeb`.
- Không kiểm được vế fallback UTC, định dạng có điều kiện và ràng buộc dữ liệu dựa trên TODAY. Lý do giống mục 7.

### 9.2 Kết quả từng mục kiểm lại

| # | Mục | Script | Bản mới `409e228` | Đối chứng `5caddeb` | Kết luận |
|---|---|---|---|---|---|
| 1 | **QA-B-01: "Tính trang" (`formulas.calculateSheet`) ở chế độ thủ công** | r02 | Ba lần Tính trang liên tiếp, xen F9, đều cho `NOW()` = `46385,33065…`, `TEXT` = `2026-12-29 07:56:09`, `HOUR` = `7`, `INT(NOW())=TODAY()` = `TRUE`. F9 ở giữa cho cùng giờ | Tính trang: `46385,03754…`, `00:54:04`, `HOUR` = `0`. F9: `HOUR` = `7` | **ĐẠT**: đã sửa |
| 2 | Tính trang thủ công, rồi lưu XLSX, rồi mở lại | r03, r04 | Sau Tính trang: `HOUR` = 7, `07:56:13`. Mở lại, chưa thao tác gì: giá trị đã lưu là `46385,3307064963`, `HOUR` = 7, tức giờ máy. Tính trang sau khi mở: `HOUR` = 7. F9: `HOUR` = 7 | Giá trị đã lưu là `46385,0376…`, `HOUR` = 0 (UTC). Tính trang sau khi mở: `HOUR` = 0 | **ĐẠT**. Hệ quả O-5 không còn: tệp không còn lưu giá trị UTC |
| 3 | Tính trang thủ công khi bật tính lặp | r05 | `HOUR` = 7 | `HOUR` = 0 | **ĐẠT** |
| 4 | Tính trang thủ công ở trang thứ hai, có tham chiếu chéo trang | r05 | T2: `HOUR` = 7, `='Trang 1'!A1+0` = 7. Quay lại Trang 1 rồi Tính trang: 7 | Đều là 0 | **ĐẠT** |
| 5 | Tính trang thủ công trên sổ tính có Bộ giải và Bảng dữ liệu | r08 | Sau Tính trang: `C2 = C1+HOUR(NOW())*100` = 10 (C1 = −690), ô công thức của bảng dữ liệu F1 = 8 | C2 = −690, F1 = 1 (UTC) | **ĐẠT** |
| 6 | Tính trang thủ công ở hệ ngày 1904 | r09 | `NOW()` = `44923,33088…`, `TEXT` = `2026-12-29 07:56` | `44923,03796…`, `00:54` | **ĐẠT** |
| 7 | Nhập công thức (tự động tính lại) | r01 | `HOUR` = 7, `07:56`, `TODAY` = 46385, `DAY` = 29, `2026-12-29 07:56:05` khớp đồng hồ máy (07:56:03–07:56:06), `INT(NOW())=TODAY()` = TRUE. Hai ô `=NOW()` bằng nhau (`A6=B1` = TRUE) | Như bản mới | **ĐẠT**: không hồi quy |
| 8 | F9 (`formula.recalculate`) ở chế độ thủ công và tự động | r02, r03, r04 | `HOUR` = 7 ở mọi lần | Như bản mới | **ĐẠT**: không hồi quy |
| 9 | Mở tệp rồi tính lại, cả F9 lẫn Tính trang ở chế độ tự động | r04 | `HOUR` = 7, `TODAY` = 46385 | Như bản mới | **ĐẠT** |
| 10 | Một thời điểm cho mỗi lần tính lại | r01, r02 | `A6=B1` = TRUE. Trong một lần tính, `NOW()` và `TEXT(NOW())` khớp nhau | — | **ĐẠT** |
| 11 | Goal Seek, Scenario, Solver, chèn hàng, hoàn tác/làm lại, Cửa sổ theo dõi | r06, r07, r08 | Goal Seek: C1 = 3 (= 10 − 7). Scenario: C2 = 12. Solver: C1 = −690. Chèn hàng, hoàn tác, làm lại: `HOUR` = 7. Cửa sổ theo dõi: `'Trang 1'!A3: 7` | Như bản mới | **ĐẠT**: không hồi quy |
| 12 | QA-B-02: `formulas.evalLet` | r06 | `=LET(x;HOUR(NOW());x)` → `0`, tức UTC | `0` | **Không đổi**. Vẫn mở, mức Thấp, chờ PIC phân loại |
| 13 | O-1: Evaluate Formula (`formulas.evaluateFormula`) | r06 | `=NOW()` → `46385,0391…`, `=HOUR(NOW())` → `0`, tức UTC | Như bản mới | **Không đổi**. Hạn chế đã khai báo trong proposal |

### 9.3 Lỗi mới

Không phát hiện lỗi mới ở mức Chặn, Cao, Trung bình hay Thấp trong phạm vi đã kiểm lại.

### 9.4 Kết luận của lần kiểm tra lại

- **QA-B-01: đã sửa (ĐẠT).** "Tính trang" ở chế độ thủ công giờ dùng giờ máy, trên mọi biến thể đã thử, và tệp lưu sau đó mang giờ máy. Đối chứng trên bản build `5caddeb` cùng lúc vẫn tái hiện lỗi, nên probe vẫn bắt được lỗi.
- Các scenario chính của delta vẫn đạt trên `409e228`, qua CLI: "NOW and TODAY use local time" và "One instant per recalculation". Đã thử đường nhập công thức, F9, Tính trang ở cả hai chế độ và mở tệp. Lưu ý giới hạn ở 9.1: vế "ngày địa phương đi trước ngày UTC" chỉ được suy ra cho đường Tính trang thủ công, không quan sát trực tiếp.
- QA-B-02 (Thấp) không đổi. Vẫn mở, chờ PIC phân loại.
- **Kết luận chung của agent: RT-CALC-07 ĐẠT ở mức hộp đen CLI**, kèm các giới hạn ở 9.1. Muốn có bằng chứng đầy đủ thì nên chạy lại hai test scenario và bộ test engine trên `409e228`. Nên kiểm thêm "Tính trang" ở chế độ thủ công trong khoảng 00:00–07:00 giờ máy.
- Đây là bằng chứng tạm thời của agent. Người cần xem lại trước khi dùng cho cổng nghiệm thu.

### 9.5 Bằng chứng (`evidence/qa/recheck/`)

- `build.log`, `build-start.txt`: log build có `Compiling` từ worktree này, `rc=0`, giờ build, SHA-256 của exe, HEAD và `git status` lúc bắt đầu.
- `r01_entry.txt` … `r09_1904.txt`: các script. Đầu ra JSON nằm trong `*_out.json`, các CSV đã xuất nằm trong `*.csv`. Kèm `r03.xlsx` (tệp lưu sau Tính trang thủ công) và `r09_1904.xlsx` (bản sao `probes/b16_1904.xlsx`).
- `runall.log`: kết quả từng script, kèm giờ máy và giờ UTC trước và sau mỗi script. `run.sh`, `runall.sh`: cách chạy.
- `baseline-qa-truoc-5caddeb/`: cùng bộ script chạy trên bản build của lần QA trước, kèm `baseline-exe.txt` ghi SHA-256.
- Các đường dẫn trong script trỏ tới thư mục nháp của phiên (`…\scratchpad\qa-calc\R` và `…\R0`). Muốn chạy lại thì sửa đường dẫn như hướng dẫn ở mục 8.
