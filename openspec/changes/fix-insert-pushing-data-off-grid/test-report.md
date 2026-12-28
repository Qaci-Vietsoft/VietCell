# Báo cáo kiểm thử — `fix-insert-pushing-data-off-grid` (RT-EDIT-21)

- Ngày: 2026-12-28
- Người thực hiện: **agent kiểm thử độc lập** (không tham gia cài đặt). Đây là QA do agent làm,
  **không phải nghiệm thu của người**. Báo cáo cần người xem xét bằng chứng trước khi coi là
  bằng chứng QA đã chấp nhận.
- Revision được kiểm thử: mã sản phẩm của `181dd0e` (nhánh `fix-insert-pushing-data-off-grid`).
  Lúc ghi báo cáo HEAD là `9ee56d9` (chỉ thêm `evidence/kiem-chung-cai-dat.md` và
  `evidence/qa/cargo-test-scenarios.txt`). `git diff --stat 181dd0e 9ee56d9 -- crates apps
  Cargo.toml Cargo.lock` rỗng, tức mã sản phẩm giống hệt `181dd0e`.
- Bản build: `vietcell-cli.exe` (debug), sha256
  `9aa324542277f1b0dc595efddcdbfe0915c03a4000b108b7b0ac2e2698861816`; rustc/cargo 1.100.1;
  `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-edit21`; Windows 11.

## Đầu vào được dùng

Chỉ: `proposal.md` (sha256 `3b4932e2…7860`), delta
`specs/engine/editing-operations/spec.md` (sha256 `efbc706d…21da`), mục EDIT-21 trong
`qa/retest-2026-12-21/` (`chinh-sua.md`, `README.md`), file kiểm thử kịch bản độc lập
`crates/engine/tests/insert_off_grid_scenarios.rs` cùng bằng chứng của nó, và chương trình đã
build. Không đọc `design.md`, `tasks.md`, `evidence/kiem-chung-cai-dat.md`, mã nguồn sản phẩm
hay diff/lịch sử mã sản phẩm.

Kiểm tra toàn vẹn: sha256 của `insert_off_grid_scenarios.rs` hiện tại là
`f13097148b69d146080a3573fa71efcc687793bba06d88e14f3de6947a81a083`, **trùng** giá trị ghi trong
`evidence/scenario-tests-pre-implementation.md` (viết trước cài đặt). Agent cài đặt không sửa
kiểm thử. Hai tài liệu spec cũng trùng sha256 đã ghi.

## Kết luận

**ĐẠT** cho cả 7 scenario của requirement "Structural insert and delete shift and adjust"
(3 scenario cũ, 4 scenario mới). Không tìm thấy lỗi thuộc phạm vi change. Có 1 quan sát ngoài
phạm vi (giới hạn lưu `.xlsx`, có sẵn, không do change gây ra), 1 quan sát nhỏ và 1 ghi chú quy
trình (xem cuối báo cáo).

| Scenario | Kết luận | Bằng chứng chính |
| --- | --- | --- |
| Insert that would push content off the grid is refused | **ĐẠT** | 7 kiểm thử kịch bản; probe CLI p01, p03–p16, p35, p71, p83, p85–p87; chéo trục p81 (cột cuối không chặn chèn hàng); harness H1–H4 (row) |
| Column insert at the right edge is refused the same way | **ĐẠT** | 4 kiểm thử kịch bản; probe CLI p02, p20–p27, p72b, p84, p88–p90; chéo trục p80 (hàng cuối không chặn chèn cột); harness H1–H3 (column) |
| Formatting alone at the edge does not block | **ĐẠT** | 2 kiểm thử kịch bản; probe CLI p30, p31, p44, p70; harness H6 |
| Subtotals do not push content off the grid | **ĐẠT** | 3 kiểm thử kịch bản; probe CLI p40–p44, p82 (chéo trục); harness H1–H3, H5 (subtotal) |
| Insert is one undo step (cũ) | **ĐẠT** (hồi quy) | probe p64: 300 công thức `B_n==A_n*2`, `column.insert at=A` → 300 công thức ở cột C tham chiếu B; **một** `history.undo` → 300 công thức trở lại cột B tham chiếu A, CSV đúng; harness H5 (row/column/subtotal); probe p07, p23, p41, p60 |
| Insert shifts conditional ranges (cũ) | **ĐẠT** (hồi quy) | probe p62: quy tắc A1:A10, `row.insert at=5` → `home.manageRules action=list` báo "0: comparison (A1:A11)"; bộ kiểm thử engine xanh (613/613) |
| Deleting a referenced row breaks only that reference (cũ) | **ĐẠT** (hồi quy) | probe p63: A5=1, A6=2, C1=`=A5`, C2=`=A6`; `row.delete at=5` → C1 `#REF!`, C2 = 2 (công thức thành `=A5`) |

