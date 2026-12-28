# Báo cáo kiểm thử độc lập — fix-sheet-protection-enforcement

> **Đây là kiểm thử do agent thực hiện (agent QA), không phải nghiệm thu của con người.**
> Kết quả dưới đây là bằng chứng để người duyệt xem xét; nó không thay cho phê duyệt G2/G3/G4,
> không thay cho phê duyệt PR và không phải chữ ký của ai.

- Ngày kiểm thử: 2026-12-28
- Nhánh / bản dựng được kiểm: `fix-sheet-protection-enforcement`, HEAD
  `876d0aa284b84a31cf70d22b61fe406de952b2c0` (cây làm việc sạch khi bắt đầu)
- Người thực hiện: agent QA độc lập (không viết mã sửa lỗi, không sửa mã sản phẩm, không sửa
  scenario test)

## 1. Đầu vào đã dùng

Đặc tả (đầu vào chính duy nhất):

- `openspec/changes/fix-sheet-protection-enforcement/proposal.md`
- `openspec/changes/fix-sheet-protection-enforcement/specs/model/workbook-structure/spec.md`

Tệp khác đã đọc (để người duyệt đánh giá tính độc lập):

- `crates/engine/tests/protection_enforcement_scenarios.rs` — scenario test do agent kiểm thử
  độc lập viết trước khi cài đặt; chỉ đọc để chạy và để biết tên/tham số lệnh. Không sửa.
- `Cargo.toml` (gốc workspace, phần profile) và `crates/engine/Cargo.toml` — chỉ để dựng một
  crate thử nghiệm bên ngoài kho dùng chung thư mục build.
- `crates/core/src/value.rs` — chỉ đọc tên các biến thể của `enum Value` (để so giá trị ô).
- `qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-13.txt`, `repro-EDIT-15.txt`.
- Danh sách lệnh và tham số lấy từ `vietcell-cli list --json`.

Không đọc: `design.md`, `tasks.md`, `evidence/kiem-chung-cai-dat.md`, mã nguồn phần sửa lỗi,
git log/diff của mã sản phẩm. (Chỉ liệt kê tên tệp trong thư mục `evidence/`.)

## 2. Môi trường

- Windows 11 Home 10.0.26300, Git Bash; `rustc 1.100.1 (20ddd0171 2026-11-25)`
- `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-protect`, profile `dev`/`test`
- CLI: `cargo build -p vietcell-cli` → `vietcell-cli.exe` (dựng lại từ HEAD trên, 2026-12-28)
- Giao diện mặc định tiếng Việt (vi-VN); trang mặc định "Trang 1"
- Python 3 + `cli_probe.py`, `wb_probe.py` (đã lưu trong `evidence/qa/`)
- Crate thử nghiệm ngoài kho (bản sao lưu ở `evidence/qa/rust-harness/`) gọi `Session::execute`
  với tham số dạng văn bản như CLI, để kiểm "không ghi gì / không thêm bước hoàn tác" mà CLI
  không quan sát được (CLI `script` dừng ở lệnh thất bại đầu tiên)

## 3. Tóm tắt kết quả

| Hạng mục | Kết quả |
|---|---|
| Scenario test độc lập `protection_enforcement_scenarios` | 36/36 đạt |
| Toàn bộ test của `vietcell-engine` (`cargo test -p vietcell-engine`) | 57 nhóm, 633 đạt, 0 lỗi, 0 bỏ qua |
| Dò hộp đen qua CLI (`cli_probe.py`, 230 phép thử) | 167 ĐẠT, 19 LỖI*, 19 QUAN-SÁT, 24 KHÔNG-KẾT-LUẬN**, 1 lỗi dựng kịch bản*** |
| Bảo vệ sổ tính qua CLI (`wb_probe.py`, 29 phép thử) | Mọi phép thử có kỳ vọng đều ĐẠT; các phép còn lại là quan sát |
| Dạng "không đổi gì" của các lệnh trong danh sách scenario (`noop-*`, `cf-*`, `qa_listed_paths_in_noop_form`) | 12/12 lệnh trả "Đã hoàn tất" thay vì thất bại: 11 lệnh không ghi gì, riêng CF trùng quy tắc ghi thật (QA-PSE-02) |
| Crate thử nghiệm (`qa_extra.rs`, 11 test) | 10 đạt, 1 thất bại (đúng lỗi QA-PSE-01; mã thoát 101 là đúng kỳ vọng) |
| repro-EDIT-13 | Đã sửa: lệnh ghi đầu tiên vào ô khoá bị từ chối; từng lệnh khi chạy riêng đều bị từ chối |
| repro-EDIT-15 | Đã sửa: mật khẩu sai bị từ chối, sổ vẫn được bảo vệ |

\* 19 dòng LỖI của bộ dò, ánh xạ từng dòng:

| Dòng LỖI trong `cli_probe-output.txt` | Ánh xạ |
|---|---|
| `locked:clearFormat` | QA-PSE-02 (Cao): lệnh trong danh sách scenario, đúng fixture của spec |
| `mixed:clearFormat` | QA-PSE-02 (Cao): vùng hỗn hợp, A2 bị đổi và bị khoá lại |
| `locked:alignBottom`, `locked:decreaseIndent` | QA-PSE-02, phần Thấp: lệnh định dạng không có trong danh sách, không đổi gì nhưng báo thành công |
| `locked:flashFill_data`, `locked:flashFill_edit`, `locked:translate`, `locked2:trimWhitespace_locked_A1` | QA-PSE-02, phần Thấp: không đổi gì (không có gì để điền / bản dịch trùng / không có khoảng trắng); dạng có ghi thật bị từ chối đúng (`locked2:flashFill_pattern`, `locked2:translate_dest`, `locked:trimWhitespace`) |
| `locked:importCsv` | QA-PSE-01 (Cao) |
| `locked:filter`, `locked2:rowFormat2`, `locked2:columnFormat2`, `locked2:rowHide`, `opt2:default_rowFormat`, `opt2:default_columnFormat`, `opt2:formatCells_columnFormat` | QA-PSE-03 (Trung bình) |
| `locked2:versionRestore` | QA-PSE-04 (Trung bình) |
| `locked:group` | Quan sát: phân cấp hàng không phải giá trị/định dạng ô, xem QA-PSE-03 |
| `locked2:sparkline2` | Quan sát: sparkline là đối tượng gắn ô, không phải giá trị/định dạng ô |
\** Bị từ chối vì lý do khác bảo vệ (sai tham số hoặc lỗi riêng của lệnh ở vòng 1). Các đường đó đã
được thử lại đúng tham số ở vòng 2 (tiền tố `locked2:`, `unlocked2:`, `mixed2:`, `opt2:`).
\*** `mixed:paste_partial` không chạy được vì xuống dòng trong kịch bản; thay bằng
`mixed2:paste_partial_row` (qua CLI) và `qa_partial_paste_is_one_undo_step` (qua engine).

