# VietCell – Báo cáo kiểm thử hộp đen: Chỉnh sửa, Định dạng, Cấu trúc & Rà soát

- Bản dựng: `scratchpad\bin\vietcell-cli.exe` (commit a4e1566), chạy headless qua `vietcell-cli script --json`.
- Ngày: 2026-12-21. Locale mặc định vi-VN.
- Đầu vào: chỉ spec (`openspec/specs/engine/*`, `model/*` trừ chart/visual, `localization/text-services`, `analysis/data-tools`, `ui/grid-view`) và tài liệu người dùng (`docs/huong-dan-su-dung/README.md`, `editing-tools.md`, `axis-formatting.md`, `keyboard-shortcuts.md`, `commands.md`, `history.md`). Không đọc mã nguồn hay test.
- Công cụ, trong thư mục `qa-editing\`:
  - `vc.sh`: chạy một script.
  - `ur.sh` + `canon.py`: chụp trạng thái XLSX theo quy trình A (trước) → B (sau lệnh) → C (hoàn tác) → D (làm lại), rồi so sánh B≠A, C==A, D==B. So sánh dùng XML trang tính đã chuẩn hoá và kiểu ô đã phân giải.
  - `insp.py`: xem nội dung XLSX.
- Mọi script tái hiện nằm ở `qa-editing\t\repro-EDIT-NN.txt`. Mỗi lỗi đều được chạy lại 2 lần trong 2 phiên mới và cho kết quả giống nhau.
- Kết quả từng lệnh nằm trong `t\*.txt.out`. Tệp sinh ra nằm trong `work\`.

## 1. Bảng kịch bản

| ID | Lệnh | Tham chiếu spec | Kết quả |
|---|---|---|---|
| S01 | cell.set: số `8,75`, `1.250.000`, ngày `21/12/2026`, TRUE, `50%`, công thức `;` | cell-storage, guide §4 | PASS |
| S02 | cell.set `00123` khi chưa định dạng → số 123 (đúng tài liệu); sau `home.numberFormat code=@` hoặc nhập `'00123` thì giữ nguyên `00123` | guide §4/§13 | PASS |
| S03 | cell.set giờ `12:30` / định dạng `hh:mm` | cell-storage, grid-view hiển thị | FAIL (EDIT-02) |
| S04 | cell.set ô XFD1048576, rồi lưu | cell-storage "One cell at the far corner" | FAIL (EDIT-01) |
| S05 | insert.checkbox / cell.toggleCheckbox, cả hoàn tác/làm lại và lưu/mở lại; toggle ô không phải hộp kiểm bị từ chối bằng tiếng Việt | annotations/guide | PASS |
| S06 | insert.checkbox trên ô có số | styles | FAIL (EDIT-14) |
| S07 | Chuẩn hoá NFC khi nhập (dạng tổ hợp so với dạng dựng sẵn) | text-services "normalized on entry" | FAIL (EDIT-03) |
| S08 | edit.findAll/find: tìm không phân biệt dấu khi bật, tìm trong công thức, tìm chữ hoa NGUYỄN | editing-operations find | PASS |
| S09 | edit.findAll/replace với giá trị mặc định | text-services "Diacritic-insensitive matching is opt-in" | FAIL (EDIT-04) |
| S10 | edit.replace với ignoreAccents=false; hoàn tác cả lượt thay thế bằng 1 bước; không khớp → từ chối bằng tiếng Việt; ô công thức → kết quả partial | editing-operations replace | PASS |
| S11 | edit.goTo (ô, ô biên, tên/địa chỉ sai bị từ chối bằng tiếng Việt) | grid-view | PASS |
| S12 | edit.goToSpecial blanks/constants/formulas/errors/notes/lastCell/currentRegion | — | PASS |
| S13 | edit.copy + edit.paste (useInternal và mặc định) trong cùng phiên; tham chiếu tương đối/tuyệt đối | editing-operations "Paste adjusts relative references", "Clipboard is addressable headless" | PASS |
| S14 | pasteSpecial values / transpose / add / multiply / divide / skipBlanks / formats / numberFormats / formulas / columnWidths / link / allExceptBorders + hoàn tác/làm lại | "Paste special selects what is pasted" | PASS |
| S15 | pasteSpecial what=validation | như trên | GAP (validation không thấy được sau khi lưu, xem EDIT-05) |
| S16 | Dán nguồn 3×1 vào vùng chọn 2×1 | "Mismatched shape is refused" | FAIL (EDIT-09) |
| S17 | Dán tạo ra #REF! | "Off-grid reference becomes an error … warns" | FAIL (EDIT-10) |
| S18 | edit.cut rồi paste | "Cut source survives", "Cut moves references" | FAIL (EDIT-07) |
| S19 | Sao chép ô có ghi chú hoặc bình luận | "Copy preserves annotations" | FAIL (EDIT-11) |
| S20 | Dán vào ô có ràng buộc chặn | cf-validation "Paste is validated" | FAIL (EDIT-06) |
| S21 | edit.fill 4 hướng: dãy số 2,4 → 6,8,10; tháng (theo lịch); thứ, tháng chữ, Quý I…IV, T2…CN; công thức; formats=false giữ định dạng đích; home.fillDown/fillRight + hoàn tác/làm lại | "Fill extends …" | PASS |
| S22 | edit.fill vào vùng có ràng buộc | cf-validation "every path" | FAIL (EDIT-06) |
| S23 | edit.flashFill / data.flashFill: tách tên tiếng Việt theo ký tự; không suy ra được mẫu → từ chối | data-tools Pattern fill | PASS |
| S24 | flashFill báo dòng đã điền / chưa điền | data-tools "Rows that do not match … reported" | FAIL (EDIT-12) |
| S25 | home.clear (giữ định dạng), home.clearFormat + hoàn tác/làm lại | cell-storage | PASS |
| S26 | 32 lệnh định dạng (font, cỡ, B/I/U/gạch đôi/gạch ngang, màu, viền, 6 kiểu căn lề, xuống dòng, thụt lề, xoay chữ, thu nhỏ vừa ô, gộp 3 kiểu, tiền tệ, %, số thập phân, mã định dạng, kiểu ô, AutoSum) + hoàn tác/làm lại | styles "Format operations are commands and are undoable" | PASS |
| S27 | Lưu → mở lại → lưu lại sau khi áp định dạng, gộp ô, cỡ hàng/cột, ẩn, màu thẻ | styles / workbook-structure | PASS (giống hệt) |
| S28 | home.mergeCells khi nhiều ô có dữ liệu | registry "warnings when data not preserved" | FAIL (EDIT-17) |
| S29 | edit.formatPainter, home.unmergeCells + hoàn tác/làm lại | styles | PASS |
| S30 | Kiểu ô có tên (newCellStyle/cellStyle) | styles "Named cell styles apply and track" | FAIL (EDIT-18) |
| S31 | Định dạng cả cột B:B | styles "whole row or column … default" | FAIL (EDIT-34) |
| S32 | home.conditionalFormat với 15 loại (so sánh, thanh dữ liệu, thang màu, bộ biểu tượng, chứa chữ, công thức, top, trùng, trên trung bình, ô trống…); lưu vào XLSX; manageRules move/moveUp/edit/delete; clearRules; hoàn tác/làm lại; chèn hàng mở rộng vùng quy tắc | cf-validation | PASS |
| S33 | Danh sách quy tắc định dạng có điều kiện | "Listing rules from automation" | FAIL (EDIT-19) |
| S34 | data.validation: chặn / warning / info / độ dài / danh sách chữ hoặc vùng tiếng Việt; thông báo tiếng Việt; hoàn tác | cf-validation | PASS |
| S35 | data.validation qua lưu → mở lại | cf-validation / không mất dữ liệu | FAIL (EDIT-05) |
| S36 | Vùng ràng buộc dịch chuyển khi chèn hàng | editing-operations "Structural insert … move validation ranges" | FAIL (EDIT-20) |
| S37 | Liệt kê ô vi phạm ràng buộc có sẵn | cf-validation "Invalid existing data is findable" | GAP (không có lệnh nào) |
| S38 | row/column insert/delete/format/ẩn/autofit + hoàn tác/làm lại; công thức điều chỉnh, #REF! khi xoá hàng được tham chiếu; giới hạn số hàng/cột báo bằng tiếng Việt | editing-operations / workbook-structure | PASS |
| S39 | Chèn hàng/cột khi hàng/cột cuối lưới có dữ liệu | editing-operations | FAIL (EDIT-21) |
| S40 | sheet.add/rename/copy/move/delete/visibility/tabColour + hoàn tác/làm lại; tên tiếng Việt dài 31 ký tự; trùng tên khác hoa thường, ký tự cấm, rỗng, 32 ký tự, dấu nháy đầu tên đều bị từ chối bằng tiếng Việt; copy mang theo độ rộng cột; không cho ẩn hết | workbook-structure | PASS |
| S41 | Trang ẩn ở vị trí đầu, lưu XLSX | "three visibility states" | FAIL (EDIT-22) |
| S42 | insert.table với tiêu đề tiếng Việt; tham chiếu có cấu trúc `BangHang[Số lượng]`; hàng tổng; table.style/banded/first/last/headerRow/rename (công thức cập nhật theo)/resize/convertToRange + hoàn tác/làm lại; formatAsTable; bảng chồng nhau bị từ chối | defined-names-and-tables | PASS |
| S43 | Tiêu đề trùng được đổi tên nhưng không có báo cáo | "Duplicate headers … result reports" | FAIL (EDIT-23) |
| S44 | Gõ ngay dưới bảng | "Typing below extends the table" | FAIL (EDIT-24) |
| S45 | convertToRange báo số công thức đã viết lại | data-tools | FAIL (EDIT-25) |
| S46 | Xoá hết hàng dữ liệu của bảng | "Deleting the last data row keeps the table" | FAIL (EDIT-26) |
| S47 | insert.note/removeNote; review.newComment/reply/resolve/delete/next/convertToComments + hoàn tác/làm lại; luồng bình luận còn nguyên sau lưu → mở lại; sắp xếp mang theo ghi chú và bình luận | annotations | PASS |
| S48 | insert.hyperlink/removeHyperlink, insert.symbol (°, ², ₫; ký hiệu rỗng bị từ chối), insert.equation + hoàn tác/làm lại | — | PASS |
| S49 | Bảo vệ trang: cell.set vào ô khoá bị từ chối, ô mở khoá sửa được; sai mật khẩu bị từ chối; vẫn còn hiệu lực sau lưu → mở lại; allowEditRanges thêm/liệt kê/mở khoá/sửa và còn sau lưu → mở lại | workbook-structure "Protection" | PASS |
| S50 | Bảo vệ trang với các đường ghi khác (dán, điền, thay thế, xoá, cắt, sắp xếp, gộp, định dạng…) | "Automation is subject to protection" | FAIL (EDIT-13) |
| S51 | Bảo vệ sổ tính: chặn add/rename/delete/copy/move/hide | workbook-structure | PASS |
| S52 | Bỏ bảo vệ sổ tính khi sai mật khẩu | workbook-structure | FAIL (EDIT-15) |
| S53 | Bảo vệ sổ tính qua lưu → mở lại | workbook-structure | FAIL (EDIT-16) |
| S54 | review.spelling với tên riêng và từ tiếng Việt thông dụng | guide §5.8 "không báo sai tên riêng tiếng Việt" | FAIL (EDIT-27) |
| S55 | review.addToDictionary, review.changeSpelling | — | PASS |
| S56 | review.workbookStatistics, review.checkAccessibility | — | PASS |
| S57 | review.translate | registry "Unsupported … refusal" | FAIL (EDIT-28) |
| S58 | history.undo khi lịch sử rỗng (failed, đúng tài liệu); groupBegin/End gộp thành 1 bước; không hoàn tác được khi nhóm đang mở; groupRollback; thay đổi mới xoá redo | session-and-history | PASS |
| S59 | data.sort theo thứ tự tiếng Việt: An < Ánh < Ăn < Ân < Ba < Bà < Bả < Bã < Bá < Bạ < Bình < Dũng < Đức < Oanh < Ôn < Ơn < Uyên < Ưu; báo locale vi-VN; nhiều khoá; giữ nguyên hàng; expand=no có cảnh báo; thiếu expand thì hỏi; hoàn tác | text-services / editing-operations sort | PASS |
| S60 | data.filter/filterBy (giá trị, toán tử), xoá điều kiện từng cột, reapply, clearFilter, filterView lưu/liệt kê, advancedFilter tại chỗ/sao chép/unique | editing-operations filter | PASS |
| S61 | Bộ lọc qua lưu → mở lại | "Filter hides rather than deletes" | FAIL (EDIT-29) |
| S62 | Lệnh lọc trên trang không có bộ lọc | registry "SHALL NOT silently do nothing" | FAIL (EDIT-30) |
| S63 | view.* (freeze, split, zoom, gridlines, headings, sheetView, customViews); zoom ngoài 10–400% bị từ chối | workbook-structure panes / grid-view | PASS trong phiên; sheetView và customViews có được lưu |
| S64 | freeze/split/zoom/gridlines qua lưu | workbook-structure "stored per sheet" | FAIL (EDIT-31) |
| S65 | Lệnh chỉ đổi cách hiển thị không được tạo bước hoàn tác | registry "A view-only command adds no undo step" | FAIL (EDIT-32) |
| S66 | Chọn nhiều vùng rời nhau | session-and-history "Multiple areas are selectable" | FAIL (EDIT-35) |
| S67 | Thông báo lỗi bằng tiếng Việt | registry "Warnings are translated" | FAIL (EDIT-33) |
| S68 | Dán văn bản TSV một dòng (giữ số 0 đầu, giữ ô trống) | guide §9.2 | PASS |

