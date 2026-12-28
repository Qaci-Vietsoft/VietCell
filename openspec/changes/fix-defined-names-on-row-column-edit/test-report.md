# Báo cáo kiểm thử độc lập: fix-defined-names-on-row-column-edit (RT-CALC-04)

> **Bằng chứng QA của agent, chưa phải nghiệm thu của người.** Báo cáo này do agent kiểm thử độc
> lập lập ra. Nó không thay cho phê duyệt G1, cho việc người review bằng chứng QA hay cho phê duyệt
> PR. Mọi kết luận dưới đây cần người đọc lại và chấp nhận.

- Ngày: 2026-12-29
- Change: `fix-defined-names-on-row-column-edit`, lỗi RT-CALC-04
- Người thực hiện: agent kiểm thử độc lập, phiên riêng. Agent này không viết code cài đặt.
- Đầu vào đã đọc:
  - `proposal.md` (sha256 `399816f0…cacb1`, khớp với bản ghi trước cài đặt)
  - delta `specs/calc/reference-adjustment/spec.md` (sha256 `17b57018…f5be9`, khớp)
  - `evidence/scenario-tests-pre-implementation.md` và `evidence/kiem-chung-cai-dat.md`
  - requirement gốc trong `openspec/specs/calc/reference-adjustment/spec.md`, và
    `openspec/specs/model/defined-names-and-tables/spec.md` (phần "broken name")
  - `vietcell-cli list --json`
  - phần CALC-04 trong `qa/retest-2026-12-21/cong-thuc.md` và các script `repro/cong-thuc/`
- **Không đọc:** `design.md`, `tasks.md`, diff hay lịch sử của code sản phẩm, mã nguồn cài đặt.

## 1. Revision và bản build

| Mục | Giá trị |
| --- | --- |
| Revision được kiểm | `2f78c1d46151e68970ad47b91e2260170b191ad3` (nhánh `fix-defined-names-on-row-column-edit`, cây sạch) |
| CLI bản sửa | `vietcell-cli.exe` build từ revision trên, sha256 `4e4a4cf4dd58f65087a1aaae481a5ceb21b7d7b846d0fdb99245aa0e6375bb48` |
| CLI main (để so sánh) | `wt-main` ở `acd5dc51d505e225301c6a09cfc7670c6065ade7` (= `upstream/main` lúc kiểm), sha256 `a64eec001674ff9ed09959247c9b30967ed33de17ed647eed68078a8760146a1` |
| Tệp scenario test | `crates/engine/tests/name_adjustment_scenarios.rs`, sha256 `4ef457e4c64719fe4541f40d0994afa8fc6f5c7117081705ff5f2ab0c97b595e`. **Khớp** sha256 ghi trong `evidence/scenario-tests-pre-implementation.md`, tức tệp không bị sửa. Commit duy nhất chạm tệp là `620e64b`. |

Cách build: chỉ qua wrapper khoá `cb.sh` với `CB_DIR=wt-clippy` (thư mục target riêng,
`CARGO_INCREMENTAL=0`, touch toàn bộ nguồn khi đổi worktree). Không gọi cargo trực tiếp.
- Bản sửa: `build -p vietcell-cli`, rồi `test -p vietcell-engine --test name_adjustment_scenarios`.
- Main: `build -p vietcell-cli` trong `wt-main`.
- Bản sửa, build lại sau main: `test -p vietcell-engine --no-fail-fast`.

Trước khi tin hai CLI, đã xác nhận:
- `BUILD_RC=0` ở cả hai lần build.
- Hai sha256 khác nhau.
- CLI bản sửa cho kết quả đúng theo bản sửa: `Qual = $A$1:$A$4`, SUM = 65, `CotB = #REF!`.
- CLI main tái hiện lỗi cũ: `Qual = $A$1:$A$3`, SUM = 35, `CotB` vẫn `$B$1` và trỏ vào cột C cũ (35).

Môi trường: Windows 11 Home 10.0.26300, `rustc 1.100.1 (20ddd0171 2026-11-25)`, Python 3.14.5.
Mọi lệnh CLI chạy bằng `vietcell-cli script --json`, có `cwd` và `VIETCELL_RECOVERY_DIR` trong thư
mục scratch, nên không ghi gì vào worktree. Locale mặc định vi-VN: dấu `;` phân cách đối số, dấu
`,` thập phân.

## 2. Những gì đã chạy