**Kết luận: CHƯA ĐẠT.** Requirement "Every cell write path honours sheet protection" còn hai lỗi
mức Cao (QA-PSE-01, QA-PSE-02). Riêng QA-PSE-02 làm scenario "Every write path refuses a locked
cell" thất bại trên đúng fixture của spec (A1 = 10, khoá, định dạng mặc định) ở lệnh *clear
formats*. Requirement "Workbook protection needs its password to turn off"
đạt cả ba scenario, nhưng có một đường hoàn tác vượt qua mật khẩu (QA-PSE-04).

## 4. Bảng scenario → phương pháp → kết quả

### Requirement: Every cell write path honours sheet protection

| Scenario / trường hợp | Phương pháp | Kết quả | Bằng chứng (lệnh → trích kết quả) |
|---|---|---|---|
| Every write path refuses a locked cell: replace, fill down, fill series, clear contents, clear formats, cut, sort, merge, text to columns, bold, number format, CF, validation, hyperlink, note, checkbox, table (khi lệnh thực sự đổi ô) | Scenario test engine (kiểm cả "A1 giữ 10, định dạng cũ, không thêm bước hoàn tác, workbook không đổi") + CLI `locked:`/`locked2:` | ĐẠT | `cargo test -p vietcell-engine --test protection_enforcement_scenarios` → `test result: ok. 36 passed; 0 failed`; CLI vd. `edit.replace query=khoá replacement=mở` → `failed: Không thực hiện được: Ô đang được bảo vệ, không thể chỉnh sửa.`; `data.sort keys=A:desc range=A1:A3 expand=no`, `data.validation range=A1 kind=integer …`, `insert.table range=A1:B3` → cùng lý do |
| Cùng scenario, đúng fixture của spec (A1 = 10, khoá, **định dạng mặc định**) và dạng lệnh không đổi gì | CLI `noop-*`, `cf-*` + `qa_listed_paths_in_noop_form` | **LỖI** (QA-PSE-02) | `home.clearFormat` trên A1 định dạng mặc định → `Đã hoàn tất`. Cũng trả "Đã hoàn tất": number format trùng mã, sort vùng đã sắp xếp, checkbox trên ô đã là checkbox, note/hyperlink/validation trùng, clear/cut ô trống, merge vùng đã gộp, text to columns không có dấu tách (không ghi gì, không thêm bước hoàn tác). **CF trùng quy tắc: `unchanged=false undo 5->6`**, tức thêm thật một quy tắc vào ô khoá. Scenario test không bắt được vì fixture của nó đặt A1 định dạng `0.0` trước (agent không sửa test) |
| Đường ghi thêm ngoài danh sách: dán nội bộ, dán đặc biệt (giá trị/cộng/định dạng), cắt rồi dán vào ô khoá, gộp theo hàng, bỏ gộp, nghiêng/gạch chân/gạch ngang, phông, cỡ chữ, màu chữ/nền, viền, căn lề, xuống dòng, thu nhỏ, xoay chữ, thụt lề, tiền tệ, phần trăm, số lẻ, kiểu ô, chép định dạng, đổi ô chọn, AutoSum, chèn hàm, điền nhanh, xoá khoảng trắng, tổng phụ, hợp nhất, thống kê mô tả, goal seek, sửa chính tả, dịch vào ô đích | Crate thử nghiệm (`qa_extra_write_paths_write_nothing_and_add_no_undo_step`: kiểm workbook không đổi, số bước hoàn tác không đổi) | ĐẠT | Các dòng `OK … kind=failed unchanged=true undo_unchanged=true Không thực hiện được: Ô đang được bảo vệ…` trong `rust-harness-output.txt`. Ngoại lệ trong cùng tệp: `insert.removeHyperlink`, `insert.removeNote`, `home.clearRules` (`kind=done`, ô chưa có liên kết/ghi chú/quy tắc) và `data.removeDuplicates` (`0/3`, không có trùng) là dạng không đổi gì (QA-PSE-02, Thấp); `insert.symbol` trên A1 bị từ chối vì lý do khác (ô số). Dạng có ghi thật của các lệnh này bị từ chối đúng qua CLI: `locked:removeHyperlink`, `locked:removeNote`, `locked:clearRules`, `locked:removeDuplicates`, `locked2:symbol2` |
| Đường ghi thêm khác, qua CLI: ký hiệu, solver, áp kịch bản, bảng dữ liệu, PivotTable vào ô đích trống, lọc nâng cao chép ra, xoá quy tắc CF đang có (`manageRules action=delete index=0`) | CLI `locked:`/`locked2:`/`wb_probe` | ĐẠT | Cùng lý do `Ô đang được bảo vệ, không thể chỉnh sửa.` |
| Nhập CSV vào trang đang bảo vệ | CLI + crate thử nghiệm | **LỖI** (QA-PSE-01) | `file.importCsv path=in.csv "sheet=Trang 1"` → `Đã nhập CSV (UTF-8) gồm 1 dòng, 2 cột`; CSV xuất ra `"99";"98"` (A1 khoá từ 10 thành 99) |
| Ô mở khoá vẫn ghi được | CLI `unlocked:` / `unlocked2:` (24 + 13 lệnh) | ĐẠT | vd. `cell.set` → A1=5; `edit.paste text=777` → A1=777; `data.flashFill` → `An/Binh/Cuong`; `home.autoSum` → A4=60; `cell.toggleCheckbox` → `TRUE` |
| Mixed range is refused as a whole: fill, clear, format trên A1(khoá):A2(mở) | Scenario test (fill down/up, clear, bold, number format) + CLI `mixed:`/`mixed2:` (thêm fillColor, cut, sort, replace, validation, CF, text to columns, merge, table, hyperlink, checkbox) | ĐẠT khi ô khoá có thay đổi | vd. `home.fillColor` trên A1:A2 → `failed: … Ô đang được bảo vệ…` |
| Mixed range: lệnh định dạng mà ô khoá không đổi | CLI `edge-*` + crate thử nghiệm `qa_mixed_clear_format` | **LỖI** (QA-PSE-02) | `home.clearFormat` trên A1:A2 (A1 định dạng mặc định) → `done … unchanged=false undo 4->5 A2.locked=true`; sau đó `cell.set cell=A2 text=22` → `failed: Ô đang được bảo vệ…` |
| Partial paste (scenario đã có) | Scenario test + CLI `mixed2:paste_partial_row` + `qa_partial_paste_is_one_undo_step` | ĐẠT | `edit.paste "text=7<TAB>8"` (B1 mở) → `Chỉ hoàn tất một phần: 1. Chưa hoàn tất: A1`; engine: kind=partial, A1=10, A2=8, đúng 1 bước hoàn tác, hoàn tác gỡ A2 |
| Protection option allows the matching action only (formatCells: đậm được, gõ giá trị bị từ chối) | Scenario test + CLI `opt:`/`opt2:` | ĐẠT | `review.protectSheet formatCells=true` → `home.bold` `Đã hoàn tất`; `cell.set cell=A1 text=5` → `failed: Ô đang được bảo vệ…`; cũng từ chối `home.clear`, `edit.paste`, `home.mergeCells`, `data.validation`, `insert.hyperlink`; cho phép `home.fillColor`, `home.numberFormat`, `home.clearFormat`, `edit.formatPainter`, CF |
| Tùy chọn insertRows / insertColumns / deleteRows / deleteColumns | CLI `opt:` | ĐẠT | `insertRows=true`: `row.insert at=5` → `Đã chèn 1 hàng`, `row.delete at=5` → `Thao tác không được phép trên trang tính đã bảo vệ.` |
| Tùy chọn formatRows / formatColumns / autofilter | CLI `opt2:` / `locked2:` | **LỖI** (QA-PSE-03) | Có tùy chọn: cho phép (đúng). Không có tùy chọn: `row.format range=A1 size=40` → `Đã định dạng 1 hàng`; `row.format range=A1 visibility=hidden` → `Đã định dạng 1 hàng`; `column.format range=A1 size=30` → `Đã định dạng 1 cột`; `data.filter range=A1:A3` → `Đã hoàn tất` |
| Tùy chọn sort | CLI `opt2:` | ĐẠT (quan sát) | `sort=true` + vùng mở khoá → sắp xếp được; `sort=true` + vùng có ô khoá → bị từ chối (giống Excel) |
| Automation write paths are checked too | Scenario test (`automation_write_paths_are_checked_too`) + toàn bộ dò CLI dùng đường văn bản | ĐẠT | Như các dòng trên: CLI và engine cho cùng lý do |
| Lý do bằng ngôn ngữ giao diện | Mọi phép thử | ĐẠT | vi-VN: `Không thực hiện được: Ô đang được bảo vệ, không thể chỉnh sửa.` / `Thao tác không được phép trên trang tính đã bảo vệ.` |
| Không thêm bước hoàn tác khi bị từ chối; hoàn tác sau đó gỡ đúng bước trước | Scenario test + `qa_refused_command_then_undo_reverts_previous_step_only` | ĐẠT | Sau khi `home.bold` bị từ chối, `history.undo` gỡ đúng lệnh `cell.set A2=5` trước đó; A1 giữ 10; trang vẫn bảo vệ |
| Trang bảo vệ có mật khẩu | CLI `pw:` | ĐẠT | `review.protectSheet password=abc` → `home.bold` bị từ chối; `review.unprotectSheet password=sai` → `Mật khẩu không đúng. Trang vẫn được bảo vệ.`; đúng mật khẩu → định dạng được |