Tổng: 68 kịch bản, 31 PASS, 35 FAIL, 2 GAP. Hai GAP là S15 (không kiểm chứng được paste validation) và S37 (không có lệnh liệt kê dữ liệu sai ràng buộc). Có 34 lỗi; S20 và S22 cùng gắn với EDIT-06.

## 2. Lỗi

Mã EDIT-08 đã rút lại (xem mục 3), nên không dùng. Mọi lỗi dưới đây đều đã tái hiện 2 lần.

### EDIT-13 — Mức Chặn — Bảo vệ trang tính không chặn phần lớn thao tác ghi vào ô bị khoá
- Spec: model/workbook-structure, Requirement "Protection restricts edits…", scenario "Locked cell refuses an edit" và "Automation is subject to protection". Liên quan editing-operations scenario "Partial paste over protected cells".
- Tái hiện: `t/repro-EDIT-13.txt`
  ```
  cell.set cell=A1 text=10 / cell.set cell=A2 text=20 / cell.set cell=B1 text=khoá
  review.protectSheet password=abc
  edit.paste text=777 → done
  edit.replace query=khoá replacement=mở ignoreAccents=false → "1"
  selection A1:A2; home.fillDown → done
  home.bold → done
  B1; home.clear → done
  ```
- Mong đợi: mọi lệnh thất bại với thông báo về bảo vệ (giống `cell.set`, vốn báo "Ô đang được bảo vệ…").
- Thực tế: CSV ra `"777"`, `"777"`, B1 trống.
- Cũng không bị chặn với mặc định của protectSheet: edit.fill, edit.cut (xoá ô khoá), insert.checkbox (ghi đè giá trị), data.sort expand=yes, home.mergeCells (mất giá trị A2), data.textToColumns, home.clearFormat, insert.hyperlink, insert.note, data.validation, home.conditionalFormat, insert.table, row.format, column.format, data.filter.
- Đã chặn đúng: cell.set, row/column insert/delete, review.newComment, review.lockCell.