Tiêu chí riêng từ proposal:

| Tiêu chí (proposal) | Kết luận | Ghi chú |
| --- | --- | --- |
| Nội dung gồm giá trị, công thức, ghi chú, bình luận, liên kết đều chặn lệnh | ĐẠT | p08–p15, p24–p27; thêm 0, FALSE, `=""`, `=1/0` cũng chặn (p09–p12) |
| Lệnh thất bại, không đổi gì, không tạo bước hoàn tác | ĐẠT | harness H1, H3, H4 (`same_content` toàn sổ + `undo_len`); kiểm thử kịch bản |
| Thông báo tiếng Việt nêu ô có nội dung | ĐẠT | mọi lần từ chối: "Không thể chèn: ô X có dữ liệu sẽ bị đẩy ra ngoài trang tính. Hãy xoá hoặc di chuyển dữ liệu đó trước." |
| Hàng/cột cuối chỉ có định dạng không chặn; định dạng bị đẩy ra ngoài thì bỏ | ĐẠT | p30, p31, p44; H6 (định dạng ở A1048576 bị bỏ, định dạng ở B1048575 dịch xuống B1048576) |
| Tổng phụ dùng cùng kiểm tra và cùng thông báo | ĐẠT | p40 cho đúng câu chữ như p01; H1-data.subtotal |

## Lệnh đã chạy và kết quả

### 1. Kiểm thử kịch bản độc lập

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-edit21 \
  cargo test -p vietcell-engine --test insert_off_grid_scenarios
```

`test result: ok. 17 passed; 0 failed; 0 ignored` (trước cài đặt, ở `1f5a701`: 5 passed,
12 failed). Đầu ra: `evidence/qa/cargo-test-scenarios.txt`.

### 2. Toàn bộ kiểm thử engine

```
CARGO_TARGET_DIR=... cargo test -p vietcell-engine --no-fail-fast
```

56 nhóm kiểm thử (unit, tích hợp, doctest): **613 passed, 0 failed, 0 ignored**. Đầu ra:
`evidence/qa/cargo-test-engine-full.txt`.

### 3. Tái hiện RT-EDIT-21 qua CLI

File `qa/retest-2026-12-21/t/repro-EDIT-21.txt` được nhắc trong `chinh-sua.md` **không có** trong
repo; kịch bản được dựng lại theo mô tả trong `chinh-sua.md` (A1048576 = "cuối", XFD1 = "phải";
`row.insert at=5`; `column.insert at=B`; `edit.findAll cuối`). Vì `vietcell-cli script` dừng ở
lệnh thất bại đầu tiên, phần hàng và phần cột chạy thành hai probe riêng.

| Probe | Kết quả |
| --- | --- |
| p03: đặt hai ô, `edit.findAll cuối` → `1 A1048576`, `edit.findAll phải` → `1 XFD1`, rồi `row.insert at=5` | `failed`: "Không thực hiện được: Không thể chèn: ô A1048576 có dữ liệu sẽ bị đẩy ra ngoài trang tính. Hãy xoá hoặc di chuyển dữ liệu đó trước." |
| p01: `row.insert at=5` | `failed`, nêu A1048576 (trước đây: "Đã chèn 1 hàng" và mất dữ liệu) |
| p02: `column.insert at=B` | `failed`, nêu XFD1 |

Dữ liệu không còn bị mất: lệnh bị từ chối, và harness H1/H4 xác nhận nội dung toàn sổ giữ
nguyên sau lệnh bị từ chối.

### 4. Probe hộp đen qua CLI

Chạy: `bash evidence/qa/run-probes.sh <vietcell-cli.exe> <thư mục tạm>`. Mỗi probe là một tiến
trình `vietcell-cli script --json` mới. Kịch bản ở `evidence/qa/probes/`, đầu ra JSON ở
`evidence/qa/out/`, tóm tắt ở `evidence/qa/out/_summary.txt`. 61 probe (p62–p64 và p80–p90 chạy
riêng sau lượt chính, bằng cùng cách gọi CLI, và được nối vào tóm tắt), tất cả cho kết quả đúng kỳ vọng ghi ở dòng
`# EXPECT` đầu mỗi file (p34, p36, p73 là probe ghi nhận).