### Requirement: Workbook protection needs its password to turn off

| Scenario / trường hợp | Phương pháp | Kết quả | Bằng chứng |
|---|---|---|---|
| Wrong password keeps the workbook protected | Scenario test + CLI | ĐẠT | `review.protectWorkbook on=false password=sai` → `failed: Mật khẩu không đúng. Sổ tính vẫn được bảo vệ.`; sai hoa/thường (`XYZ`), bỏ dấu (`matkhau` cho `mậtkhẩu`) cũng bị từ chối |
| Empty / missing password keeps the workbook protected; adding a sheet still refused | Scenario test + CLI | ĐẠT | `password=` và không có `password` → như trên; `sheet.add` → `Cấu trúc sổ làm việc đang được bảo vệ.`; đổi tên/xoá trang cũng bị từ chối |
| Correct password turns protection off; adding a sheet allowed | Scenario test + CLI | ĐẠT | `on=false password=xyz` → `Đã hoàn tất`; `sheet.add name=Mới` → `Đã hoàn tất`; mật khẩu có dấu cách và có dấu tiếng Việt cũng đúng |
| Protection without a password turns off freely | Scenario test + CLI | ĐẠT | `on=true` rồi `on=false` → `Đã hoàn tất` |
| Mật khẩu sai không thêm bước hoàn tác | `qa_workbook_reprotect_keeps_password` | ĐẠT | `mật khẩu sai: undo không đổi (1)` |
| Hoàn tác sau khi bật bảo vệ có mật khẩu | `qa_workbook_undo_after_protect` | **LỖI** (QA-PSE-04) | `history.undo` → `protect_workbook=false`, `sheet.add` → `done` (không cần mật khẩu) |

### Kịch bản tái hiện cũ

