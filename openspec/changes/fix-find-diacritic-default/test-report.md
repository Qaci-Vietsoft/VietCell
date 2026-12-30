# Báo cáo kiểm thử độc lập: fix-find-diacritic-default (RT-EDIT-04)

- Ngày: 2026-12-29
- Người lập: agent QA độc lập (phiên tách khỏi agent cài đặt; không đọc `design.md`, `tasks.md`,
  diff cài đặt hay lịch sử git của sản phẩm).
- Tình trạng: **bằng chứng QA do agent lập, chưa có người xem xét**. Báo cáo này không phải
  nghiệm thu của người, không thay cho phê duyệt G1, xem xét QA của người hay phê duyệt PR.

## 1. Bản được kiểm thử

| Mục | Giá trị |
| --- | --- |
| Worktree | `plan/wt-fix-find-diacritic-default`, nhánh `fix-find-diacritic-default` |
| Revision | `b4406d1b9fede5016aa3ff0cfe8bc29178dd0372` (working tree sạch lúc build và lúc chạy) |
| Build | qua wrapper khoá `cb.sh`, lane `CB_DIR=wt-clippy` (`target/wt-clippy`, `CARGO_INCREMENTAL=0`), profile `dev` |
| `vietcell-cli.exe` đã chạy (bản sao từ build trên) | sha256 `4ef1bb0efe961a4e17aa99e12a2cc605268961e3c5c7ccde312ebc38f654cfd2` |
| `proposal.md` | sha256 `65f18bd8fc9ed4fb14f1f32256fc43904bc77fed4148eea80ad373037d56819e`, trùng với giá trị lúc viết scenario test |
| Delta `specs/localization/text-services/spec.md` | sha256 `a7f0949ac4d5a0131789eafe45beac7c771b87723161a5a36b6e6bbd9b0e55e3`, trùng |
| `crates/engine/tests/find_diacritic_default_scenarios.rs` | sha256 `55197cd8dba199a0532f9215e829934547f581b7862607b84ffe87ff5528dc5d`, **trùng** với `evidence/scenario-tests-pre-implementation.md` (tệp không bị sửa) |

## 2. Đã chạy

1. Scenario test độc lập:
   `cb.sh <worktree> test -p vietcell-engine --test find_diacritic_default_scenarios`
   → `test result: ok. 9 passed; 0 failed; 0 ignored`, exit 0
   (`evidence/qa/scenario-tests-run.log`).
2. Build CLI: `cb.sh <worktree> build -p vietcell-cli` (exit 0), chỉ chạy bản sao `cli.exe`.
3. Kiểm thử hộp đen qua CLI: mỗi ca là một tiến trình `vietcell-cli script --json` mới (UTF-8
   qua stdin, `VIETCELL_RECOVERY_DIR`/`LOCALAPPDATA`/`APPDATA` trỏ vào thư mục tạm). Nội dung ô
   cuối được đọc lại bằng `file.exportCsv`; chữ ngoài ASCII được in kèm mã U+ và dạng NFC/NFD.
   Bộ chạy và kịch bản: `evidence/qa/run_cases.py`, `cases_main.py`, `cases_batch2.py`; nhật ký:
   `evidence/qa/cli-cases-main.log`, `evidence/qa/cli-cases-batch2.log`.
   Lưu ý: `script` dừng ở dòng đầu tiên có kết quả `failed`/`partial` (quan sát trong lần chạy này), và lần đầu tôi viết
   công thức bằng dấu `,` thay vì `;` của locale vi. Các ca 06, 09–13 trong `cli-cases-main.log`
   vì thế dừng sớm; chúng được làm lại trong `cli-cases-batch2.log` (ca 20–28). Kết luận chỉ dựa
   trên các dòng đã thực sự chạy.
4. Chế độ một lệnh `vietcell-cli run <lệnh> ... --json` cho cả ba lệnh, không nêu tuỳ chọn
   (`evidence/qa/cli-run-oneshot.log`).
