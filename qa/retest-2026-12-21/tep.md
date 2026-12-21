# Báo cáo kiểm thử hộp đen — Mảng TỆP (FILES)

- Bản dựng: `scratchpad\bin\vietcell-cli.exe` (commit a4e1566, mã main hiện tại)
- Ngày chạy: 2026-12-21, Windows 11, Git Bash, chế độ `script --json`
- Đầu vào: chỉ dùng spec `openspec/specs/io/*`, `engine/session-and-history`, `localization/locale-data`
  và tài liệu `docs/huong-dan-su-dung/README.md`, `file-formats.md`, `file-io.md`, `pdf-export.md`,
  `printing.md`. Không đọc mã nguồn, test hay qa/.
- Thư mục làm việc: `qa-files\work\`. Kịch bản: `qa-files\scripts\*.vcs`. Bằng chứng JSON:
  `qa-files\evidence\`. Bộ sinh tệp: `qa-files\gen\` (XLS/CFB, ODS, XLSX Strict, XLSX độc hại, đọc PDF).
- Cách lặp lại một kịch bản: `qa-files\vc.sh < scripts\<ID>.vcs`. `vc.sh` đặt `VIETCELL_RECOVERY_DIR` và
  (sau sự cố ở mục 4) `LOCALAPPDATA` vào `qa-files\`, cd vào `work\`, timeout 60 s.
- Cú pháp kịch bản: giá trị có dấu `"` bên trong viết là `\"`. Gặp lệnh lỗi đầu tiên thì kịch bản dừng,
  nên mỗi kịch bản âm chạy riêng.
- Không có lệnh nào bị treo hay vượt 60 s. Không có panic, không có thông báo "gặp lỗi ngoài dự kiến".

## 1. Bảng kịch bản

Kết quả: PASS / FAIL / GAP / NOT RUN.