| Kịch bản | Kết quả | Trích |
|---|---|---|
| `repro-EDIT-13.txt` | ĐẠT (RT-EDIT-13 đã sửa cho các lệnh trong kịch bản) | Dòng 5 `edit.paste text=777` → `failed: Không thực hiện được: Ô đang được bảo vệ, không thể chỉnh sửa.` (kịch bản dừng, không tạo `p13.csv`). Chạy riêng từng lệnh sau phần chuẩn bị: `edit.replace`, `home.fillDown`, `home.bold`, `home.clear` đều trả cùng lý do |
| `repro-EDIT-15.txt` | ĐẠT (RT-EDIT-15 đã sửa) | Dòng 2 `review.protectWorkbook on=false password=sai` → `failed: Mật khẩu không đúng. Sổ tính vẫn được bảo vệ.`; `sheet.add` sau mật khẩu sai bị từ chối (scenario test) |

## 5. Lỗi phát hiện

### QA-PSE-01 — Nhập CSV ghi đè ô khoá trên trang đang bảo vệ — đề xuất mức **Cao**

`file.importCsv` vào trang đang bảo vệ ghi thẳng vào ô khoá, kể cả khi có hoặc không có tham số
`sheet`. Lệnh thêm một bước hoàn tác, và trang vẫn ở trạng thái bảo vệ. Đây là một lệnh ghi giá
trị ô mà không qua kiểm tra bảo vệ, nên trái với "No command SHALL write to a locked cell on a
protected sheet" và scenario "Automation write paths are checked too".

Tái hiện (`in.csv` chứa `99,98`):

```
cell.set cell=A1 text=10
review.protectSheet
file.importCsv path=in.csv "sheet=Trang 1"
file.exportCsv path=imp.csv
```

Kết quả: `Đã nhập CSV (UTF-8) gồm 1 dòng, 2 cột`; `imp.csv` = `"99";"98"`. Engine:
`A1=Number(99.0) undo 2->3 sheets=1 protect=true`. Kỳ vọng: lệnh thất bại vì bảo vệ, A1 giữ 10.

### QA-PSE-02 — Lệnh nhắm vào ô khoá vẫn "thành công" khi ô khoá không đổi; CF trùng quy tắc ghi thật; vùng hỗn hợp ghi phần mở khoá — đề xuất mức **Cao**

Có vẻ phép kiểm chỉ hỏi "ô khoá có bị thay đổi không", trong khi spec hỏi "lệnh có nhắm vào ô
khoá không". Scenario "Every write path refuses a locked cell" viết "targets a range that
includes A1 → the command fails". Scenario "Mixed range…" yêu cầu lệnh định dạng trên A1:A2 thất
bại và không ô nào đổi. Các biểu hiện:

1. **Lệnh trong danh sách, đúng fixture của spec.** A1 = 10, khoá, định dạng mặc định, trang bảo
   vệ mặc định: `home.clearFormat` → `Đã hoàn tất` (kỳ vọng: thất bại vì bảo vệ). Không ghi gì,
   không thêm bước hoàn tác. Scenario test độc lập không bắt được vì fixture của nó đặt A1 định
   dạng `0.0` trước khi bảo vệ. Agent QA không sửa test này; người duyệt cần quyết định có bổ
   sung scenario test hay không.
2. **Các lệnh khác trong danh sách, ở dạng không đổi gì**, đều trả "Đã hoàn tất" thay vì thất bại
   (không ghi gì, không thêm bước hoàn tác): number format trùng mã, sort vùng đã sắp xếp
   (`Đã hoàn tất, có cảnh báo`), checkbox trên ô đã là checkbox, note/hyperlink/validation trùng
   nội dung, clear contents và cut trên ô khoá trống, merge vùng đã gộp, text to columns không có
   dấu tách (`evidence/qa/noop-cases-output.txt`, `qa_listed_paths_in_noop_form`).
3. **CF trùng quy tắc ghi thật vào ô khoá.** Khi A1 đã có quy tắc `greaterThan 5 fill FF0000`, lệnh
   `home.conditionalFormat` giống hệt vẫn thành công, có thể lặp nhiều lần, và mỗi lần thêm một
   quy tắc mới (engine: `cf_same kind=done unchanged=false undo 5->6`). Quy tắc khác, vùng rộng hơn
   hoặc màu khác thì bị từ chối đúng (`evidence/qa/cf-cases-output.txt`).
4. **Vùng hỗn hợp.** Khi A1 (khoá) đã có sẵn giá trị định dạng mà lệnh sẽ đặt, lệnh vẫn thành
   công và ghi vào A2 (mở khoá):
   - `home.clearFormat` trên A1:A2, A1 định dạng mặc định → `Đã hoàn tất`; workbook đổi; thêm 1
     bước hoàn tác. Xoá định dạng còn đặt lại A2 về **bị khoá**, nên người dùng không gõ vào A2
     được nữa (`cell.set cell=A2 text=22` → `Ô đang được bảo vệ…`).
   - `home.numberFormat code=0.0` trên A1:A2 khi A1 đã có `0.0` → `Đã hoàn tất`.
   - `home.alignBottom` trên A1:A2 khi A1 căn dưới mặc định và A2 căn trên → `Đã hoàn tất`.

Cùng gốc, mức Thấp (lệnh không có trong danh sách scenario, ô khoá hoàn toàn, không đổi gì nhưng
báo thành công): `home.alignBottom`, `home.decreaseIndent`, `data.trimWhitespace` (không có khoảng
trắng thừa), `data.flashFill`/`edit.flashFill` (không có gì để điền), `data.removeDuplicates`
(không trùng), `review.translate` (bản dịch trùng giá trị), và `insert.removeHyperlink`/
`insert.removeNote`/`home.clearRules` khi ô không có liên kết, ghi chú hay quy tắc.

Tái hiện biểu hiện 1:

```
cell.set cell=A1 text=10
cell.set cell=A2 text=20
cell.set cell=A3 text=30
review.protectSheet
selection.set cell=A1 range=A1
home.clearFormat                -> Đã hoàn tất   (kỳ vọng: thất bại vì bảo vệ)
```

Tái hiện biểu hiện 3:

```
cell.set cell=A1 text=10
home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1
review.protectSheet
home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1   -> Đã hoàn tất (thêm quy tắc)
home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1   -> Đã hoàn tất (thêm quy tắc)
```

Tái hiện biểu hiện 4 (`evidence/qa/scripts/mixed-clearformat.txt`):