### EDIT-01 — Mức Cao — Không lưu được trang thưa có ô ở góc lưới; thông báo lẫn tiếng Anh
- Spec: model/cell-storage, scenario "One cell at the far corner" (lưu trữ thưa).
- Tái hiện: `t/repro-EDIT-01.txt`: `cell.set A1 a` → `cell.set XFD1048576 b` → `file.saveAs path=corner.xlsx`.
- Thực tế: `failed "Tệp vượt quá giới hạn hỗ trợ: 2000000 cells in dense import rectangle"`.
- Chỉ A1 và CV20001 cũng thất bại. Chỉ riêng XFD1048576 thì lưu được.

### EDIT-02 — Mức Cao — Giờ không có ngày hiển thị trống
- Spec: grid-view "Rendering reads display values", cell-storage.
- Tái hiện: `t/repro-EDIT-02.txt`: `cell.set A1 12:30`; `A2 12:30:15`; `file.exportCsv`.
- Thực tế: hai ô ra `""` (định dạng lưu là `hh:mm:ss`, giá trị 0,52). Giá trị 0,5 với `hh:mm` cũng trống; với `[h]:mm` thì ra `12:00`.

### EDIT-03 — Mức Cao — Văn bản không được chuẩn hoá Unicode khi nhập
- Spec: localization/text-services, "Text is normalized on entry".
- Tái hiện: `t/repro-EDIT-03.txt`: A1 = "Nguyễn Thị Ánh" dạng dựng sẵn (NFC), A2 = cùng chữ ở dạng tổ hợp (NFD); `=EXACT(A1;A2)`; `=LEN(A2)`.
- Thực tế: EXACT ra `FALSE`, LEN ra `18` (dạng NFC là 14). sharedStrings lưu nguyên dạng NFD.