| ID | Lệnh | Spec / scenario | Kết quả |
|---|---|---|---|
| T01 | tham số choice sai (14 lệnh) | — (kiểm tham số) | PASS (thông báo tiếng Việt; không liệt kê giá trị hợp lệ, xem OBS-1) |
| F00 | file.formats | foreign-format-import / Listing supported formats | PASS |
| F00b | saveAs .xls/.xlsb/.ods/.csv/.pdf | foreign-format-import / Writing an unimplemented format is refused; listing consistent | PASS (thông báo gợi ý chưa chuẩn, OBS-4) |
| TPL1 | file.fromTemplate gradebook / classList | docs file-formats: mẫu có định dạng tiêu đề, mã, SĐT, ngày | FAIL (FILE-07) |
| TPL2 | file.fromTemplate template=bogus | — | PASS |
| X01 | saveAs XLSX: tên trang VN, trang ẩn, tên định nghĩa VN, gộp ô, `=SUM(B1:B3;2)`, in đậm | spreadsheet-package / Vietnamese text and names survive; Formulas written in interchange form | PASS |
| X02 | mở lại, save/saveAs khi chưa sửa | spreadsheet-package / Two saves are byte-identical; docs "giữ nguyên tệp gốc" | PASS |
| X02b | sửa tệp mở rồi save không allowConversion | docs file-formats: chuyển đổi phải xác nhận | PASS |
| X03 | save allowConversion=true, mở lại | spreadsheet-package / A lossy save warns | PASS |
| X04/X06b | A1 + ô ở XFD1048576 hoặc Z100000, saveAs | spreadsheet-package / Round trip preserves the model | FAIL (FILE-01) |
| X05 | chỉ một ô XFD1048576, saveAs + mở lại | spreadsheet-package / Round trip | FAIL (FILE-03: lưu/mở đúng; xuất CSV bị giới hạn đã ghi trong tài liệu chặn, thông báo tiếng Anh) |
| DET | saveAs 2 lần, khác tiến trình | spreadsheet-package / Two saves are byte-identical | PASS |
| STR | mở XLSX Strict tự tạo | spreadsheet-package / Strict-form file opens | PASS ("Kiểu sổ XLSX: Strict") |
| TRN | mở XLSX Transitional | spreadsheet-package / Transitional-form file opens | PASS |
| UNM | XLSX có customXml + vbaProject.bin, sửa rồi lưu | spreadsheet-package / Unmodelled part survives; Macro content preserved | GAP (G-2) |
| HX1 | XLSX có DOCTYPE/entity | spreadsheet-package / Entity expansion is refused | FAIL (FILE-03: chặn đúng, thông báo tiếng Anh "XML entity expansion 0") |
| HX2 | bom nén 200 MB và 50 MB (ratio ~1000) | spreadsheet-package / Compression bomb is refused | FAIL (FILE-03: chặn bởi "64 MiB archive part"; bản ratio ~1000 dưới 64 MiB (h_ratio.xlsx) bị chặn đúng "compression ratio 500" nhưng tiếng Anh) |
| HX3 | XML lồng 10.000 cấp, thuộc tính 100 KB | spreadsheet-package / Hostile corpus | FAIL (FILE-03: chặn đúng, tiếng Anh "XML nesting depth 128" / "32767 XML attribute characters") |
| HX4 | quan hệ trỏ vào workbook (vòng), trỏ part không tồn tại | spreadsheet-package / Hostile corpus | FAIL (FILE-03: lỗi đúng, tiếng Anh "specified file not found in archive" / "Expecting a worksheet, got workbook") |
| HX5 | dimension khai báo A1:XFD1048576 | foreign-format / Memory stays bounded | PASS |
| D01 | CSV đặt tên .xlsx, XLSX đặt tên .csv, không đuôi (cả hai loại) | file-detection / Mislabelled file opens by content; Extension-free file opens | PASS |
| D02 | byte ngẫu nhiên, ZIP thường đặt tên .xlsx | file-detection / Unrecognized content is refused clearly | PASS (exit 4) |
| D03 | XLSX cắt đôi, XLSX hỏng giữa | file-detection / Truncated file is identified as damaged | FAIL (FILE-03: exit 3, có vị trí byte, chi tiết tiếng Anh) |
| D04 | XLS có FILEPASS, CFB có EncryptedPackage | spreadsheet-package / Encrypted file is named as encrypted; Three failure kinds distinguishable | PASS (exit 5 / 3 / 4 khác nhau) |
| D05 | mở tệp không tồn tại | file-detection | PASS |
| D06 | mở tệp đang mở (cùng phiên) | file-detection / Second open activates the first | PASS |
| D07 | mở tệp đang bị khoá; readOnly=true; ghi đè tệp bị khoá | file-detection / File in use is reported with a read-only option; Interrupted save leaves the old file | FAIL (FILE-03: phát hiện khoá đúng, tệp cũ giữ nguyên; ghi đè tệp khoá báo câu OS tiếng Anh) |
| D08 | mở lỗi rồi kiểm tra tài liệu cũ, vùng chọn, lịch sử | file-detection / Open failure does not disturb the session | NOT RUN (kịch bản CLI dừng ở lệnh lỗi đầu tiên) |
| D09 | phục hồi phần đọc được của tệp hỏng | file-detection / Partial recovery | GAP (G-1, tài liệu ghi chưa làm) |
| PA1 | lưu vào thư mục VN có dấu cách, mở lại | file-detection / Vietnamese path opens and saves | PASS |
| PA2 | tệp chỉ đọc, thư mục không có, CON, `<`, `?`, tên 300 ký tự, dấu chấm cuối | file-detection / Read-only target reported; Unusable path explained | PASS (save). Với export: FILE-05 |
| PA3 | X01.XLSX khi đã có x01.xlsx; allowCaseOverwrite=true | file-detection / Case-insensitive collision | PASS |
| PA4 | đường dẫn 332 ký tự, có dấu | file-detection / long paths | PASS |
| PA5 | không còn tệp tạm sau lưu lỗi/thành công | file-detection / atomic save | PASS |
| C01–C06 | file.open CSV UTF-8, UTF-8 BOM, UTF-16LE/BE có BOM, UTF-16LE không BOM, Windows-1258 (dấu tổ hợp) | delimited-text / BOM honoured; encoding reported | PASS (NFC, LEN(A1)=6, BOM không lọt vào A1) |
| C07 | TCVN3 (auto + chọn) | delimited-text / Legacy Vietnamese encoding is detected | PASS* |
| C08 | VNI Windows (auto + chọn) | như trên | PASS* |
| C10 | UTF-8 hỏng, ép encoding=utf8 | delimited-text / Undecodable bytes are located | PASS (U+FFFD, báo B2, A3) |
| C11 | ép encoding sai (UTF-8 đọc thành 1258) | delimited-text / User overrides a wrong guess | PASS (headless; GUI preview NOT RUN) |
| C12 | dấu phân cách, xuống dòng, `""` trong trường có ngoặc | delimited-text / Quoted field containing the delimiter/newline | PASS |
| C12b | `=1+1`, `@SUM`, `=HYPERLINK(...)` | delimited-text / Formula-looking field stays text; Command-like content is inert | PASS |
| C13 | xuất CSV có dấu phẩy, ngoặc kép, xuống dòng rồi nhập lại | delimited-text / Export quotes when it must | PASS (giống từng byte) |
| C14 | interpretFormulas=true | delimited-text / Explicit formula interpretation is opt-in and reported | PASS |
| C15 | allText, textColumns=2 | delimited-text / Leading zeros; Long digit strings | PASS (mặc định cũng giữ 0 đầu và số 19 chữ số) |
| C16 | columnTypes 3:date-mdy, 2:skip, number | delimited-text / Dates import in the chosen order | PASS |
| C17 | mặc định vi-VN: `8,5` → số, `21/12/2026` → ngày | delimited-text / Default typing follows the locale | PASS |
| H01 | ngoặc kép không đóng | delimited-text / Hostile corpus | FAIL (FILE-03: exit 3, "unclosed quoted field") |
| H02 | byte NUL | như trên | PASS (bị từ chối là định dạng không nhận dạng được) |
| H03 | CRLF/LF/CR lẫn lộn | như trên | PASS (cảnh báo có vị trí) |
| H04 | dòng 5 MiB; trường 40.000 ký tự | delimited-text / Enormous single line is refused | FAIL (FILE-03: từ chối đúng, giới hạn ghi bằng tiếng Anh) |
| H05 | 1 triệu cột; 1,1 triệu dòng | như trên | FAIL (FILE-03: "worksheet columns" / "worksheet rows") |
| H06 | byte cao đơn lẻ; tệp rỗng | như trên | PASS |
| I01 | file.importCsv vào sổ đang mở, hoàn tác, sheet mới, delimiter `\|` | delimited-text | FAIL (FILE-06: ngày nhập thành số sê-ri; phần còn lại đúng) |
| I02 | importCsv: delimiter nhiều ký tự, tệp thiếu, tên trang `a/b`, nhập XLSX, dòng quá dài | delimited-text | FAIL (thông báo hoàn toàn tiếng Anh: FILE-04) |
| E01 | xuất utf8+BOM, utf16le+BOM, utf16be, windows1258, tcvn3, vni, tab | delimited-text / Default export is UTF-8; BOM is available | PASS |
| E01b | nhập lại cả 7 tệp xuất, so với bản tham chiếu | delimited-text / text reimports unchanged | PASS (giống từng byte) |
| E01c | BOM với bảng mã cũ; TSV với dấu phẩy | delimited-text | PASS (từ chối bằng tiếng Việt) |
| E02 | 中文 và emoji sang windows1258, đích có sẵn | delimited-text / Unrepresentable characters are reported | PASS (liệt kê B3, C4; tệp đích không đổi; OBS-3) |
| E03 | vi-VN xuất mặc định | delimited-text / Semicolon-delimited export under vi-VN | PASS ("dấu phân cột ;" — OBS-2) |
| E04 | xuất sổ nhiều trang có công thức, định dạng, tên | delimited-text / Export reports the losses; Values, not formulas | PASS |
| E05 | xuất khi đã lưu: trạng thái đã lưu, hoàn tác | file-formats docs: export preserves saved state/history | PASS |
| XLS1 | XLS BIFF8 tự tạo: tiếng Việt, số, SUM, A+B, trang ẩn | foreign-format / Values and formulas arrive; Vietnamese text survives | PASS |
| XLS2 | báo code page khi nhập XLS | foreign-format / Declared Vietnamese code page is used ("code page is reported") | GAP (G-4) |
| XLS3 | save trơn sau khi nhập XLS | foreign-format / Opening marks the document for conversion | PASS ("Hãy chọn tên tệp trước khi lưu", tệp gốc không bị ghi) |
| XLSB | nhập XLSB | foreign-format | NOT RUN (không tạo được tệp XLSB không đọc mã nguồn) |
| ODS1 | ODS tự tạo: chữ VN, float, date, boolean, %, công thức, bảng ẩn, tên `A/B?` | foreign-format / Values and formulas arrive | GAP (công thức chỉ lấy kết quả, G-3); phần còn lại PASS |
| ODS2 | file.exportOds rồi mở lại | docs: xuất ODS 1.3 | PASS |
| LOC1 | data.setLocale en-US rồi nhập `1234.5`, `12/21/2026`, `1,5` | locale-data / Conventions are reported to callers; docs mục 4 | FAIL (FILE-02) |
| LOC2 | setLocale không thêm bước hoàn tác | locale-data / Locale change is undoable only if it changed content | PASS |
| LOC3 | setLocale fr-FR, xx, rỗng | locale-data / unsupported locale | PASS (từ chối bằng tiếng Việt) |
| LOC4 | sổ soạn dưới en-US, mở dưới vi-VN: kết quả mở có nêu locale gốc không | locale-data / Opening a foreign-locale workbook ("open result names the authoring locale") | GAP (G-5) |
| WS1 | workbook.settings xem / timezone / recalculation | — | PASS; timezone=Mars/Base vẫn được nhận (OBS-6) |
| REC1 | recoveryRecord → recoveryList (tiến trình mới) | file-detection / Recovery is offered | FAIL (FILE-10: chức năng đúng, tiêu đề "Unsaved workbook") |
| REC2 | recoveryRestore ở tiến trình mới | file-detection / Recovery | PASS (sổ mới chưa lưu, không có đường dẫn) |
| REC3 | recoveryDefer | file-detection / Declining recovery does not delete | PASS (hết hạn = thời điểm chọn + 7 ngày) |
| REC4 | khôi phục rồi saveAs, list lại | file-detection / Successful save clears the recovery record | PASS |
| REC5 | id sai, `../../evil`; VIETCELL_RECOVERY_DIR tương đối / không hợp lệ | docs file-io: translated error | FAIL (thông báo tiếng Anh: FILE-03) |
| REC6 | record khi không có thay đổi | docs file-io | PASS |
| VER1 | versionSave/List/Restore, undo sau restore | docs mục 9.4 | PASS |
| VER2 | phiên bản sau khi lưu XLSX và mở lại | spreadsheet-package / Output conforms | FAIL (FILE-08) |
| VER3 | versionRestore id=99/0/-1/abc | — | FAIL (FILE-09: 99/0/-1 đúng; abc in ra dòng không phải JSON) |
| DOC1 | document.close khi có thay đổi, không quyết định | session-and-history / Automation close requires an explicit choice | PASS |
| DOC2 | close cancel / discard; close sau khi chỉ đổi vùng chọn | session-and-history / Selecting does not dirty; Closing with unsaved changes asks first | PASS |
| DOC3 | lưu xong, sửa, hoàn tác về trạng thái đã lưu, close | session-and-history / Saving clears the modified flag | PASS |
| P01 | preview / PDF sheet trống; vùng in trống | print-layout / Nothing to print is reported | PASS |
| P02 | preview vs PDF: số trang, khoảng ô; 2 lần xuất | pdf-export / Page ranges match; Two exports are identical | FAIL (FILE-11: số trang/khoảng ô khớp, 2 lần xuất giống byte; "tỷ lệ 100.00%"; OBS-5) |
| P02b | trích chữ PDF (ActualText/ToUnicode) | pdf-export / Text is extractable | PASS |
| P03 | page.setup chỉnh một tham số không xoá tham số khác; lưu vào XLSX | print-layout / Settings per sheet | PASS |
| P04 | fit "1;0", "1;1", "0;0"; scale 5/401 | print-layout / Fit to one page wide; Percentage scaling | PASS (báo tỉ lệ thực 34,34%) |
| P05 | rowBreaks/columnBreaks; đổi scale; pageOrder across/down | print-layout / Manual break; Breaks recomputed; Page order | PASS |
| P06 | 2 vùng in không liền, hàng/cột ẩn | print-layout / Multiple areas; hidden rows do not print | PASS |
| P07 | đầu/chân trang &A &P &N &F &D &T && &Z, firstPage=5, timestamp vi-VN và ISO | print-layout / Date field uses locale format; Page numbering respects first page | FAIL (FILE-12: các trường khác đúng, &Z rỗng/tương đối) |
| P07b | &D không có timestamp | pdf-export / Timestamps come from an input | PASS (từ chối, tiếng Việt) |
| P09 | phần đầu trang dài | print-layout / Long Vietnamese header does not overlap | PASS (cắt bằng "…") |
| P10 | 中, emoji trong PDF; đích có sẵn | pdf-export / Missing glyph is reported | PASS (nêu ô + U+4E2D; tệp cũ giữ nguyên) |
| P11 | 30 dấu tổ hợp chồng nhau, hàng cao 400 | pdf-export / Pathological content does not panic | PASS |
| P12 | thư mục không có, PDF chỉ đọc, `a\|b.pdf` | pdf-export / Unwritable destination is reported first | FAIL (thông báo OS tiếng Anh, sai ngữ cảnh "thao tác in": FILE-05) |
| P13 | errors blank/dash/na; notes=end; gridlines, headings | print-layout / Errors can print as blank; Comments at the end | PASS |
| P14 | page.printArea từ vùng chọn, mode=clear, hoàn tác, lưu/mở lại | print-layout / Print area limits the output | PASS |
| P15 | pageLayout.breaks insert/remove/reset | print-layout / Manual break | PASS |
| P16 | A4 mặc định vi-VN, Letter với en-US, mỗi trang tính một hướng | print-layout / A4 is the default under vi-VN; Settings are per sheet | PASS |
| P17 | xuất PDF khổ lớn (A1 + Z100000) | pdf-export / Oversized export is refused | PASS ("Giới hạn 1.000 phần trang trên một chiều") |
| X01r | x01.xlsx → (tiến trình mới) sửa + lưu chuyển đổi x03.xlsx, so XML | spreadsheet-package / Round trip preserves the model | PASS (gộp ô, in đậm, trang ẩn, tên giữ; màu chữ theme=1 → rgb FF000000) |
| X07 | sổ có note VN, hyperlink, chiều cao/ẩn hàng, độ rộng/ẩn cột, định dạng số, định dạng có điều kiện, bảng, bảo vệ trang, ô 32.767 ký tự, page setup → lưu → mở lại → lưu chuyển đổi, so XML | spreadsheet-package / Round trip preserves the model | FAIL (FILE-13, FILE-08: lần lưu đầu mất cố định ô và kiểm tra dữ liệu, bảng và định dạng có điều kiện chỉ lưu dạng JSON trong tên ẩn; lưu lần 2 a→b không mất thêm, note/hyperlink/hàng/cột/bảo vệ/ô 32.767 ký tự giữ nguyên) |
| X08 | view.freezePanes / freezeTopRow + data.validation, saveAs | spreadsheet-package / Round trip; A lossy save warns | FAIL (FILE-13) |
| P18 | titleRows=1:1, 150 dòng, PDF | print-layout / Header row repeats | PASS ("Tiêu đề" xuất hiện 4 lần trên 4 trang) |
| P19 | fit "1;1" cho A1:ZZ3000 | print-layout / Scaling below the legible limit is reported | PASS (10%, cảnh báo "không vừa số trang yêu cầu") |
| P20 | đầu trang > 249 ký tự qua page.setHeaderFooter và page.setup; saveAs | docs printing: giới hạn 249 ký tự | FAIL (FILE-14) |
| PR1 | print.printers | docs printing | PASS |
| PR2 | print.submit máy in không tồn tại; copies 0/1000; sổ trống | docs printing | FAIL (FILE-03: kiểm tham số đúng; "the printer is not available…". Không gửi lệnh in thật) |