5. `vietcell-cli list --json`: tham số của `edit.find`, `edit.findAll`, `edit.replace` và quét mọi
   lệnh tìm tham số liên quan đến dấu (`evidence/qa/list-json-find-params.txt`).
6. Đọc hướng dẫn sử dụng `docs/huong-dan-su-dung/README.md` ở revision trên và so với
   `upstream/main`; đọc `docs/editing-tools.md`, `docs/commands.md`.

Không chạy: giao diện (ứng dụng `vietcell.exe`, hộp thoại Tìm/Thay thế, thanh Ctrl+F); cổng tự
động hoá; bản `main`. Về cổng: `apps/` chỉ có `vietcell` và `vietcell-cli`; `vietcell-cli` chỉ có
`list`, `run`, `script` (in ra khi gọi `--help`), không có chế độ giao thức công cụ qua stdio mà
spec `automation/agent-interface` mô tả. `docs/demo-progress.md` và `docs/editing-tools.md` ghi
transport MCP còn chưa làm. Ở bản này không có điểm vào chạy được để kiểm cổng.

## 3. Kết quả chính

| Kiểm tra | Kết quả |
| --- | --- |
| Tái hiện EDIT-04 (`repro-EDIT-04.txt`: A1 `Má`, A2 `Mà`, A3 `Ma`, find, findAll, replace `Ma`→`Bo`) | `edit.findAll` → `1 A3`; `edit.replace` → `"1"`; CSV: `Má`, `Mà`, `Bo`. Kết quả báo `Đã dùng mặc định: ignoreAccents = false` (trước sửa: `"3"`, cả ba ô thành `Bo`, mặc định `true`). **Lỗi không còn tái hiện.** |
| `edit.find` mặc định, 1–4 lần liên tiếp từ A1 | mỗi lần đều dừng ở A3 (xác định bằng `home.clear` rồi xuất CSV) |
| Bỏ trống tuỳ chọn so với `ignoreAccents=false` | kết quả, nội dung ô giống hệt; chỉ khác dòng cảnh báo "Đã dùng mặc định" |
| `ignoreAccents=true` | findAll `3 A1 A2 A3`; `edit.find` từ A3 đi A1 rồi A2; replace `"3"`, một lần `history.undo` khôi phục cả ba ô |
| Replace mặc định nhiều ô + hoàn tác | A3 `Ma`, A4 `Ma`, A5 `Ma Má` → `"3"`: `Bo`, `Bo`, `Bo Má`; `Má`, `Mà` giữ nguyên; một lần undo khôi phục đủ |
| Không có ô khớp (chỉ `Má`, `Mà`) | find: `failed` "Không tìm thấy ô phù hợp"; replace/findAll: `failed` "Không có ô nào khớp Ma"; exit 1; ô không đổi |
| Chữ hoa/thường (mặc định) | `ma`/`MA` → A1 `Ma`, A2 `MA`, A3 `ma`; không khớp `Má`, `MÁ`, `má`. `MÁ`/`má` → đúng ba ô có dấu sắc. Replace `MA`→`Bo` chỉ đổi 3 ô không dấu. Không phân biệt hoa thường vẫn giữ (không có tham số `matchCase`) |
| đ/Đ | mặc định `Do` → chỉ `Do`; `đỗ` → `Đỗ`, `đỗ`, `ĐỖ`; `Đo` → chỉ `Đo`; replace `Do`→`X` chỉ đổi `Do`. Bật bỏ dấu: `do` khớp cả 5 ô (đ được gập thành d) |
| Công thức | mặc định `Ma` không khớp `="Má"` hay `=LOWER("MÀ")`, khớp `=CONCAT("M";"a")` (giá trị `Ma`); `searchFormulas=true` mặc định không khớp `="Má"`, bật bỏ dấu thì khớp; replace mặc định: ô công thức khớp theo giá trị được giữ và báo `partial` (đúng S10 cũ) |
| Tra cứu sau một lượt tìm bật bỏ dấu | `MATCH("Ma";A1:A3;0)`=3, `VLOOKUP(...;2;FALSE)`=30, `COUNTIF(A1:A3;"Ma")`=1, `XLOOKUP`=30; lượt findAll tiếp theo không nêu tuỳ chọn → `1 A3` |
| Tham số `range` | findAll `range=A1:A3` → `1 A3`; replace `range=A2:A3` → `"1"` (chỉ A3; A4 ngoài vùng giữ `Ma`); undo khôi phục; bật bỏ dấu `range=A1:A2` → `"2"` |
| Chuỗi thay có dấu | `Ma`→`Mã` chỉ đổi A3 |
| `vietcell-cli run` một lệnh, bỏ trống tuỳ chọn | cả ba lệnh báo `Đã dùng mặc định: ignoreAccents = false` |
| `list --json` | ba lệnh có `ignoreAccents` (logical, không bắt buộc); `edit.findAll` thêm `range`, `searchFormulas`; `edit.replace` thêm `range`. Schema `list --json` chỉ có `name/kind/required`, **không công bố giá trị mặc định** nên không đọc được mặc định từ đây; mặc định áp dụng thấy được qua cảnh báo trong kết quả lệnh. Không lệnh nào khác có tham số về dấu |
| Hướng dẫn sử dụng | cảnh báo "**Thay thế** hiện mặc định **bỏ qua dấu**…" (§5.2, dòng 194–195 ở `upstream/main`) và mục "Thay thế mặc định bỏ qua dấu" (§12, dòng 536) **đã bỏ**; không còn chỗ nào nói mặc định cũ |
| Chữ NFD (dấu tổ hợp) | **có lỗi**, xem QA-EDIT04-01 và QA-EDIT04-02 |