### EDIT-04 — Mức Cao — Tìm và thay thế mặc định bỏ qua dấu, làm hỏng từ khác nghĩa
- Spec: text-services, "Diacritic-insensitive matching is opt-in" và scenario "Default matching distinguishes words".
- Tái hiện: `t/repro-EDIT-04.txt`: A1 Má, A2 Mà, A3 Ma; `edit.replace query=Ma replacement=Bo`.
- Thực tế: kết quả `"3"`, cả 3 ô thành `Bo`. Kết quả báo mặc định `ignoreAccents = true` (cả với `edit.findAll`).

### EDIT-05 — Mức Cao — Ràng buộc dữ liệu mất khi lưu XLSX
- Spec: model/conditional-formatting-and-validation, "Validation rules restrict what a cell accepts". Không được mất dữ liệu khi lưu.
- Tái hiện: chạy `t/repro-EDIT-05.txt` (danh sách "Đạt,Chưa đạt" ở A1:A3, số nguyên 0–10 ở B1:B3, saveAs), sau đó chạy `t/repro-EDIT-05b.txt` trong phiên mới (open, `cell.set B1 50`, `cell.set A1 Sai`).
- Thực tế: saveAs báo `done` trơn, không có `<dataValidations>` hay siêu dữ liệu ẩn nào. Sau khi mở lại, `50` và `Sai` được nhận.