```
cell.set cell=A1 text=10
cell.set cell=A2 text=20
review.lockCell range=A2 locked=false
review.protectSheet
cell.set cell=A2 text=21        -> Đã hoàn tất (A2 đang mở)
selection.set cell=A1 range=A1:A2
home.clearFormat                -> Đã hoàn tất   (kỳ vọng: thất bại vì bảo vệ)
cell.set cell=A2 text=22        -> Không thực hiện được: Ô đang được bảo vệ…  (A2 đã bị khoá lại)
```

Cùng hiện tượng: `evidence/qa/scripts/edge-mixed_numfmt_A1_same.txt`,
`edge-mixed_alignBottom_A1_default.txt`. Khi A1 có định dạng riêng (như trong scenario test), lệnh
bị từ chối đúng.

### QA-PSE-03 — Tùy chọn formatRows / formatColumns / autofilter không chặn gì khi tắt — đề xuất mức **Trung bình**

Với `review.protectSheet` mặc định (các tùy chọn này = false), đổi cao hàng, đổi rộng cột, ẩn
hàng và bật lọc tự động vẫn thành công. Vì vậy bật tùy chọn không đổi gì cả. Điều này trái với
mục proposal "các tùy chọn … tiếp tục cho phép đúng loại thao tác tương ứng". Đây không phải ghi
giá trị/định dạng ô, nên có thể nằm ngoài delta. Agent không đối chiếu với `main`: yêu cầu giao
việc cấm tạo thư mục build mới (đĩa gần đầy), nên không rõ lỗi có từ trước thay đổi này hay không.
Cần người phân loại.

```
cell.set cell=A1 text=10
review.protectSheet
row.format range=A1 size=40            -> Đã định dạng 1 hàng
row.format range=A1 visibility=hidden  -> Đã định dạng 1 hàng
column.format range=A1 size=30         -> Đã định dạng 1 cột
data.filter range=A1:A3                -> Đã hoàn tất
```

(`data.group rows=2:3` cũng thành công. Ghi lại như quan sát.)

### QA-PSE-04 — Lịch sử (hoàn tác / khôi phục phiên bản) gỡ bảo vệ có mật khẩu mà không cần mật khẩu — đề xuất mức **Trung bình**

- `review.protectWorkbook on=true password=xyz` rồi `history.undo` → bảo vệ sổ bị tắt, `sheet.add`
  thành công. Như vậy có một cách tắt bảo vệ sổ không cần mật khẩu, trái với "turning it off SHALL
  require that same password".
- `review.protectSheet password=abc` rồi `history.undo` → trang hết bảo vệ (Thấp).
- `history.versionSave` → (sửa) → `review.protectSheet [password=abc]` → `history.versionRestore id=1`
  → ô khoá bị ghi lại giá trị cũ và trang hết bảo vệ (`protect_sheet=false`). Sau đó
  `cell.set cell=A1 text=5` thành công.

Requirement "Protection restricts edits without providing security" vẫn giữ nguyên, nên người
duyệt có thể coi các lệnh lịch sử là ngoài phạm vi. Ghi lại để quyết định.

### QA-PSE-05 — Lệnh chép/đặt định dạng lên ô mở khoá làm ô đó bị khoá lại — đề xuất mức **Thấp**

Trên trang đang bảo vệ, `edit.formatPainter source=D5`, `home.cellStyle name=Good`,
`edit.pasteSpecial what=formats` (nguồn là ô khoá) và `home.clearFormat` áp lên ô **mở khoá** đều
thành công, nhưng đặt lại thuộc tính khoá của ô đó thành bị khoá. Lần gõ sau bị từ chối, và không
có cảnh báo gì. Spec không nói rõ chuyện này; ghi lại để người duyệt quyết định
(`evidence/qa/scripts/edge-formatPainter_unlocked.txt`, `edge-cellStyle_unlocked.txt`,
`edge-pasteFormats_unlocked.txt`, `unlocked-clearformat.txt`).

### Quan sát khác (không đề xuất là lỗi)

- Đối tượng nổi neo vào ô khoá vẫn chèn được: `sparkline.insert source=A1:C1 destination=F1`,
  `insert.equation`, `object.insertTextBox`. Chúng không phải giá trị/định dạng ô.
- `review.protectWorkbook on=true password=moi` khi sổ đã được bảo vệ bằng `xyz` trả "Đã hoàn tất"
  nhưng vẫn giữ mật khẩu cũ (tắt bằng `moi` thất bại, bằng `xyz` thành công). Không có lỗ hổng, chỉ
  là thông báo gây hiểu lầm.
- Thông báo dán một phần (`Chỉ hoàn tất một phần: 1. Chưa hoàn tất: A1`) có nêu ô không được ghi
  nhưng không nêu lý do bảo vệ. Scenario đã có chỉ yêu cầu nêu ô.
- Lưu XLSX rồi mở lại không kiểm được: `file.open` trên tệp đang mở chỉ chuyển sang sổ đang mở.
  Lưu bảo vệ sổ vào XLSX nằm ngoài phạm vi (RT-EDIT-16).

## 6. Kết luận

| Requirement | Kết luận của agent QA |
|---|---|
| Every cell write path honours sheet protection | **CHƯA ĐẠT**: các đường trong danh sách scenario bị từ chối đúng khi chúng thực sự đổi ô khoá, và 36/36 scenario test đạt. Nhưng scenario "Every write path refuses a locked cell" thất bại ở *clear formats* trên đúng fixture của spec, và ở dạng không đổi gì của các lệnh khác trong danh sách. CF trùng quy tắc ghi thật vào ô khoá, scenario "Mixed range…" thất bại khi ô khoá không đổi (QA-PSE-02), và nhập CSV ghi đè ô khoá (QA-PSE-01) |
| Workbook protection needs its password to turn off | **ĐẠT** cả ba scenario; còn QA-PSE-04 (hoàn tác vượt mật khẩu) chờ người phân loại |

Đề xuất: chưa chuyển sang nghiệm thu khi QA-PSE-01 và QA-PSE-02 chưa được sửa hoặc chưa được người
duyệt hạ mức có ghi lý do. QA-PSE-03/-04/-05 cần người quyết định trong hay ngoài phạm vi. Sau khi
sửa, cần chạy lại `cli_probe.py`, `wb_probe.py`, crate thử nghiệm và scenario test trên bản dựng mới.