## 4. Kết luận theo scenario (delta, requirement "Diacritic-insensitive matching is opt-in")

| Scenario | Kết luận | Ghi chú |
| --- | --- | --- |
| Default matching distinguishes words | **CHƯA ĐẠT** (do QA-EDIT04-01) | Delta không giới hạn "cells holding the diacritic-bearing word" vào dạng NFC. Với ô lưu `Ma`+U+0301 (hiển thị `Má`), tìm `Ma` mặc định vẫn khớp. Với dữ liệu NFC thì đạt: test tự động đạt, CLI đạt cho find/findAll/replace, hoa thường, đ/Đ, công thức, range |
| Opt-in matching finds both | **ĐẠT** phần lệnh/engine; **KHÔNG KIỂM ĐƯỢC** phần giao diện | "giao diện cho thấy tuỳ chọn đang bật" chưa được kiểm (không chạy GUI, scenario test cũng không phủ) |
| Formula lookups are unaffected by the interface option | **ĐẠT** ở mức lệnh | MATCH/VLOOKUP/COUNTIF/XLOOKUP phân biệt dấu sau lượt tìm bật bỏ dấu; chưa kiểm với hộp thoại GUI đang bật |
| Replace leaves words with other diacritics alone by default | **CHƯA ĐẠT** (do QA-EDIT04-01) | Với ô `Má` lưu dạng NFD, replace mặc định đổi nó thành `Bó` và báo `"2"`. Với dữ liệu NFC (đúng ca tái hiện RT-EDIT-04) thì đạt: kết quả `"1"`, chỉ A3 đổi |
| A command call that omits the option is diacritic-sensitive | **ĐẠT** cho kịch bản (`script`) và dòng lệnh (`run`); **KHÔNG KIỂM ĐƯỢC** qua cổng tự động hoá | Kết quả giống hệt `ignoreAccents=false`, kể cả với ô NFD (cùng sai như nhau, xem QA-EDIT04-01). Bản này không có điểm vào cổng chạy được (mục 2); cổng chỉ được đại diện bằng scenario test (`ParamValues::from_text` + `Session::execute`) |