### EDIT-06 — Mức Cao — Dán giá trị và điền bỏ qua ràng buộc chặn
- Spec: cf-validation, "Validation applies to every path", scenario "Paste is validated".
- Tái hiện:
  - `t/repro-EDIT-06.txt`: ràng buộc A1:A3 số nguyên 0..10; sao chép C1 (giá trị 50); `pasteSpecial what=values` vào A1.
  - `t/repro-EDIT-06b.txt`: `edit.fill direction=down range=A1:A3 formats=false`.
- Thực tế: lệnh báo `done`, ô nhận giá trị 50.

### EDIT-07 — Mức Cao — Cắt xoá nguồn ngay lập tức và không chuyển tham chiếu
- Spec: editing-operations, "Cut source survives until paste" và "Cut moves references".
- Tái hiện: `t/repro-EDIT-07.txt`: A1 = 5, C1 = `=A1*10`; cắt A1; xuất CSV; dán vào E5; lưu.
- Thực tế: ngay sau khi cắt, A1 đã trống và C1 = 0. Sau khi dán, C1 vẫn là `A1*10` (ra 0). Ghi chú cũng không đi theo ô.

### EDIT-21 — Mức Cao — Chèn hàng/cột đẩy dữ liệu ra ngoài lưới mà không báo
- Spec: editing-operations, "Structural insert and delete shift and adjust"; registry "Results report warnings".
- Tái hiện: `t/repro-EDIT-21.txt`: A1048576 = "cuối", XFD1 = "phải"; `row.insert at=5`; `column.insert at=B`; `edit.findAll cuối`.
- Thực tế: lệnh chèn báo `"Đã chèn 1 hàng"`; findAll báo `failed "Không có ô nào khớp cuối"`, tức dữ liệu đã mất.

### EDIT-27 — Mức Cao — Kiểm tra chính tả báo sai tên và từ tiếng Việt
- Tham chiếu: hướng dẫn §5.8 "không báo sai tên riêng tiếng Việt".
- Tái hiện: `t/repro-EDIT-27.txt`: "Nguyễn Thị Minh Khai", "Hôm nay trời đẹp"; `review.spelling`.
- Thực tế: `"Lỗi chính tả (4): A1: Minh (Mind, Sinh); A2: nay (any, day…); A2: trời (thời); A2: đẹp"`.

### EDIT-15 — Mức Cao — Bỏ bảo vệ sổ tính mà không cần đúng mật khẩu
- Spec: workbook-structure, Protection.
- Tái hiện: `t/repro-EDIT-15.txt`: `protectWorkbook on=true password=xyz` → `protectWorkbook on=false password=sai` → `sheet.add`.
- Thực tế: cả hai lệnh sau đều `done` (bỏ trống mật khẩu cũng vậy).

### EDIT-09 — Mức Trung bình — Dán sai kích thước vẫn ghi
- Spec: editing-operations, "Mismatched shape is refused".
- Tái hiện: `t/repro-EDIT-09.txt`: sao chép A1:A3, dán vào vùng chọn C1:C2.
- Thực tế: `done`, ghi cả C1:C3.
- Thêm: dán nguồn 2×1 vào C1:D4 chỉ ghi C1:C2, không lặp lại để phủ vùng.

### EDIT-10 — Mức Trung bình — Dán tạo #REF! mà không cảnh báo
- Spec: editing-operations, "Off-grid reference becomes an error … the paste result warns".
- Tái hiện: `t/repro-EDIT-10.txt`: A2 = `=A1+1`, sao chép sang C1.
- Thực tế: C1 = `#REF!+1`, kết quả `done` với `warnings []`.

### EDIT-11 — Mức Trung bình — Sao chép/dán không mang theo ghi chú và bình luận
- Spec: editing-operations, "Copy preserves annotations".
- Tái hiện: `t/repro-EDIT-11.txt`.
- Thực tế: sau khi dán vào C3, `review.nextComment` chỉ tìm thấy `Trang 1!A1`; khi lưu, ghi chú chỉ ở A1.