Nhắc lại: đây là kết quả kiểm thử của agent, không phải nghiệm thu của con người.

## 7. Tệp bằng chứng (`evidence/qa/`)

- `cli_probe.py`, `cli_probe-output.txt`: dò hộp đen 230 phép thử qua CLI
- `wb_probe.py`, `wb_probe-output.txt`: bảo vệ sổ tính và các trường hợp lịch sử/nhập CSV
- `scripts/*.txt`, `edge-cases-output.txt`: kịch bản biên (vùng hỗn hợp, khoá lại ô mở) và kết quả
- `scripts/noop-*.txt`, `noop-cases-output.txt`: dạng không đổi gì của các lệnh trong danh sách scenario
- `scripts/cf-*.txt`, `cf-cases-output.txt`: định dạng có điều kiện trùng quy tắc
- `repro-output.txt`: kết quả chạy repro-EDIT-13 / repro-EDIT-15
- `rust-harness/Cargo.toml`, `rust-harness/tests/qa_extra.rs`, `rust-harness-output.txt`: crate
  thử nghiệm ngoài kho; dựng lại bằng cách chép vào thư mục tạm, thêm `src/lib.rs` rỗng và
  `Cargo.lock` của kho, sửa đường dẫn `path` nếu cần
- `engine-suite-summary.txt`: tóm tắt `cargo test -p vietcell-engine`

---

# Vòng 2 (2026-12-28, bản 09036c7)

> **Vẫn là kiểm thử do agent thực hiện, không phải nghiệm thu của con người.** Phần vòng 1 ở trên
> giữ nguyên, không sửa.

- Bản được kiểm: HEAD `09036c76d6450e5a866bff3b9ca56849609cd84b`. Bản sửa mã nằm ở `930b9b5`;
  `09036c7` chỉ thêm báo cáo vòng 1. Agent chỉ biết điều này qua tiêu đề commit trong `git log
  --oneline`, không đọc diff hay mã nguồn.
- Đầu vào: như vòng 1 (proposal, delta spec, tệp scenario test hiện có, chương trình đã dựng).
  Không đọc `design.md`, `tasks.md`, `kiem-chung-cai-dat.md`, mã sản phẩm hay diff.
- Dựng lại: `cargo build -p vietcell-cli` báo `Finished` (bản dựng đã khớp nguồn hiện tại). Crate
  thử nghiệm ngoài kho dựng lại `vietcell-engine` từ nguồn mới (3m 21s). Cùng
  `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-protect`; trong lúc chạy bộ test
  engine không có tiến trình cargo/rustc nào khác.

## V2.1 Kết quả chạy lại

| Hạng mục | Vòng 1 (876d0aa) | Vòng 2 (09036c7) |
|---|---|---|
| Scenario test `protection_enforcement_scenarios` | 36/36 | 36/36 đạt |
| `cargo test -p vietcell-engine` | 633 đạt / 0 lỗi | 57 nhóm, 633 đạt, 0 lỗi, 0 bỏ qua; toàn bộ 55 s |
| `qa_fuzz_large_data_stays_within_time_bounds` | — | Đạt cả hai lần: trong cả bộ (nhóm `qa_fuzz…` 8 test xong trong 10,00 s); chạy riêng 13,02 s. Giới hạn 120 s, không gần ngưỡng khi máy rảnh |
| `cli_probe.py` (230 phép thử) | 167 ĐẠT / 19 LỖI | 169 ĐẠT / 17 LỖI / 19 QUAN-SÁT / 24 KHÔNG-KẾT-LUẬN / 1 SETUP-FAIL. Hai dòng đổi từ LỖI sang ĐẠT: `locked:importCsv`, `mixed:clearFormat`; mọi dòng khác giữ nguyên kết luận |
| `wb_probe.py` (29 phép thử) | mọi kỳ vọng đạt | Kết luận giống hệt vòng 1. Hai ca nhập CSV nay bị từ chối với lý do bảo vệ |
| Kịch bản `edge-*`, `mixed-clearformat`, `unlocked-clearformat` | xem vòng 1 | Vùng hỗn hợp nay bị từ chối; còn hiện tượng khoá lại ô mở (QA-PSE-05) |
| Kịch bản `noop-*` | 11 "Đã hoàn tất" | CF trùng quy tắc nay bị từ chối; 11 ca còn lại vẫn "Đã hoàn tất" (không ghi gì) |
| Kịch bản `cf-*` (5 ca) | 1 ca ghi thật | 5/5 bị từ chối với lý do bảo vệ |
| Crate thử nghiệm `qa_extra.rs` (vòng 1, 11 test) | 10/11 | 11/11 đạt (test nhập CSV nay đạt) |
| Crate thử nghiệm `qa_round2.rs` (mới, 6 test) | — | 6/6 đạt |
| `r2_probe.py` (mới, 118 ca hồi quy) | — | 93 ĐẠT, 18 QUAN-SÁT, 7 LỖI. 6 LỖI là ca nhiều vùng không chạy được vì `selection.set` không nhận nhiều vùng (lỗi của kịch bản, không phải sản phẩm; xem V2.3). LỖI còn lại là `r1:clearFormat_spec_fixture` (QA-PSE-02 còn lại) |
| repro-EDIT-13 / repro-EDIT-15 | đã sửa | Vẫn đã sửa (cùng kết quả) |

## V2.2 Trạng thái từng lỗi vòng 1