| # | Việc | Kết quả | Bằng chứng |
| --- | --- | --- | --- |
| 1 | Scenario test độc lập `name_adjustment_scenarios` | **5 passed; 0 failed** (`TEST_RC=0`) | `evidence/qa/build-and-scenario-tests.log` |
| 2 | Toàn bộ test `vietcell-engine` (`--no-fail-fast`) trên bản sửa | 59 nhóm `test result: ok`, tổng 655 đạt, 0 lỗi (`ENGINE_TEST_RC=0`) | `evidence/qa/engine-tests-full.log` |
| 3 | CLI hộp đen, các scenario của delta (S1–S3), kèm hoàn tác/làm lại, lưu XLSX và mở lại | Đạt hết | `evidence/qa/delta_scenarios.py`, `delta-scenarios-fix.log` (main: `delta-scenarios-main.log`) |
| 4 | Ma trận biên: 13 lệnh hàng + 12 lệnh cột, 277 lần kiểm tên (xem mục 4) | **277/277 OK** (main: 138 không đạt) | `evidence/qa/cases.py`, `cases-fix.log`, `cases-main.log` |
| 5 | Biên bổ sung: tên tương đối/hỗn hợp nhập từ XLSX, tên không ghi trang, vùng hợp (union), mép lưới (hàng 1048576), tên trỏ tên, chuỗi hoàn tác/làm lại | Đạt, trừ tên sổ tính không ghi trang (lỗi QA-CALC04-01) | `evidence/qa/extra.py`, `extra-fix.log`, `extra-main.log` |
| 6 | Hồi quy cho scenario gốc "Structured reference survives a table move" | Đạt | `evidence/qa/table_move.py`, `table-move-fix.log` |

`evidence/qa/harness.py` là module chung: chạy CLI và đọc `xl/workbook.xml` cùng các trang của
tệp XLSX đã lưu.

## 3. Kết luận theo từng scenario của delta

Requirement: *Names, structured references and whole-range references adjust by rule* (MODIFIED).

| Scenario | Kết luận | Căn cứ |
| --- | --- | --- |
| Structured reference survives a table move | **ĐẠT** | Bảng `Bang` (B2:B5) bị dời sang D5:D8 do chèn 3 hàng phía trên và 2 cột bên trái. `=SUM(Bang[Diem])` giữ nguyên văn bản và theo bảng (105 sau khi sửa ô D7). Hoàn tác trả về đúng. Scenario này không đổi so với spec gốc; đây chỉ là kiểm hồi quy. |
| Name definition is adjusted | **ĐẠT** | Chèn 2 hàng tại 3 trong `Vung = $A$1:$A$4` cho `$A$1:$A$6`. SUM gồm cả giá trị mới (315). Ma trận: chèn ở giữa hoặc tại hàng cuối của vùng thì vùng giãn ra; chèn trước vùng thì vùng dịch xuống; chèn sau vùng thì không đổi. Mọi trường hợp đều giống hệt công thức đối chứng. |
| Name whose range is deleted becomes broken, not removed | **ĐẠT** | Xoá hết các ô của tên cho định nghĩa `#REF!` và tên vẫn còn. Đã kiểm: ô đơn, vùng, xoá đúng vùng, xoá vùng bao trùm, cả hàng (`$4:$4`), cả cột (`$D:$D`), `OFFSET(#REF!,…)`, `SUM(#REF!)`. Lưu XLSX ghi `<definedName name="CotB">#REF!</definedName>`, mở lại vẫn `#REF!`. Công thức dùng tên trả `#REF!`. |
| Names follow row and column commands | **ĐẠT** (diễn giải "báo hỏng" ở dưới bảng) | Chạy đúng chuỗi R-13/R-14: `Qual [Workbook]: ='Trang 1'!$A$1:$A$4`; `=SUM(Qual)` chuyển sang B1 và bằng **65**; `CotB [Workbook]: =#REF!`, không trỏ vào cột C cũ, ô `=CotB` ra `#REF!`. Một lần hoàn tác đưa `CotB` về `$B$1`; làm lại cho `#REF!` lần nữa. Lưu, mở lại, tính lại vẫn giữ định nghĩa. Sửa A3 = 1000 thì SUM = 1045. |
| Sheet-scoped names and other sheets | **ĐẠT** | Chèn 2 hàng tại 3 trên `Trang 1`. Các tên trỏ vào `Trang 1` đều được điều chỉnh: phạm vi sổ tính, phạm vi `Trang 1` và phạm vi `Trang 2` (`$A$1:$A$7`, `$B$6`, `$C$6`). Các tên chỉ trỏ vào `Trang 2` giữ nguyên. Một lần hoàn tác trả lại toàn bộ định nghĩa. Làm lại, lưu (giữ đúng `localSheetId`) và mở lại đều khớp. Ma trận còn có thêm: tên `Dup` trùng tên ở hai phạm vi, và tên phạm vi `Trang 2` trỏ vào `Trang 1`. |