\* TCVN3/VNI: tệp mẫu dựng từ các chuỗi mojibake TCVN3/VNI quen thuộc ("Céng hoµ x· héi chñ nghÜa ViÖt Nam",
"Coäng hoøa xaõ hoäi chuû nghóa Vieät Nam"…), vì máy không có codec. Kết quả giải mã khớp, và tệp do VietCell
xuất ra cũng khớp các chuỗi này. Điều đó chứng minh tính nhất quán với bảng mã phổ biến, chưa chứng minh
khớp từng ký tự của cả bảng TCVN3/VNI.

**Tổng:** 110 dòng kịch bản. PASS 77, FAIL 26, GAP 5, NOT RUN 2. Một dòng FAIL thường là chức năng đúng
nhưng thông báo tiếng Anh (FILE-03). Các dòng FAIL gom lại thành 14 lỗi (DEFECT) ở mục 2.

## 2. Lỗi (DEFECT)

### FILE-01 — Cao — Không lưu được sổ có dữ liệu thưa trải rộng (vùng bao quanh > 2.000.000 ô)
- Spec: `io/spreadsheet-package` — Requirement "Everything the model carries round-trips" (Round trip
  preserves the model). Tài liệu chỉ nêu 2.000.000 ô là giới hạn *nhập* XLSX.