| Lỗi | Trạng thái | Bằng chứng |
|---|---|---|
| QA-PSE-01 nhập CSV ghi đè ô khoá | **Đã sửa** | `file.importCsv path=in.csv "sheet=Trang 1"` và không có `sheet` → `failed: Ô đang được bảo vệ, không thể chỉnh sửa.`; engine: `unchanged=true undo 2->2`. Không có hồi quy: nhập vào trang mới (`sheet=Nhap`) được, kể cả khi trang khác đang bảo vệ; nhập vào trang không bảo vệ được và hoàn tác được; nhập chỉ chạm ô mở khoá được (`A1=77`). Nhập phủ cả ô khoá và ô mở thì bị từ chối toàn bộ (`csv:protected_partly_unlocked`) |
| QA-PSE-02 (1) clear formats trên đúng fixture của spec | **Còn mở**, đề xuất hạ xuống **Trung bình** (xem V2.4) | `home.clearFormat` trên A1 = 10 khoá, định dạng mặc định → `[done] Đã hoàn tất`; engine `unchanged=true undo 4->4` |
| QA-PSE-02 (2) dạng không đổi gì của các lệnh khác trong danh sách | **Còn mở**, cùng gốc với (1), Trung bình | Vẫn "Đã hoàn tất", không ghi gì, không thêm bước hoàn tác: number format trùng, sort vùng đã sắp xếp, checkbox trên checkbox, note/hyperlink/validation trùng, clear/cut ô trống, merge vùng đã gộp, text to columns không có dấu tách (`r2_noop_on_locked_cells`, `r2-noop-cases-output.txt`) |
| QA-PSE-02 (3) CF trùng quy tắc ghi thật | **Đã sửa** | `cf-same_rule_twice` → `failed: Ô đang được bảo vệ…`; engine `cf_same kind=failed unchanged=true undo 5->5` |
| QA-PSE-02 (4) vùng hỗn hợp ghi phần mở khoá | **Đã sửa** | `home.clearFormat` trên A1:A2 → `failed`; engine `unchanged=true undo 4->4 A2.locked=false`; numberFormat trùng mã, alignBottom, cellStyle Normal trên vùng hỗn hợp đều bị từ chối |
| QA-PSE-02, phần Thấp (lệnh ngoài danh sách không đổi gì) | **Còn mở**, Thấp | alignBottom, decreaseIndent, trimWhitespace, removeDuplicates, removeHyperlink/removeNote/clearRules, flashFill, translate ở dạng không đổi gì vẫn báo thành công |
| QA-PSE-03 tùy chọn formatRows/formatColumns/autofilter không chặn gì | **Còn mở, không đổi**, Trung bình | `row.format` (cỡ, ẩn), `column.format`, `data.filter`, `data.group` vẫn thành công với bảo vệ mặc định |
| QA-PSE-04 hoàn tác / khôi phục phiên bản vượt mật khẩu | **Còn mở, không đổi**, Trung bình | `protectWorkbook on=true password=xyz` → `history.undo` → `sheet.add` thành công; `history.versionRestore` gỡ bảo vệ trang |
| QA-PSE-05 chép/đặt định dạng lên ô mở khoá làm ô bị khoá lại | **Còn mở, không đổi**, Thấp | `r2_unlocked_format_relock`: clearFormat, cellStyle, formatPainter → `A2.locked_after=true`; CLI: lệnh định dạng thành công, sau đó `cell.set cell=A2` bị từ chối |
| Quan sát (sparkline/phương trình/hộp văn bản, bật lại bảo vệ sổ với mật khẩu mới, thông báo dán một phần) | Không đổi | `r1:sparkline` thành công; `r1:reprotect_workbook_newpw` giữ mật khẩu cũ; dán một phần vẫn `Chỉ hoàn tất một phần: 1. Chưa hoàn tất: A1` |

## V2.3 Dò hồi quy (`r2_probe.py`, `qa_round2.rs`, `r2-multi-output.txt`)

| Vùng thử | Kết quả | Bằng chứng |
|---|---|---|
| Vùng mở khoá hoàn toàn trên trang bảo vệ (33 kịch bản, gồm clearFormat, clearFormat không đổi gì, fill, fill series, clear, cut/copy/paste, pasteSpecial formats, replace, sort, merge/unmerge, text to columns, CF, CF hai lần, validation, hyperlink, note, checkbox + đổi trạng thái, table, format as table, AutoSum, flash fill, trim, remove duplicates, format painter, cell style, nhập CSV vào ô mở) | ĐẠT 33/33 | Mọi kịch bản chạy hết, CSV xuất ra đúng giá trị mới (vd. `sort` → `30/20/10`, `fill_series` → `…/40`, nhập CSV → `99;98`) |
| Trang không bảo vệ (40 kịch bản, gồm dạng không đổi gì: CF trùng quy tắc hai lần, number format trùng, sort vùng đã sắp xếp, clear ô trống; nhập CSV có/không `sheet`/trang mới) | ĐẠT 40/40 | Không lệnh nào bị chặn nhầm |
| Nhiều vùng | ĐẠT trong phạm vi kiểm được | `selection.set` chỉ nhận một vùng (`range=A1:A2,C1:C2` → `` `,` cannot appear at position 2 ``), nên không thử được lệnh ribbon trên lựa chọn nhiều vùng qua CLI (6 ca `multi:` của `r2_probe.py` là KHÔNG-KẾT-LUẬN vì lý do này). Qua tham số `range` nhiều vùng: CF và validation trên `C1:C2,A1:A2` (C mở, A khoá) → `failed: Ô đang được bảo vệ…`; cùng lệnh khi cả hai vùng mở khoá → `Đã hoàn tất`; trên trang không bảo vệ → `Đã hoàn tất`. `edit.replace range=` không nhận nhiều vùng |
| Trang khác | ĐẠT 8/8 | Trang 1 bảo vệ: sửa/định dạng/fillDown/clearFormat trên S2 được. S2 bảo vệ: sửa/định dạng/CF/validation/table trên Trang 1 được, sửa S2 bị từ chối. Công thức trên S2 tham chiếu ô khoá Trang 1 được (`20`). Chép từ trang bảo vệ dán sang trang không bảo vệ được. Chép/cắt từ S2 dán vào ô khoá Trang 1 bị từ chối |
| Dán một phần | ĐẠT | Văn bản qua A1 (khoá):B1 (mở) → `partial`, nêu A1. Dán nội bộ cũng `partial`. Toàn ô khoá → `failed`; toàn ô mở → ghi `7;8`. Engine: đúng 1 bước hoàn tác, undo gỡ A2, redo ghi lại A2=8, A1 giữ 10 |
| Undo/redo quanh lệnh bị từ chối | ĐẠT | `r2_undo_redo_around_refusals`: sau ba lệnh bị từ chối (đậm ô khoá, clearFormat vùng hỗn hợp, nhập CSV) số bước hoàn tác không đổi; undo gỡ `A2=5`, redo khôi phục; lệnh bị từ chối giữa undo và redo không xoá ngăn redo; trang vẫn bảo vệ |
| Nhập CSV vào trang mới khi **sổ** đang bảo vệ | **LỖI mới** (QA-PSE-06) | Xem dưới |
| `edit.pasteSpecial` văn bản qua vùng hỗn hợp | Quan sát | `failed` toàn bộ, trong khi `edit.paste` cùng văn bản thì ghi một phần. Spec chỉ nói "dán"; ghi lại để người duyệt quyết định có coi dán đặc biệt là dán không |