Diễn giải "the name list reports it as broken": `formulas.listNames` hiện in `CotB [Workbook]: =#REF!`,
không có nhãn "hỏng" hay cờ riêng. Spec không định nghĩa nhãn riêng nào, và tên hỏng do xoá trang
cũng được liệt kê y như vậy (`TrenS2 [Workbook]: =#REF!`, trên cả main lẫn bản sửa). Vì vậy QA coi
việc định nghĩa hiện `#REF!` trong danh sách là đạt scenario. Tuy nhiên proposal ghi 'danh sách tên
báo "hỏng"', và spec gốc `model/defined-names-and-tables` yêu cầu danh sách báo "broken state". Xem
QA-CALC04-02.

## 4. Ma trận biên (công thức đối chứng)

Cách kiểm: với mỗi tên dạng tham chiếu, trang `O` có một ô `=SUM(<cùng tham chiếu>)`. Trang `O`
không bao giờ bị chèn/xoá hàng, cột. Spec yêu cầu tên được điều chỉnh "by the same rules as a
formula's references". Do đó, sau mỗi lệnh, định nghĩa đã lưu của tên phải bằng tham chiếu trong
công thức đối chứng đã được điều chỉnh. Mỗi tên còn được kiểm năm điều:
- hoàn tác một lần thì định nghĩa trở về như trước lệnh;
- làm lại thì định nghĩa giống ngay sau lệnh;
- lưu XLSX rồi mở lại (`file.open` và `formula.recalculate`) vẫn giữ định nghĩa;
- ô `=SUM(tên)` bằng giá trị của công thức đối chứng;
- giá trị đó giữ nguyên sau khi mở lại.

Dữ liệu là các luỹ thừa của 2, nên mỗi tổng cho biết chính xác những ô nào được cộng.

- Tên (lệnh hàng): `$A$3:$A$6`, ô `$A$4`, hàng `$3:$6`, `$4:$4`, cột `$A:$A`,
  `OFFSET('Trang 1'!$A$3;0;0;4;1)`, hằng `0,1`, công thức `SUM('Trang 1'!$A$3:$A$6)`, tên trỏ
  `Trang 2`, tên phạm vi `Trang 1` và phạm vi `Trang 2` trỏ vào `Trang 1`, `Dup` (sổ tính và phạm vi
  `Trang 2`).
- Lệnh hàng (`count` 1–6): chèn trước vùng, tại hàng đầu, ở giữa, tại hàng cuối, ngay sau hàng cuối,
  xa sau vùng; xoá trước vùng, ở giữa, cắt qua mép trên, cắt qua mép dưới, đúng vùng, bao trùm vùng,
  sau vùng.
- Tên và lệnh cột: tương tự, với `$C$1:$F$1`, `$D$1`, `$C:$F`, `$D:$D`, `$1:$1`, `OFFSET`, tên trỏ
  `Trang 2` và tên theo phạm vi trang.
- Kết quả: **277/277 OK** trên bản sửa. Trên main có 138 không đạt: mọi tên trỏ vào vùng bị ảnh
  hưởng đều không được điều chỉnh.