- Tái hiện (`scripts/X04.vcs`):
  ```
  file.new
  cell.set cell=A1 text=1
  cell.set cell=XFD1048576 text=2
  file.saveAs path=x04.xlsx
  ```
  Biến thể: `A1` + `Z100000` (2,6 triệu ô bao quanh, chỉ 2 ô có dữ liệu) cũng lỗi. `A1` + `T100001` lỗi,
  `A1` + `T99999` lưu được.
- Mong đợi: lưu thành công (mô hình cho phép nhập ô này) hoặc chặn ngay khi nhập.
- Thực tế: `{"status":"failed","text":"Không thực hiện được: Tệp vượt quá giới hạn hỗ trợ: 2000000 cells in dense import rectangle",...}`.
  Không có tệp nào được ghi. Người dùng đã nhập được dữ liệu nhưng không lưu được, chỉ còn bản khôi phục.
  Có vẻ bước kiểm tra sau khi ghi đọc lại tệp bằng bộ đọc có giới hạn mật độ. Câu thông báo còn có phần tiếng Anh.
- Lặp lại 2 lần: có (X04 chạy 2 lần, X06b, sparse2).

### FILE-02 — Cao — Sau khi đổi vùng dữ liệu sang en-US, nhập số/ngày vẫn hiểu theo vi-VN
- Spec: `localization/locale-data` — Requirement "A locale defines a documented set of conventions"
  (Conventions are reported to callers: entry path dùng dấu thập phân của locale đang hoạt động) và
  "The data locale is selectable…". Hướng dẫn mục 4 nói có thể đổi sang kiểu Mỹ.