Hộp thoại Tìm và thay thế mở ra với ô **Bỏ qua dấu tiếng Việt** không chọn (mục What Changes):
**KHÔNG KIỂM ĐƯỢC**. `docs/editing-tools.md` ghi biểu mẫu "derived from the registered command
parameters"; mặc định của lệnh giờ là `false`, nên nhiều khả năng hộp thoại cũng vậy, nhưng đó chỉ
là suy luận từ tài liệu, chưa quan sát trên giao diện. Thanh tìm nhanh Ctrl+F (có hay không cách bật
bỏ dấu) cũng chưa kiểm.

## 5. Lỗi phát hiện

### QA-EDIT04-01: Mức đề nghị Trung bình. Tìm/Thay thế mặc định vẫn coi chữ dấu tổ hợp (NFD) là không dấu

- Spec: delta scenario "Default matching distinguishes words", "Replace leaves words with other
  diacritics alone by default"; gốc rễ là requirement "Text is normalized on entry" (RT-EDIT-03).
- Tái hiện (`cli-cases-batch2.log`, ca `23-*`), qua `vietcell-cli script --json`:
  ```
  file.new
  cell.set cell=A1 text="Ma<U+0301>"      (chữ Má dạng tổ hợp)
  cell.set cell=A2 text="Ma"
  edit.findAll query=Ma
  edit.replace query=Ma replacement=Bo
  file.exportCsv path=out.csv
  ```
- Thực tế: ô được lưu nguyên dạng NFD (`EXACT` với `Má` NFC = FALSE, `LEN` = 3, tức RT-EDIT-03
  vẫn còn). findAll → `2 A1 A2`; replace → `"2"`; A1 thành `Bo`+U+0301, hiển thị **`Bó`**, một từ
  khác. `edit.find` từ A2 cũng dừng ở A1. Cùng kết quả khi ghi rõ `ignoreAccents=false`.
- Mong đợi: chỉ A2 khớp và đổi; A1 giữ `Má`.
- Cơ chế quan sát được: so khớp theo chuỗi con (`Ma Má` → `Bo Má`). Chuỗi `Ma` khớp phần
  `M`,`a` đứng trước dấu tổ hợp U+0301, nên phần thay thế giữ lại U+0301 và nó gắn vào `o`.
- Phạm vi: chỉ ảnh hưởng ô lưu dạng NFD (gõ bằng bộ gõ ở chế độ Unicode tổ hợp, dán, kịch bản hoặc
  CLI). Nhập CSV vẫn chuẩn hoá NFC (retest `tep.md` C01–C06), nên dữ liệu nhập tệp không bị.
- Có sẵn trên main hay không: không phải hồi quy của thay đổi này. Lỗi tái hiện cả với
  `ignoreAccents=false`, tức đường so khớp phân biệt dấu đã có trước. Trên `main`, mặc định
  `true` thì ô này cũng bị thay như mọi ô có dấu. Có khả năng có sẵn trên main với
  `ignoreAccents=false`, nhưng **chưa kiểm trên bản main**.
- Lý do đề nghị Trung bình chứ không phải Cao: tác hại cùng loại với RT-EDIT-04 (âm thầm đổi
  sang từ khác), nhưng chỉ xảy ra khi ô lưu dạng NFD. Requirement "Text is normalized on entry" đã
  cấm trạng thái đó, và RT-EDIT-03 (Cao, đang mở) đã theo dõi nó.
- Hệ quả với cổng merge: ở mức Trung bình, lỗi này không vượt ngưỡng "open blocker/high defects"
  của AGENTS.md. Nếu PIC nâng lên Cao thì nó chặn merge, và khi đó phải kiểm trên bản main (lần
  này đã bỏ qua).
- Đề nghị: gắn với RT-EDIT-03 (chuẩn hoá NFC khi nhập sẽ đóng lỗi này), hoặc chuẩn hoá cả ô lẫn
  truy vấn trong đường so khớp. Chấp nhận nó như phần còn lại đã biết hay không là quyết định của
  PIC, không phải của QA.