`formula.defineName` từ chối tham chiếu tương đối và hỗn hợp ("Dùng tham chiếu tuyệt đối như $A$1
trong định nghĩa tên"). Vì vậy các tên `'Trang 1'!A3:A6`, `$A3:$A6`, `A$3:A$6` được nạp vào bằng cách
chèn vào XLSX rồi mở. Chèn 2 hàng tại 4 cho `A3:A8`, `$A3:$A8`, `A$3:A$8`; chèn cột A làm chúng dời
sang cột B. Kết quả giống công thức đối chứng, và hoàn tác đúng.

Biên khác, tất cả đều giống công thức đối chứng:
- Vùng hợp `('Trang 1'!$A$3:$A$4;'Trang 1'!$A$8)` thành `…$A$3:$A$6,…$A$10`.
- `$A$1048576` khi chèn hàng thành `#REF!`.
- `$B$1:$B$1048576` giữ nguyên khi chèn, và co lại thành `$B$1:$B$1048569` khi xoá 7 hàng cuối.
- `$C$1048570:$C$1048575` dời thành `…72:…76`.
- Tên `Alias = Base*2` giữ nguyên văn bản và đúng giá trị (32).
- Chuỗi 4 lệnh (chèn hàng, chèn cột, xoá hàng, xoá cột) cho `#REF!`. Hoàn tác từng bước trả lại
  đúng từng trạng thái trung gian; làm lại 4 lần cho `#REF!`.

## 5. Lỗi phát hiện

### QA-CALC04-01: Tên phạm vi sổ tính có tham chiếu không ghi trang không được điều chỉnh. Đề xuất mức **Trung bình**

- Tái hiện (CLI, `evidence/qa/extra.py` phần E2):
  ```
  file.new
  (A1..A10 = 1, 2, 4, …, 512)
  sheet.add name="Trang 2"
  sheet.activate sheet="Trang 1"
  formula.defineName name=Unq definition="=$A$3:$A$6"
  formula.defineName name=UnqT2 scope="Trang 2" definition="=$A$3:$A$6"
  cell.set cell=E1 text="=SUM(Unq)"
  cell.set cell=F1 text="=SUM($A$3:$A$6)"
  row.insert at=4 count=2
  formulas.listNames
  ```
- Mong đợi (theo quy tắc "như công thức"): công thức F1 thành `SUM($A$3:$A$8)` = 60. `Unq` được dùng
  trên `Trang 1` và trước lệnh cho 60, nên cũng phải theo vùng đó.
- Thực tế: `Unq [Workbook]: =$A$3:$A$6` không đổi, và `=SUM(Unq)` trên `Trang 1` **âm thầm** đổi từ
  60 thành 12. Đây là cùng triệu chứng với RT-CALC-04. Ngược lại, tên `UnqT2` phạm vi `Trang 2` có
  được điều chỉnh khi chèn hàng trên `Trang 2` (thành `$A$6:$A$9`).
- Phạm vi ảnh hưởng: chỉ xảy ra khi người dùng gõ định nghĩa không có tên trang. Định nghĩa tạo từ
  vùng chọn luôn có tên trang, và các tên trong XLSX thường cũng có. Spec không nói tham chiếu không
  ghi trang trong tên phạm vi sổ tính thuộc trang nào. Excel tự thêm trang đang hoạt động khi định
  nghĩa. Cần người quyết định một trong hai hướng:
  - khi định nghĩa, gắn trang đang hoạt động vào tham chiếu (hoặc từ chối định nghĩa không ghi trang);
  - hoặc chấp nhận hành vi hiện tại và ghi rõ vào spec.
- Có trên main không: **có**, vì main không điều chỉnh tên nào. Bản sửa khắc phục mọi trường hợp
  khác nhưng để sót trường hợp này.

### QA-CALC04-02: Danh sách tên không có cờ hoặc nhãn "hỏng" riêng. Đề xuất mức **Thấp**

- Tái hiện: chuỗi S1. `formulas.listNames` in `CotB [Workbook]: =#REF!`.
- Proposal ghi 'danh sách tên báo "hỏng"'. Spec gốc `model/defined-names-and-tables` (Requirement
  *Name and table management is available headless*) yêu cầu danh sách báo "broken state". Kết quả
  JSON chỉ có `text`, không có trường trạng thái.
- Có trên main không: **có**. Tên hỏng do xoá trang cũng chỉ hiện `=#REF!`.
- Không làm hỏng scenario của delta (xem diễn giải ở mục 3), nhưng nên quyết định hoặc sửa câu chữ
  trong proposal, hoặc mở change riêng cho cờ "broken".

### Quan sát (không tính là lỗi của change này)

- Kết quả lệnh hàng/cột chỉ báo "Đã xoá 1 cột" và không báo số công thức hay tên vừa thành `#REF!`.
  Requirement gốc *Adjustment is one atomic, reported, undoable pass* (*Summary reports newly broken
  formulas*) nằm ngoài delta. Main cũng vậy.
- Sau khi `file.open` một tệp XLSX rồi sửa, `file.saveAs` phải có `allowConversion=true`. Đây là hành
  vi có sẵn, không liên quan change này.
- Tên có tham chiếu tương đối hoặc hỗn hợp bị `formula.defineName` từ chối, nhưng nạp được từ XLSX và
  được điều chỉnh đúng.
- Không kiểm giao diện (GUI), hộp quản lý tên, ràng buộc dữ liệu, định dạng có điều kiện hay chèn/xoá
  ô dịch chuyển. Ba mục sau nằm trong "Không làm" của proposal.

## 6. Kết luận chung

**ĐẠT, có ghi chú. Đây là bằng chứng agent, chờ người review.**

- Cả 5 scenario của requirement MODIFIED đều ĐẠT trên bản build `2f78c1d`.
- 5/5 scenario test độc lập đạt, tệp test không bị sửa (sha256 khớp).
- Toàn bộ test engine đạt.
- Ma trận biên 277/277 khớp quy tắc "như công thức", kể cả hoàn tác, làm lại, lưu và mở lại.
- Không có lỗi mức Chặn hay Cao.
- Còn một lỗi Trung bình (QA-CALC04-01: tên sổ tính không ghi trang) và một lỗi Thấp (QA-CALC04-02:
  nhãn "hỏng"). Cả hai đều có trên main và cần người quyết định trước khi merge: sửa trong change này,
  mở change riêng, hay chấp nhận.

Theo quy trình VietSoft, báo cáo này chưa phải nghiệm thu. Vẫn cần:
- người review bằng chứng QA này;
- phê duyệt G1 đã ghi nhận;
- phê duyệt PR hiện hành;
- CI xanh.