- Tái hiện (`scripts/L02.vcs`):
  ```
  file.new
  data.setLocale locale=en-US
  cell.set cell=A1 text=1234.5
  cell.set cell=A3 text=12/21/2026
  cell.set cell=A4 text=1,5
  cell.set cell=B1 text="=ISNUMBER(A1)&\"|\"&ISNUMBER(A3)&\"|\"&ISNUMBER(A4)"
  file.exportCsv path=l02.csv
  ```
- Mong đợi: `TRUE|TRUE|...`. `1234.5` và `12/21/2026` là số/ngày, còn `1,5` theo en-US là 15 hoặc văn bản.
- Thực tế: `l02.csv` = `"1234.5","FALSE|FALSE|FALSE|TRUE|..."`. `1234.5` và `12/21/2026` thành văn bản,
  `1,5` thành số 1,5 (hiển thị "1.5"). Trong khi đó dấu phân cách đối số công thức đã đổi sang `,` và CSV
  xuất đã dùng dấu phẩy. Kết quả như nhau với `workbook.settings locale=en-US`. Sổ lưu ra (l01_en.xlsx)
  chứa `1234.5` dạng shared string.
- Kiểm tra thêm: vẫn dưới en-US, `text=21/12/2026` thành ngày và `text=1.234,5` thành 1234.5
  (`l04.csv`: `"21/12/2026","TRUE|TRUE|1234.5"`). Vậy phần phân tích khi nhập liệu luôn cố định theo vi-VN.
- Lặp lại 2 lần: có.