### QA-PSE-06 (mới) — Nhập CSV vào tên trang mới tạo được trang khi cấu trúc sổ đang bảo vệ — đề xuất mức **Trung bình**

```
review.protectWorkbook on=true password=x
sheet.add name=Moi                          -> failed (đúng)
file.importCsv path=in.csv sheet=Nhap       -> Đã nhập CSV (UTF-8) gồm 1 dòng, 2 cột
```

Engine: `sheets 1->2 ["Trang 1", "Nhap"]`. Nhập CSV thêm được một trang trong khi `sheet.add` bị
chặn, trái với ý của scenario "adding a sheet is still refused" (requirement bảo vệ sổ). Không rõ
lỗi có từ trước hay không, vì bản dựng vòng 1 đã bị ghi đè và vòng 1 không thử ca này. Agent không
dựng lại bản cũ vì không được tạo thư mục build mới.

## V2.4 Đánh giá: lệnh không đổi gì trên ô khoá vẫn báo thành công

Scenario "Every write path refuses a locked cell" viết: GIVEN A1 = 10, khoá; WHEN *clear formats*
(và các lệnh khác) "targets a range that includes A1"; THEN "the command fails with the protection
reason …, A1 still holds 10 with its old format, and no undo step is added". Với đúng GIVEN đó, A1
mang định dạng mặc định. `home.clearFormat` trả "Đã hoàn tất", nên vế "the command fails" không
đạt theo đúng chữ. Hai vế còn lại (A1 giữ nguyên, không thêm bước hoàn tác) đạt. Proposal cũng nói
lệnh bị từ chối "giống `cell.set` hiện nay", và `cell.set cell=A1 text=10` (cùng giá trị) bị từ chối
(`scripts/noop-cellset_same.txt`). Như vậy các lệnh khác đang xử lý không nhất quán với `cell.set`.

Đề xuất mức **Trung bình**, không phải Cao, không phải Thấp:
- Không phải Cao: không có dữ liệu hay định dạng nào trên ô khoá bị đổi, không thêm bước hoàn tác.
  Yêu cầu chính "No command SHALL write to a locked cell" vẫn được giữ.
- Không phải Thấp: đây là sai lệch theo đúng chữ của một scenario đã duyệt, xảy ra trên đúng GIVEN
  của scenario với một lệnh có tên trong danh sách (*clear formats*). Người dùng thấy "Đã hoàn
  tất" trên ô đang khoá, trái với `cell.set`, nên dễ hiểu nhầm là thao tác có tác dụng.

Hướng xử lý (do người quyết định): sửa để các lệnh này thất bại như `cell.set`, hoặc ghi nhận bằng
văn bản quyết định của người duyệt rằng "không đổi gì thì không coi là ghi". Nếu chọn hướng thứ
hai, cần làm rõ scenario qua một thay đổi spec có duyệt G1, không suy ra ngầm. Lệnh ngoài danh sách
scenario ở dạng không đổi gì giữ mức Thấp.

## V2.5 Kết luận vòng 2

| Requirement | Kết luận của agent QA |
|---|---|
| Every cell write path honours sheet protection | **CHƯA ĐẠT (theo đúng chữ spec)**. Không còn lỗi mức Cao: nhập CSV (QA-PSE-01), CF trùng quy tắc và vùng hỗn hợp (QA-PSE-02 (3), (4)) đã sửa, không thấy hồi quy trên vùng mở khoá, trang không bảo vệ, trang khác, dán một phần, undo/redo. Còn một sai lệch scenario mức Trung bình: lệnh trong danh sách ở dạng không đổi gì vẫn báo thành công (QA-PSE-02 (1), (2), V2.4). Nếu người duyệt chấp nhận cách hiểu "không đổi gì thì không phải ghi" và ghi lại quyết định, requirement này đạt với các đường trong danh sách |
| Workbook protection needs its password to turn off | **ĐẠT** cả ba scenario (không đổi so với vòng 1). Còn chờ người phân loại: QA-PSE-04 (hoàn tác vượt mật khẩu, Trung bình) và QA-PSE-06 mới (nhập CSV tạo trang khi sổ bảo vệ, Trung bình) |

Lỗi còn mở: QA-PSE-02 phần không đổi gì (Trung bình; phần ngoài danh sách Thấp), QA-PSE-03
(Trung bình), QA-PSE-04 (Trung bình), QA-PSE-05 (Thấp), QA-PSE-06 (Trung bình, mới). Không còn lỗi
Chặn/Cao.

Nhắc lại: đây là kết quả kiểm thử của agent, không phải nghiệm thu của con người.

## V2.6 Tệp bằng chứng vòng 2 (`evidence/qa/`)

- `r2_probe.py`, `r2_probe-output.txt`: 118 ca hồi quy qua CLI
- `r2-multi-output.txt`, `scripts/multi-*.txt`: vùng nhiều phần qua tham số `range`
- `scripts/noop-cellset_same.txt`: `cell.set` cùng giá trị trên ô khoá (đối chứng cho V2.4)
- `r2-cli_probe-output.txt`, `r2-wb_probe-output.txt`, `r2-edge-cases-output.txt`,
  `r2-noop-cases-output.txt`, `r2-cf-cases-output.txt`, `r2-repro-output.txt`: chạy lại các bộ dò và
  kịch bản vòng 1 trên bản 09036c7
- `rust-harness/tests/qa_round2.rs`, `r2-rust-harness-qa_round2-output.txt`,
  `r2-rust-harness-qa_extra-output.txt`: crate thử nghiệm ngoài kho (vòng 2 và chạy lại vòng 1)
- `r2-engine-suite-summary.txt`: tóm tắt `cargo test -p vietcell-engine` vòng 2