### QA-EDIT04-02: Mức đề nghị Thấp. Cùng một chữ ở hai dạng NFC/NFD không khớp nhau khi tìm

- Hướng 1, truy vấn NFD và ô NFC (`cli-cases-main.log` ca `10-nfd-query`, `cli-cases-batch2.log`
  ca `24-*`): A1 `Má` (NFC), A2 `Mà`, A3 `Ma`; `edit.findAll query=Ma<U+0301>` hoặc
  `edit.replace query=Ma<U+0301> replacement=Bo` → `failed` "Không có ô nào khớp Má", exit 1,
  không ô nào đổi.
- Hướng 2, truy vấn NFC và ô NFD (`cli-cases-main.log` ca `09-nfd-cell`): A1 `Ma<U+0301>`,
  A2 `Ma`; `edit.findAll query=Má` (U+00E1) → `failed` "Không có ô nào khớp Má".
- Với `ignoreAccents=true` thì cả hai hướng đều khớp.
- Mong đợi: hai dạng của cùng chữ `Má` khớp nhau.
- Ảnh hưởng: chỉ bỏ sót kết quả, không hỏng dữ liệu. Cùng gốc với RT-EDIT-03. Có khả năng có sẵn
  trên main với `ignoreAccents=false`, chưa kiểm trên bản main.

Không thấy lỗi Chặn hoặc Cao.

## 6. Ghi chú quy trình (không phải lỗi sản phẩm)

- G1: `docs/process/changes.csv` ghi G1 là "phê duyệt chung trước" của PIC cho mọi proposal trong
  phiên; PIC chưa xem đúng proposal/delta này. Trái AGENTS.md, cần PIC duyệt lại.
- Phần giao diện của delta chưa có test tự động nào phủ (đã nêu trong
  `evidence/scenario-tests-pre-implementation.md`) và báo cáo này cũng chưa kiểm. Cần người kiểm
  trên GUI: mở Ctrl+H, ô "Bỏ qua dấu tiếng Việt" không chọn; bật ô thì tìm thấy cả ba; giao diện
  cho thấy đang bật.
- Hướng dẫn sử dụng giờ không nhắc đến ô **Bỏ qua dấu tiếng Việt** ở đâu cả. Đây chỉ là góp ý tài
  liệu (có thể thêm một câu về cách bật), không phải lỗi.
- Cổng tự động hoá (MCP) chưa có transport chạy được ngoài tiến trình; phần "automation gateway"
  chỉ được phủ qua scenario test cấp engine.

## 7. Kết luận chung

**CHƯA ĐẠT** (bằng chứng agent, chờ người xem xét). Ca tái hiện RT-EDIT-04 như đã báo (dữ liệu
NFC) **đã được sửa**. Phần còn hỏng là đường NFD gắn với RT-EDIT-03 (QA-EDIT04-01), làm hai
scenario delta chưa đạt theo đúng chữ của spec. Chấp nhận phần này như lỗi còn lại đã biết là
quyết định của PIC.

- Đã đạt: trên bản `b4406d1`, mặc định `ignoreAccents` của `edit.find`, `edit.findAll`,
  `edit.replace` là `false` qua kịch bản và dòng lệnh. 9/9 scenario test độc lập đạt, tệp test
  còn nguyên sha256. Hướng dẫn sử dụng đã bỏ cảnh báo mặc định cũ.
- Còn mở: QA-EDIT04-01 (đề nghị Trung bình, phụ thuộc RT-EDIT-03, không phải hồi quy) và
  QA-EDIT04-02 (đề nghị Thấp). Phần giao diện và cổng tự động hoá: KHÔNG KIỂM ĐƯỢC.
- Trước khi merge cần: người xem xét bằng chứng này, quyết định của PIC về QA-EDIT04-01, kiểm GUI,
  G1 đúng proposal, phê duyệt PR và CI xanh.