### EDIT-12 — Mức Trung bình — Điền nhanh không báo số dòng đã/không điền
- Spec: data-tools, "Pattern fill … reports which rows it filled and which it could not".
- Tái hiện: `t/repro-EDIT-12.txt`.
- Thực tế: dòng "Lê Đức" bị để trống nhưng kết quả chỉ `done "Đã hoàn tất"`, không có số đếm hay tên dòng.

### EDIT-14 — Mức Trung bình — Ô chọn trên ô có số hiển thị "c0eckbox"
- Tái hiện: `t/repro-EDIT-14.txt`: A1 = 10; `insert.checkbox` cho A1:A3.
- Thực tế: CSV ra `"c0eckbox"`. Mã định dạng `checkbox` được hiểu như định dạng số, và XLSX lưu `numFmt formatCode="checkbox"`.

### EDIT-16 — Mức Trung bình — Bảo vệ sổ tính không được lưu
- Spec: workbook-structure, Protection.
- Tái hiện: chạy `t/repro-EDIT-16.txt`, rồi `t/repro-EDIT-16b.txt` trong phiên mới.
- Thực tế: workbook.xml không có `workbookProtection`; sau khi mở lại, `sheet.add` thành công.

### EDIT-17 — Mức Trung bình — Gộp ô âm thầm xoá dữ liệu
- Spec: registry, "Results report warnings" (lệnh hoàn tất nhưng không giữ được một phần đầu vào).
- Tái hiện: `t/repro-EDIT-17.txt`: A1 a, B1 b, A2 c; `home.mergeCells` cho A1:B2.
- Thực tế: `done`, không có cảnh báo; b và c mất, bỏ gộp cũng không khôi phục.

### EDIT-18 — Mức Trung bình — Kiểu ô tự đặt không được lưu và không cập nhật ô đang dùng
- Spec: styles, "Named cell styles apply and track".
- Tái hiện: chạy `t/repro-EDIT-18.txt`, rồi `18b` trong phiên mới.
- Thực tế: sau khi mở lại, `home.cellStyle name="Kiểu Việt"` báo `"Không tìm thấy kiểu ô"`; XLSX chỉ có cellStyle `Normal`. Định nghĩa lại kiểu cùng tên không cập nhật các ô đang dùng kiểu đó.
- Thêm: tên kiểu dựng sẵn chỉ nhận tiếng Anh (Good/Bad…); "Tốt" và "Tiêu đề" bị báo không tìm thấy.

### EDIT-20 — Mức Trung bình — Vùng ràng buộc không dịch khi chèn hàng
- Spec: editing-operations, "Structural insert … move … validation ranges".
- Tái hiện: `t/repro-EDIT-20.txt`: ràng buộc A3:A5; `row.insert at=1`; `cell.set A3 50`.
- Thực tế: thất bại với "Giá trị không nằm trong danh sách…". (Quy tắc định dạng có điều kiện thì dịch đúng.)

### EDIT-22 — Mức Trung bình — Trang ẩn ở vị trí đầu bị lưu thành trang hiện
- Spec: workbook-structure, "three visibility states".
- Tái hiện: `t/repro-EDIT-22.txt`: thêm trang Hai, chuyển về vị trí 1, ẩn, saveAs.
- Thực tế: `<sheet name="Hai" sheetId="1">` không có `state`. Nếu trang ẩn ở vị trí 2 thì lưu đúng.

### EDIT-24 — Mức Trung bình — Gõ ngay dưới bảng không mở rộng bảng
- Spec: defined-names-and-tables, "Typing below extends the table".
- Tái hiện: `t/repro-EDIT-24.txt`.
- Thực tế: phạm vi bảng vẫn là A1:B3; `SUM(BangHang[Số lượng])` vẫn ra 8, mong đợi 15.

### EDIT-26 — Mức Trung bình — Xoá hết hàng dữ liệu làm hỏng bảng
- Spec: tables, "Deleting the last data row keeps the table" (bảng còn lại với vùng dữ liệu trống).
- Tái hiện: `t/repro-EDIT-26.txt`.
- Thực tế: bảng thu lại còn A1:B1 và công thức `SUM(BangHang[…])` ra `#REF!`.

### EDIT-28 — Mức Trung bình — Lệnh Dịch trả nguyên văn mà vẫn báo thành công
- Spec: registry, "Unsupported feature is requested → refusal".
- Tái hiện: `t/repro-EDIT-28.txt`.
- Thực tế: `review.translate text="Xin chào" from=vi to=en` trả `done-with-text "Xin chào"`; `to=xx` cũng được nhận. Với range + destination, lệnh chép nguyên văn sang ô đích.