**Từ chối (lệnh cuối `failed`, thông báo nêu đúng ô):**

| Probe | Thiết lập | Lệnh | Ô được nêu |
| --- | --- | --- | --- |
| p04 | A1048576 giá trị | `row.insert at=1` (đầu) | A1048576 |
| p01 | như trên | `row.insert at=5` (giữa) | A1048576 |
| p05 | như trên | `row.insert at=1048576` (cuối) | A1048576 |
| p06 | B1048574 giá trị | `row.insert at=10 count=3` | B1048574 |
| p16 | ghi chú ở A1048575 | `row.insert at=500000 count=2` | A1048575 |
| p35 | A1048576 giá trị | `row.insert at=1048570 count=10` | A1048576 |
| p08 / p09 / p10 / p11 / p12 | công thức `=1+1` / `0` / `FALSE` / `=""` / `=1/0` ở hàng cuối | `row.insert at=5` | A/C/C/D/E1048576 |
| p13 / p14 / p15 | chỉ ghi chú / chỉ bình luận / liên kết ở hàng cuối | `row.insert at=5` | F/G/H1048576 |
| p20 / p21 | XFD5 giá trị | `column.insert at=A` (đầu) / `at=XFD` (cuối) | XFD5 |
| p02 | XFD1 giá trị | `column.insert at=B` | XFD1 |
| p22 | XFC5 giá trị | `column.insert at=M count=2` | XFC5 |
| p24 / p25 / p26 / p27 | công thức / ghi chú / bình luận / liên kết ở cột XFD | `column.insert at=C` | XFD7/XFD10/XFD3/XFD4 |
| p40 | dữ liệu A1:B5 + A1048576 | `data.subtotal range=A1:B5 groupBy=A function=sum columns=B` | A1048576 (câu chữ trùng p01) |
| p43 | dữ liệu A1:B5 + A1048574 (trong 3 hàng cuối) | tổng phụ (chèn 3 hàng) | A1048574 |
| p51 | Trang 1 có A1048576, trang "Khác" có B5 | `row.insert at=2` trên Trang 1 | A1048576 |
| p71 | mở lại `.xlsx` đã lưu (A1048576 có nội dung) ở tiến trình khác | `row.insert at=1` | A1048576 |
| p72a→p72b | lưu `.xlsx` có XFD1, mở lại ở tiến trình khác | `column.insert at=A` | XFD1 |
| p83 / p84 | XFD1048576 (góc) có nội dung | `row.insert at=3` / `column.insert at=C` | XFD1048576 |
| p85 / p86 / p87 | bình luận / liên kết / công thức ở hàng 1048575 (trong dải, không phải hàng cuối) | `row.insert at=5 count=2` | B/C/D1048575 |
| p88 / p89 / p90 | ghi chú / bình luận / liên kết ở cột XFC | `column.insert at=C count=2` | XFC2/XFC3/XFC4 |

**Cho phép (lệnh `done`, nội dung dịch đúng):**