### FILE-03 — Trung bình — Nhiều thông báo lỗi/giới hạn có phần chi tiết tiếng Anh chưa dịch
- Spec: `engine/session-and-history` ("translated failure"), `io/file-detection-and-recovery`
  ("in the interface language"), `io/delimited-text` (báo lỗi nêu giới hạn), docs file-io ("relative
  overrides produce a translated error").
- Tái hiện (mỗi dòng là một kịch bản `file.new` + lệnh):
  - `file.open path=trunc.xlsx` → `"Tệp bị hỏng: ZIP at byte 1024: invalid Zip archive: Could not find EOCD"`
  - `file.open path=plainzip.xlsx` → `"Chưa hỗ trợ định dạng tệp này: ZIP without spreadsheet content types"`
  - `file.open path=corrupt.xlsx` → `"Tệp bị hỏng: ZIP part _rels/.rels at byte 44116: incomplete deflate stream"`
  - `file.open path=csv/unterminated.csv` → `"Tệp bị hỏng: unclosed quoted field"`
  - `file.open path=csv/longline.csv` → `"Tệp vượt quá giới hạn hỗ trợ: 4 MiB delimited line"`; cũng thấy
    `32767 characters per field`, `worksheet columns`, `worksheet rows`, `XML nesting depth 128`,
    `XML entity expansion 0`, `64 MiB archive part`, `32767 XML attribute characters`,
    `specified file not found in archive`, `Expecting a worksheet, got workbook`
  - `file.saveAs` (FILE-01) → `2000000 cells in dense import rectangle`; `file.exportCsv` với ô XFD1048576
    → `2000000 exported delimited fields`
  - `file.recoveryRestore id=khongco` → `"Thao tác khôi phục thất bại: invalid recovery record identifier"`
  - `VIETCELL_RECOVERY_DIR=rel/dir vietcell-cli run file.recoveryList` → stderr
    `"Tự lưu bản khôi phục hiện không khả dụng: VIETCELL_RECOVERY_DIR must be an absolute directory"`
  - `print.submit printer="QA_Khong_Ton_Tai_123"` → `"the printer is not available: … (reopen Print to refresh the list)"`
  - `file.saveAs path=locked.xlsx` (tệp đang bị khoá) → `"…: The process cannot access the file because it is being used by another process. (os error 32)"`
- Mong đợi: toàn bộ câu bằng tiếng Việt (giữ được tên giới hạn, vị trí byte, đường dẫn).
- Thực tế: phần đầu tiếng Việt, phần chi tiết tiếng Anh. Các dòng trên đều đã chạy ít nhất 2 lần (cùng
  một mẫu lặp lại ở nhiều lệnh).
- Lặp lại 2 lần: có.

### FILE-04 — Trung bình — `file.importCsv` trả thông báo lỗi hoàn toàn bằng tiếng Anh
- Spec: như FILE-03. Lệnh `file.open` trên cùng dữ liệu thì có tiền tố tiếng Việt.
- Tái hiện:
  ```
  file.new
  file.importCsv path=csv/utf8.csv sheet="a/b"
  ```
- Thực tế: `"Không thực hiện được: Sheet name contains reserved character /"`. Tương tự:
  `importCsv path=x01.xlsx` → `"Damaged file: NUL in delimited text"`;
  `importCsv path=csv/longline.csv` → `"File limit exceeded: 4 MiB delimited line"`.
  Với `importCsv path=x01.xlsx`, câu báo lỗi nói tệp bị hỏng thay vì nói đây là tệp không phải CSV.
- Lặp lại 2 lần: có.

### FILE-05 — Trung bình — Xuất PDF/CSV/ODS ra đường dẫn không ghi được: thông báo OS tiếng Anh, PDF báo nhầm là "thao tác in"
- Spec: `io/pdf-export` — "Unwritable destination is reported first … saying so". Docs file-io: tên
  không hợp lệ, thiếu thư mục cha có lý do đã dịch (lệnh `saveAs` làm đúng điều này).
- Tái hiện:
  ```
  file.new
  cell.set cell=A1 text=x
  file.exportPdf path=nodir/x.pdf
  ```
- Thực tế: `"Không thể thực hiện thao tác in: The system cannot find the path specified. (os error 3)"`.
  PDF chỉ đọc → `"…thao tác in: permission denied"`. `a|b.pdf` → `"…(os error 123)"`.
  `exportCsv`/`exportOds path=nodir/...` → `"Thao tác tệp thất bại: The system cannot find the path specified. (os error 3)"`.
  Cùng đường dẫn đó, `saveAs` báo "Tệp hoặc thư mục cha không tồn tại" (đã dịch). Chuyện tên CON/NUL xem OBS-12.
- Lặp lại 2 lần: có.

### FILE-06 — Trung bình — `file.importCsv` nhập ngày thành số sê-ri không có định dạng ngày
- Spec: `io/delimited-text` — "Default typing follows the locale" (ngày đọc theo ngày-tháng-năm). Với
  cùng tệp, `file.open` hiển thị đúng `21/12/2026`.
- Tái hiện:
  ```
  file.new
  file.importCsv path=csv/utf8.csv
  file.exportCsv path=i02.csv delimiter=comma
  ```
- Mong đợi: cột Ngày hiển thị `21/12/2026`, `03/04/2025`.
- Thực tế: `"Nguyễn Văn Ánh","8,5","46377",...` và `45750`. Giá trị là số đúng (`DAY(C2)=21`) nhưng không có
  định dạng ngày. Kết quả như nhau khi nhập vào trang mới (`sheet="Mới"`).
- Lặp lại 2 lần: có.

### FILE-07 — Thấp — Mẫu "Danh sách lớp": ngày sinh mẫu lưu dạng văn bản, không phải ngày
- Tham chiếu: docs file-formats ("…identifier/phone/date column formats"); hướng dẫn mục 5.1.
- Tái hiện:
  ```
  file.fromTemplate template=classList
  cell.set cell=H2 text="=ISNUMBER(D2)&\"|\"&ISTEXT(D2)"
  file.exportCsv path=tpl_chk.csv delimiter=comma
  ```
- Mong đợi: `TRUE|FALSE`, vì cột D có định dạng `dd/mm/yyyy`.
- Thực tế: `FALSE|TRUE`. Trong XLSX, D2:D6 là `t="s"`, tức chuỗi "15/03/2014". Ngày người dùng tự nhập vào
  D7 thì là số (`TRUE`), nên sắp xếp, lọc và DATEDIF trên dữ liệu mẫu sai.
- Lặp lại 2 lần: có.

### FILE-08 — Trung bình — XLSX ghi tên định nghĩa ẩn chứa JSON (phiên bản, bảng, định dạng có điều kiện, bảo vệ); bảng không ghi thành bảng XLSX thật
- Spec: `io/spreadsheet-package` — "Reading is lenient; writing is conformant" (Output conforms).
- Tái hiện:
  ```
  file.new
  cell.set cell=A1 text="bản 1"
  history.versionSave label="Mốc đầu"
  formulas.listNames
  file.saveAs path=v02.xlsx
  ```
- Thực tế:
  - `listNames` trả `_vc_versions [Workbook]: =[{"id":1,"label":"Mốc đầu",...}]` và `_vc_vkey`.
  - `workbook.xml` chứa `<definedName name="_vc_versions" hidden="1">[{&quot;id&quot;:1,...}]</definedName>`.
    Đây không phải công thức hợp lệ theo ngữ pháp định nghĩa tên của SpreadsheetML. Chưa thử bằng Excel
    (không có Excel và không được mở GUI). Nghi ngờ ứng dụng khác sẽ báo tệp có nội dung lỗi.
  - `exportCsv` báo "Không mang theo tên đã định nghĩa: _vc_versions / _vc_vkey" cho người dùng.
  - Nội dung phiên bản nằm ở `%LOCALAPPDATA%\VietCell\versions\<key>`, không nằm trong tệp. Mở tệp ở máy
    khác thì vẫn liệt kê được phiên bản, nhưng khôi phục thì báo "…chỉ còn tên trong lịch sử".
  - Cũng theo cách này: `insert.table` ghi `_vc_tables` (JSON), không có `xl/tables/*.xml` hay `<tablePart>`.
    Ứng dụng khác sẽ không thấy bảng. `home.conditionalFormat` ghi `_vc_cf` (JSON).
    `review.protectSheet` ghi `_vc_sheetprot`/`_vc_sheetpw`, ngoài `<sheetProtection>` chuẩn. Tệp: `work/x07a.xlsx`.
    Mở lại trong VietCell thì vẫn đọc được (lưu a→b không mất gì).
- Lặp lại 2 lần: có (V01, v02, X07).

### FILE-13 — Cao — Lưu XLSX âm thầm bỏ cố định ô (freeze panes) và quy tắc kiểm tra dữ liệu, không cảnh báo
- Spec: `io/spreadsheet-package` — "Everything the model carries round-trips" (frozen panes, validation) và
  "What cannot be carried is reported, never silently lost" (Saving SHALL report every element it could
  not write). Tài liệu chỉ thừa nhận bộ *nhập* chưa đầy đủ về panes; không nhắc tới validation.
- Tái hiện (lưu vào `fz1.xlsx`, `fz2.xlsx`):
  ```
  file.new
  cell.set cell=A1 text=a
  selection.set cell=B2 range=B2
  view.freezePanes
  data.validation range=F1:F5 kind=list items="Có;Không"
  file.saveAs path=fz1.xlsx
  ```
  Rồi ở tiến trình mới: `file.open path=fz1.xlsx` và `cell.set cell=F1 text=abc`.
- Mong đợi: `sheet1.xml` có `<pane …>` và `<dataValidation …>`, hoặc kết quả lưu cảnh báo mất hai thứ này.
  Sau khi mở lại, `F1=abc` bị từ chối như trước khi lưu.
- Thực tế: lưu trả `{"status":"done","text":"Đã hoàn tất",…}`, không cảnh báo. Không có `<pane>`, không có
  `<dataValidation>`, không có tên ẩn thay thế. Trước khi lưu, `cell.set F1 abc` bị chặn ("Giá trị không nằm
  trong danh sách…"). Sau khi mở lại thì được chấp nhận (`"Đã hoàn tất"`). `view.freezeTopRow` cũng không được
  ghi (`fz3.xlsx`).
- Lặp lại 2 lần: có.

### FILE-14 — Trung bình — `page.setHeaderFooter` nhận đầu/chân trang quá 249 ký tự, sau đó sổ không lưu được
- Tham chiếu: docs printing ("Header/footer text is limited to 249 characters"); `page.setup` với cùng nội
  dung thì từ chối đúng ("Đầu và chân trang cho phép tối đa 249 ký tự mỗi phần…").
- Tái hiện (`scripts/P20.vcs`): `file.new` / `cell.set cell=A1 text=x` /
  `page.setHeaderFooter headerLeft="<400 ký tự Đ>" headerCenter="<400 ký tự b>"` / `file.saveAs path=hf400.xlsx`.
- Thực tế: `setHeaderFooter` trả "Đã hoàn tất". `saveAs` trả
  `"Tệp vượt quá giới hạn hỗ trợ: 255 characters per header/footer"`, có phần tiếng Anh, và không có tệp nào
  được ghi. Người dùng không lưu được cho tới khi tự tìm ra đầu trang gây lỗi. Với 250 ký tự thì
  `setHeaderFooter` và xuất PDF đều thành công, trong khi `page.setup` từ chối.
- Lặp lại 2 lần: có.

### FILE-09 — Thấp — Lỗi phân tích tham số trong `script --json` in ra văn bản thường, không phải JSON, có tiếng Anh
- Tái hiện: `file.new` rồi `cell.set cell=A2000001 text=2`, hoặc `history.versionRestore id=abc`.
- Thực tế: một dòng văn bản thường `cell cần địa chỉ ô: row 2000001 is outside the grid; the last row is 1048576`
  hoặc `id cần một số, mà abc không phải số`, exit 2, không có đối tượng JSON. Client tự động hoá đọc từng
  dòng JSON sẽ hỏng.
- Lặp lại 2 lần: có.

### FILE-10 — Thấp — Danh sách khôi phục đặt tên sổ chưa lưu là "Unsaved workbook" (tiếng Anh)
- Spec: `io/file-detection-and-recovery` — "Recovery is offered after an abnormal exit" (identifying the document).
- Tái hiện: `file.new` / `cell.set cell=A1 text="Khôi phục"` / `file.recoveryRecord`, rồi ở tiến trình mới:
  `file.recoveryList`.
- Thực tế: `"title":"Unsaved workbook"`, trong khi tên trang tính mặc định là tiếng Việt ("Trang 1").
- Lặp lại 2 lần: có.

### FILE-11 — Thấp — Tỉ lệ in hiển thị dấu chấm thập phân dưới vi-VN
- Spec: `localization/locale-data` — vi-VN dùng dấu phẩy thập phân.
- Tái hiện: `file.new` / `cell.set cell=A1 text=x` / `print.preview` (hoặc `file.exportPdf`).
- Thực tế: `"Xem trước bản in: 1 trang; tỷ lệ 100.00%"`, `"tỷ lệ 34.34%"`. Mong đợi `100,00%`.
- Lặp lại 2 lần: có.

### FILE-12 — Thấp — Trường đường dẫn `&Z` ở đầu/chân trang in rỗng hoặc in đường dẫn tương đối
- Spec: `io/print-layout` — "Headers and footers support fields … path".
- Tái hiện:
  ```
  file.new
  cell.set cell=A1 text=x
  page.setHeaderFooter footerCenter="Đường dẫn: &Z" headerCenter="Tệp: &F"
  file.saveAs path=p08.xlsx
  file.exportPdf path=p08.pdf
  ```
- Thực tế: chữ trích từ PDF là `Tệp: p08.xlsx`, `Đường dẫn: ` (rỗng). Mở bằng `path="Thư mục Tài liệu/p09.xlsx"`
  thì in `Đường dẫn: Thư mục Tài liệu` (tương đối). Chỉ khi lưu bằng đường dẫn tuyệt đối mới in thư mục đầy
  đủ, có dấu `/`. Mong đợi: thư mục tuyệt đối (chuẩn hoá) của tệp.
- Lặp lại 2 lần: có.

## 3. GAP, NOT RUN và quan sát

### GAP (spec yêu cầu, bản dựng chưa làm; phần lớn tài liệu đã thừa nhận)
- **G-1** Phục hồi phần đọc được của tệp hỏng (file-detection / Partial recovery): chưa có. docs/file-io ghi
  "remains under implementation".
- **G-2** Giữ nguyên các phần không mô hình hoá được (customXml, vbaProject.bin): kết quả mở chỉ nói chung chung
  "Sổ tính có đối tượng chưa thể chỉnh sửa", không nêu tên phần, không báo có macro. Lưu chuyển đổi thì mất
  hai phần này, cảnh báo cũng không nêu tên. docs file-formats thừa nhận "not the per-part opaque retention".
- **G-3** ODS: công thức chỉ nhập kết quả đã lưu (`ISFORMULA(B3)=FALSE`); spec yêu cầu công thức về dạng công
  thức. Tài liệu ghi "cached formula values".
- **G-4** Nhập XLS không báo code page đã dùng (spec "code page is reported"). BIFF8 lưu chuỗi UTF-16, BIFF5
  không hỗ trợ, nên phần ghi đè code page không thử được.
- **G-5** Kết quả mở sổ không nêu locale soạn thảo. XLSX do VietCell ghi cũng không lưu locale này
  (locale-data / "A workbook records the locale its content was authored in").
- **G-6** Ghi PDF chưa có biểu đồ, ảnh, hình trực quan định dạng có điều kiện (tài liệu pdf-export thừa nhận);
  không kiểm.

### NOT RUN
- D08 (mở lỗi không làm xáo trộn phiên): `script` dừng ở lệnh lỗi đầu tiên, nên CLI không quan sát được trạng
  thái sau lỗi.
- XLSB: không tạo được tệp mẫu khi không đọc mã nguồn hay corpus.
- Các kịch bản chỉ có trên GUI (xem trước nhập CSV, đổi bảng mã trong hộp thoại, hộp thoại khôi phục lúc khởi
  động, kiểm trên trình duyệt): ngoài phạm vi CLI, và màn hình do người kiểm khác dùng.
- print.submit tới máy in thật: cố ý không chạy.

### Quan sát (không tính là lỗi theo spec)
- **OBS-1** `list`/`--help` không cho thấy giá trị hợp lệ của tham số kiểu choice, và thông báo "lựa chọn không
  hợp lệ" cũng không liệt kê. Phải đoán: utf8/utf16le/utf16be/windows1258/tcvn3/vni; comma/semicolon/tab/locale;
  gradebook/classList; ask/cancel/discard; across/down; blank/dash/na…
- **OBS-2** Câu kết quả xuất `"dấu phân cột ;; BOM 0"`: dấu phân cột trùng với dấu chấm phẩy kết câu, và
  "BOM 0" nên ghi là "không BOM".
- **OBS-3** Lỗi bảng mã khi xuất in thêm `"Các ô chứa NUL: ."` dù danh sách rỗng.
- **OBS-4** `saveAs x.ods`/`x.pdf` báo "Hãy dùng Xuất cho CSV hoặc TSV", trong khi ODS và PDF cũng xuất được.
- **OBS-5** PDF/preview in cả các trang trắng trong vùng đã dùng (ví dụ A1 + Z200 ra 15 trang, 13 trang trắng).
  Spec không cấm.
- **OBS-6** `workbook.settings timezone=Mars/Base` được nhận, không kiểm tra.
- **OBS-7** `docProps/app.xml` của tệp VietCell ghi `<Application>Microsoft Excel</Application>`, `AppVersion 12.0000`.
- **OBS-8** Ô CSV có xuống dòng CRLF trong ngoặc giữ nguyên `\r\n` trong ô (LEN = 14 với "dòng 1⏎dòng 2").
- **OBS-9** Mở lại XLSX của chính VietCell thì số ô "định dạng không mang theo" khi xuất CSV tăng từ 2 lên 11
  (style Be Vietnam Pro được gán cho mọi ô đã nhập). Không mất dữ liệu.
- **OBS-10** Bom nén 200 MB bị chặn bởi "64 MiB archive part". Bản 50 MB bị chặn đúng bằng "compression ratio 500".
- **OBS-12** Lệnh xuất nhận tên `CON.pdf`, `aux.pdf`, `CON.csv`, `NUL.csv`. Windows 11 tạo tệp thật, nên
  không mất dữ liệu. Trong khi đó `saveAs CON.xlsx` bị từ chối là tên không hợp lệ: cách kiểm tra tên giữa
  lưu và xuất không nhất quán.
- **OBS-13** `column.format size=20` cho độ rộng 2,86 ký tự, `row.format size=30` cho 22,5 pt: tham số tính
  bằng pixel, `list`/tài liệu CLI không nói đơn vị.
- **OBS-11 (môi trường)** `history.versionSave` ghi vào `%LOCALAPPDATA%\VietCell\versions` thật của người dùng:
  `VIETCELL_RECOVERY_DIR` không cô lập kho phiên bản. Hai thư mục do tôi tạo (`18f32df84cbefa2c2`,
  `18f32dfd7a09f4b42`, xác định qua khoá `_vc_vkey` và thời điểm) đã bị xoá. Các thư mục khác giữ nguyên.
  Từ đó về sau `vc.sh` đặt `LOCALAPPDATA` vào `qa-files\lad`. Kho khôi phục thật không bị đụng tới.