### EDIT-29 — Mức Trung bình — Bộ lọc không được lưu nhưng hàng vẫn bị ẩn
- Spec: editing-operations, "Filter hides rather than deletes".
- Tái hiện: chạy `t/repro-EDIT-29.txt`, rồi `29b`.
- Thực tế: XLSX không có `<autoFilter>`, chỉ có các hàng mang `hidden=1`. Sau khi mở lại, `data.clearFilter` báo `done` nhưng hàng 3 vẫn ẩn.

### EDIT-31 — Mức Trung bình — Cố định khung, chia khung, thu phóng, đường lưới mất khi lưu
- Spec: workbook-structure, "frozen and split state SHALL be stored per sheet".
- Tái hiện: `t/repro-EDIT-31.txt`.
- Thực tế: `<sheetView tabSelected="1" workbookViewId="0"/>` không có pane, zoomScale hay showGridLines. Trong khi đó chế độ xem (sheetView mode) và customViews vẫn được lưu.

### EDIT-34 — Mức Trung bình — Định dạng cả cột bị từ chối
- Spec: styles, "Applying a format to a whole row or column is stored as a default".
- Tái hiện: `t/repro-EDIT-34.txt`: chọn `range=B:B`, `home.bold`.
- Thực tế: `failed "Hãy chọn tối đa 100000 ô cho thao tác này"`. Định dạng cả hàng thì được.

### EDIT-35 — Mức Trung bình — Không chọn được nhiều vùng rời nhau khi chạy headless
- Spec: session-and-history, "Multiple areas are selectable"; grid-view.
- Tái hiện: `t/repro-EDIT-33.txt`: `selection.set range="A1:A2,C1:C2"`.
- Thực tế: bị từ chối; dùng `;` hoặc dấu cách cũng bị từ chối.

### EDIT-33 — Mức Thấp — Thông báo lỗi tiếng Anh chưa dịch
- Spec: registry, "Warnings are translated".
- Tái hiện: `t/repro-EDIT-33.txt`, `t/repro-EDIT-33b.txt`.
- Thực tế:
  - `"Không thực hiện được: \`,\` cannot appear at position 2 of an address"`
  - `"row 0 is outside the grid; the last row is 1048576"`
  - Ở stderr: `"cell cần địa chỉ ô: that column is outside the grid; valid values are 1 to 16384"`
  - Thêm `"cells in dense import rectangle"` (EDIT-01) và `"exported delimited fields"` (xuất CSV khi có ô XFD1048576).

### EDIT-19 — Mức Thấp — Danh sách quy tắc định dạng có điều kiện thiếu thông tin
- Spec: cf-validation, "Listing SHALL report each rule's kind, ranges, priority, stop-if-true flag and formatting".
- Tái hiện: `t/repro-EDIT-19.txt`.
- Thực tế: chỉ có `"0: comparison (A1:A3)"`.

### EDIT-23 — Mức Thấp — Đổi tên tiêu đề trùng mà không báo
- Spec: tables, "Duplicate headers are disambiguated … result reports which labels were changed".
- Tái hiện: `t/repro-EDIT-23.txt`.
- Thực tế: tiêu đề thành `"Số lượng2"`, kết quả `done` trơn.

### EDIT-25 — Mức Thấp — Chuyển bảng về vùng thường không báo số công thức đã viết lại
- Spec: data-tools, "Structured references are rewritten … result reports how many".
- Tái hiện: `t/repro-EDIT-25.txt`.
- Thực tế: công thức đã đổi thành `SUM($B$2:$B$3)` nhưng kết quả `done` trơn.

### EDIT-30 — Mức Thấp — Lệnh lọc âm thầm không làm gì
- Spec: registry, "SHALL NOT silently do nothing" và "Disabled command executed anyway".
- Tái hiện: `t/repro-EDIT-30.txt`, `30b`.
- Thực tế: `data.filterBy`, `data.advancedFilter` (không có tham số), `data.reapply`, `data.clearFilter` trên trang không có bộ lọc đều báo `done`.

### EDIT-32 — Mức Thấp — Thu phóng và đường lưới tạo bước hoàn tác
- Spec: registry, "A view-only command adds no undo step".
- Tái hiện: `t/repro-EDIT-32.txt`: `cell.set`; `view.zoom 150`; `undo`.
- Thực tế: ô vẫn giữ giá trị "x", tức lần hoàn tác đã dùng để hoàn tác thu phóng. `view.gridlines` cũng vậy.