| Probe | Thiết lập | Lệnh | Kết quả quan sát (`edit.findAll`) |
| --- | --- | --- | --- |
| p07 | A5, A20, B1048573 (ngay trên dải 3 hàng) | `row.insert at=10 count=3` | "Đã chèn 3 hàng"; B1048576, A5 giữ, A23; undo → B1048573, A20; redo → B1048576, A23 |
| p23 | C1, Z1, XFB5 (ngay trái dải 2 cột) | `column.insert at=M count=2` | "Đã chèn 2 cột"; XFD5, C1 giữ, AB1; undo → XFB5, Z1; redo → XFD5 |
| p32 | B1048575 nội dung | `row.insert at=1048576 count=2` (hàng 1048575 không dịch) | done; B1048575 giữ nguyên |
| p33 | XFC1 nội dung | `column.insert at=XFD count=2` (cột XFC không dịch) | done; XFC1 giữ nguyên |
| p30 | A10, B1048575; A1048576 đậm, C1048576 tô nền (không nội dung) | `row.insert at=5` | "Đã chèn 1 hàng"; A11, B1048576 |
| p31 | D1, XFC2; XFD2 đậm | `column.insert at=B` | "Đã chèn 1 cột"; E1, XFD2 |
| p41 | dữ liệu A1:B5, A20, biên trống | tổng phụ | hàng tổng ở A4, A7, A8; A23; undo → A20; redo → A23 |
| p42 | dữ liệu A1:B5 + A1048573 | tổng phụ (3 hàng) | done; A1048576 |
| p44 | dữ liệu A1:B3, A1048576 chỉ đậm | tổng phụ | done; hàng tổng A3, A5, A6 |
| p50 | trang "Khác" có A1048576; Trang 1 có A5 | `row.insert at=2`, `column.insert at=A` trên Trang 1 | done; B6; Khác!A1048576 giữ nguyên |
| p52 | Trang 1 có A1048576; "Khác" có B5 | `row.insert at=2` trên "Khác" | done; Khác!B6; Trang 1!A1048576 giữ nguyên |
| p60 (hồi quy) | A1=1, A2=2, A3=`=A1+A2`, B1=`=SUM(A1:A3)` | `row.insert at=2`, `column.insert at=A` | công thức thành `=B1+B3` (B4) và `=SUM(B1:B4)` (C1); CSV đúng; 2 lần undo → CSV như ban đầu (`out/p60.csv`, `out/p60-undo.csv`) |
| p61 (hồi quy) | A100 | `row.insert at=50 count=1000` | A1100 |
| p80 (chéo trục) | A1048576 có nội dung | `column.insert at=A` | done; B1048576 (nội dung hàng cuối không chặn chèn cột) |
| p81 (chéo trục) | XFD1 có nội dung | `row.insert at=1` | done; XFD2 (nội dung cột cuối không chặn chèn hàng) |
| p82 (chéo trục) | dữ liệu A1:B5 + XFD20 | tổng phụ | done; XFD23 |
| p70a→p70b | A5, A1048575; A1048576 chỉ đậm | `row.insert at=2`, `file.saveAs .xlsx`; mở lại ở tiến trình khác | trước lưu: A6, A1048576; sau mở lại: A6, A1048576 (dữ liệu giữ) |

### 5. Harness bất biến sau lệnh bị từ chối

`script` không chạy tiếp sau lệnh lỗi nên không quan sát được trạng thái sau khi bị từ chối. Một
crate tạm (ngoài worktree, dùng chung `CARGO_TARGET_DIR`) gọi engine qua đúng API công khai mà
file kiểm thử kịch bản dùng (`Session::execute` theo id lệnh, `content_snapshot`/`same_content`,
`history().undo_len()`, lệnh `history.undo`/`history.redo`). Mã nguồn: `evidence/qa/harness/main.rs`
(manifest: `harness/Cargo.toml.txt`), đầu ra: `evidence/qa/harness/output.txt`.
Kết quả: **27 PASS, 0 FAIL**.

| Kiểm | Nội dung | Kết quả |
| --- | --- | --- |
| H1 (row/column/subtotal) | Sau undo một bước, lệnh bị từ chối: `failed`, nêu ô, nội dung toàn sổ giống hệt, `undo_len` không đổi, **ngăn làm lại còn nguyên** (`history.redo` sau đó vẫn làm lại được bước đã hoàn tác) | PASS ×12 |
| H2 (row/column/subtotal) | `history.undo` ngay sau lệnh bị từ chối đảo đúng bước trước đó (D20), ô biên vẫn còn | PASS ×3 |
| H3 (row/column/subtotal) | Từ chối 3 lần liên tiếp không tích luỹ bước hoàn tác, nội dung không đổi | PASS ×3 |
| H4 | Lệnh bị từ chối không đổi trang khác (B5, A1048576 trên "Khác"); nội dung biên ở trang khác không chặn chèn trên trang hiện hành | PASS ×2 |
| H5 (row/column/subtotal) | Lệnh được phép tạo đúng 1 bước hoàn tác; undo về đúng trạng thái trước (`same_content`), redo về đúng trạng thái sau | PASS ×6 |
| H6 | Định dạng ở A1048576 bị bỏ, định dạng ở B1048575 dịch xuống B1048576, nội dung C10 → C11 | PASS |