## 3. GAP, NOT RUN và ghi nhận

- **EDIT-08 đã rút lại.** Luồng bình luận được lưu và mở lại đúng trong VietCell qua tên ẩn `_vc_threads`. Tuy vậy, nó không được ghi thành phần comments chuẩn, nên Excel sẽ không thấy (vấn đề tương thích).
- **Tương thích Excel (ngoài phạm vi spec của tôi, chuyển cho người kiểm thử định dạng tệp):** những phần sau chỉ lưu dưới dạng JSON trong tên ẩn ở workbook.xml, không có phần OOXML chuẩn:
  - bảng (không có `xl/tables`);
  - định dạng có điều kiện (có ghi cả cfRule chuẩn lẫn JSON);
  - mật khẩu trang và vùng được phép sửa (`sheetProtection` không có mật khẩu → Excel có thể bỏ bảo vệ mà không cần mật khẩu).
- **GAP:**
  - Không có lệnh liệt kê hoặc khoanh dữ liệu sai ràng buộc (cf-validation "Invalid existing data is findable").
  - Không có lệnh liệt kê chú thích kèm nội dung (annotations "Listing"); chỉ có nextComment.
  - Không có lệnh báo cáo tiêu chí lọc đang áp dụng và số hàng bị ẩn.
  - Không có lệnh giải thích ô lấy định dạng từ cấp nào (precedence).
  - Không có xoá tất cả (clear-all); `home.clear` chỉ xoá nội dung.
  - `list --json` không liệt kê giá trị hợp lệ của tham số kiểu choice, và thông báo khi chọn sai cũng không gợi ý.
  - Script CLI không gửi được xuống dòng hay tab dạng escape (không thể dán TSV nhiều dòng).
- **NOT RUN:**
  - Bảng tạm của hệ điều hành và dán từ ứng dụng ngoài (chỉ kiểm bảng tạm nội bộ và `text=`).
  - Các scenario thuần giao diện: chỉ báo ghi chú có hình dạng, thông điệp "bảo vệ không phải bảo mật", danh sách hiện trang ẩn, cố định khung khi cuộn, autofit theo dấu thanh khi vẽ, tiêu chí hiệu năng và bộ nhớ.
  - Khôi phục sau panic: không gây ra được panic nào.
- **Ghi nhận khác (không xếp là lỗi):**
  - Lệnh không làm thay đổi gì (alignBottom khi đã căn dưới, decreaseIndent khi thụt lề 0) không tạo bước hoàn tác, nên Ctrl+Z sẽ hoàn tác lệnh trước đó.
  - Điền một ngày đơn lẻ thì chép nguyên ngày; "Mục 1" và "Quý 1" không tăng số (chỉ dãy Quý I…IV mới tăng).
  - Dán chuyển vị công thức dịch tham chiếu theo độ lệch, không chuyển vị tham chiếu.
  - Ràng buộc danh sách phân biệt chữ hoa thường ("đạt" bị từ chối).
  - Thông báo vi phạm ràng buộc không nêu tên quy tắc hay ô (spec "naming the rule and the cell").
  - Tên bảng không hợp lệ chỉ báo "Tên bảng không hợp lệ." mà không giải thích xung đột với địa chỉ ô.
  - `allowEditRanges action=delete title=x` khi chưa có vùng nào báo "Hãy chỉ định tiêu đề", dễ gây hiểu nhầm.
  - Lệnh `protectSheet` chỉ trả "Đã hoàn tất", không có thông điệp "bảo vệ không phải bảo mật"; scenario này thuộc giao diện nên chưa kiểm.
- **Ghi ra ngoài thư mục QA** (trước khi cô lập LOCALAPPDATA/APPDATA, khoảng 12:00–12:55 giờ máy ngày 2026-12-21):
  - Mọi lệnh CLI đều chạy với LOCALAPPDATA/APPDATA thật. Không chạy `history.versionSave` hay các lệnh recovery.
  - Lệnh có thể đã ghi ra ngoài: `review.addToDictionary word=trơif` (khoảng 12:30, `t/sp.txt`), có thể ghi vào từ điển người dùng. Đã tìm trong `%APPDATA%\VietCell` và `%LOCALAPPDATA%\VietCell` nhưng không thấy tệp chứa "trơif".
  - Có thể có thêm cài đặt hoặc bộ nhớ đệm do các lệnh khác ghi.
  - Các thư mục `%LOCALAPPDATA%\VietCell\versions\18f32…` mới xuất hiện nhiều khả năng do người kiểm thử khác tạo, vì tôi không chạy `history.versionSave`.
  - Không xoá gì ở ngoài thư mục QA.