## Lỗi tìm thấy

**Không có lỗi thuộc phạm vi change** (không Chặn, không Cao, không Trung bình, không Thấp).

## Quan sát (không phải lỗi của change này)

1. **Ngoài phạm vi — giới hạn lưu `.xlsx` (đề xuất ghi lỗi riêng, mức Trung bình).**
   Probe p73, không có lệnh chèn nào: `cell.set A5=a`, `cell.set B1048575=b`,
   `file.saveAs path=...p73.xlsx` → `failed` "Không thực hiện được: Tệp vượt quá giới hạn hỗ trợ:
   2000000 cells in dense import rectangle". Một ô lẻ ở B1048576 lưu được; lỗi xảy ra khi hình
   chữ nhật bao dữ liệu vượt 2.000.000 ô. Thông báo lẫn tiếng Anh. Không liên quan đến lệnh chèn
   (tái hiện không cần chèn); **chưa kiểm trên revision trước change**, nên không khẳng định nó có
   từ trước. Nó giới hạn kịch bản "lưu rồi mở lại" với dữ liệu ở biên (p70 vì vậy dùng một cột).
2. **Quan sát, không ghi lỗi — chèn nhiều hàng hơn số hàng còn lại.** p34: biên trống,
   `row.insert at=1048576 count=5` → "Đã chèn 5 hàng", dù từ hàng 1048576 chỉ còn 1 hàng. Không
   mất dữ liệu (A1 giữ nguyên), spec không quy định trường hợp này, nên agent QA không coi là
   lỗi; PIC có thể quyết định khác.
3. **Thứ tự ô được nêu.** p36: C1048576 và A1048576 cùng có nội dung (C đặt trước) → thông báo nêu
   A1048576, tức ô đầu theo thứ tự địa chỉ. Spec không định nghĩa thứ tự; chỉ ghi nhận.
4. **Câu chữ thông báo** khác ví dụ trong proposal ("…dữ liệu đó trước" thay vì "…dữ liệu ở hàng
   cuối trước") và có tiền tố chung "Không thực hiện được:". Proposal ghi là "ví dụ", spec chỉ yêu
   cầu nêu ô, nên không phải lỗi.

## Ghi chú quy trình

- Commit `9ee56d9` ("Ghi bằng chứng kiểm chứng cài đặt RT-EDIT-21") **không do agent QA này tạo**.
  Trong lúc QA đang chạy, commit này đã đưa file `evidence/qa/cargo-test-scenarios.txt` (đầu ra
  do agent QA ghi) vào lịch sử. Nội dung trùng với đầu ra QA (git không báo khác biệt), nhưng
  một file thuộc QA đã được commit bởi bên khác; người duyệt nên biết điều này.
- Harness H4 ("nội dung biên ở trang khác không chặn"): lần chạy đầu báo FAIL do **kỳ vọng của
  chính agent QA sai** (kiểm B6, trong khi `column.insert at=B` không dịch cột A, nên A5 sau
  `row.insert at=5` phải ở A6). Kỳ vọng được sửa thành A6 rồi chạy lại toàn bộ harness: 27/27
  PASS. Tương tự ở probe CLI p60: kỳ vọng ban đầu tìm `A1+A3` là sai (sau khi chèn cột A, công thức nằm ở B4 và là `=B1+B3`); đã sửa thành `B1+B3`. Ngoài ra chỉ sửa cú pháp probe (đặt giá trị có dấu cách trong nháy kép). Không có thay đổi nào khác đối với kỳ vọng sau khi thấy kết quả.
- `qa/retest-2026-12-21/t/repro-EDIT-21.txt` không có trong repo; kịch bản tái hiện dựng lại theo
  `chinh-sua.md`.
- Giới hạn phương pháp: CLI dừng ở lệnh lỗi đầu tiên. Trạng thái sau lệnh bị từ chối được kiểm
  bằng kiểm thử kịch bản và harness (API engine), không qua CLI. Không kiểm qua giao diện đồ hoạ.
  Probe p62–p64 (hồi quy scenario cũ) được chạy riêng sau lượt chạy chính, cùng cách gọi CLI.
- Agent QA không sửa file nào ngoài `test-report.md` và `evidence/qa/`, không commit, không push.
