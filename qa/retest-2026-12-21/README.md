# Kiểm thử lại toàn bộ VietCell — 21/12/2026

**Trạng thái: kết quả của agent, tạm thời.** Đây chưa phải QA độc lập và chưa có người duyệt.
Các mức lỗi chỉ là đề xuất; PIC/PM phân loại lại. Không sửa code, không sửa, tắt hay bỏ qua test nào.

- **Build kiểm thử:** `vietcell.exe` và `vietcell-cli.exe` profile release, dựng từ `a4e1566`.
  `main` hiện tại `af191d0` chỉ thêm tài liệu, mã nguồn giống hệt.
- **Máy:** Windows 11, màn hình 2880×1800, vi-VN.
- **Sổ lỗi:** 98 lỗi `RT-*` trong [`docs/process/defects.csv`](../../docs/process/defects.csv);
  7 dòng kết quả trong [`docs/process/tests.csv`](../../docs/process/tests.csv).

## Tóm tắt

| Mảng | Cách kiểm | Kịch bản | Đạt | Không đạt | GAP / NOT RUN | Lỗi |
|---|---|---:|---:|---:|---|---:|
| Test tự động (`qa/run_all.ps1`) | cargo test toàn workspace + 9 bộ QA | 1813 | 1753 | 59 | 1 bỏ qua (AI thật) | 4 (CI) |
| Toàn bộ 249 lệnh | Mỗi lệnh một tiến trình CLI ([sweep](sweep/sweep.py)) | 249 | 166 chạy + 78 từ chối hợp lệ | 1 | 4 NOT RUN | gộp vào RT-X-05/06 |
| [Tệp, in, khôi phục](tep.md) | Agent hộp đen từ `openspec/specs/io` | 110 | 77 | 26 | 5 / 2 | 6 + 4 gộp |
| [Công thức, ngôn ngữ](cong-thuc.md) | Agent hộp đen từ `calc`, `core`, `localization` | 466 | 409 | 51 | 4 / 4 | 22 + 3 gộp |
| [Chỉnh sửa, định dạng, rà soát](chinh-sua.md) | Agent hộp đen từ `engine`, `model` | 68 | 31 | 35 | 2 | 27 + 7 gộp |
| [Phân tích, đối tượng, tự động hoá](phan-tich.md) | Agent hộp đen từ `analysis`, `automation`, `render` | 79 | ~45 | 36 | 3 + NOT RUN | 29 + 6 gộp |
| [Giao diện](gui/) | Bàn phím/chuột thật, một phần checklist | 8 bước | 8 | 0 | phần còn lại NOT RUN | 1 |

**98 lỗi sau khi gộp trùng: 1 Chặn, 27 Cao, 43 Trung bình, 27 Thấp.** Không thấy panic hay treo
trong toàn bộ kiểm thử CLI. Riêng RT-ANA-16 gần như treo (475 giây).

Mỗi lỗi của agent đã được agent tái hiện 2 lần. Người điều phối tự chạy lại thêm 12 lỗi nặng và
xác nhận đúng: RT-CALC-01/04/05/07, RT-X-03, RT-EDIT-04/13/15, RT-ANA-02/05, RT-X-05, RT-X-06.

## So với mốc QA trước (`QA_REPORT.md`)

| | QA trước | Lần này |
|---|---|---|
| Test workspace đạt | 1677 | **1753** |
| Test workspace lỗi | 49 | **59** |
| Lỗi ngoài UI (bảo vệ, bảng, what-if) | 13 | **0**: các test engine của QA-OPEN-01..03 nay đạt |
| Lỗi test UI `vietcell-ui --test it` | 36 | **59** (tăng 23) |

Test engine của QA-OPEN-01 đạt, nhưng kiểm thử hộp đen vẫn ghi được vào ô bị khoá (RT-EDIT-13).
Test của QA-OPEN-03 đạt, nhưng bảng vẫn chỉ lưu trong tên ẩn `_vc_*` (RT-X-07). Vì vậy cả ba mục
QA-OPEN vẫn để mở, chỉ ghi thêm quan sát.

### Cổng CI trên `main` (run 50730995225, cả Windows và Ubuntu)

- `fmt`, `layers`, `assets`, `glyphs`, `lints`, `boundary`, `wasm`, `preflight`: đạt.
- `clippy` **đỏ**: 9–10 lỗi ở `vietcell-engine` (RT-CI-01).
- `test` **đỏ**: 59 test UI (RT-CI-02).
- `reachability` **đỏ**: `automation.script`, `history.versionRestore` (RT-CI-03).
- `i18n-report` **đỏ**: 10 chuỗi thiếu bản vi-VN, 330 chuỗi viết cứng (RT-CI-04).

`main` đang có `ci-gate` đỏ, nên chưa đủ điều kiện phát hành.

## Lỗi Chặn và Cao (ưu tiên sửa)

| Mã | Mức | Lỗi | Change |
|---|---|---|---|
| RT-EDIT-13 | Chặn | Bảo vệ trang không chặn dán, thay thế, điền, xoá, cắt, sắp xếp, gộp, định dạng… trên ô khoá (chỉ cell.set, chèn/xoá hàng cột, bình luận bị chặn) | `add-threaded-comments-and-sheet-protection` |
| RT-ANA-01 | Cao | Đối tượng, biểu đồ, sparkline không dịch khi chèn hàng/cột, không bị xoá khi xoá hàng chứa chúng | `charts-and-visual-objects` |
| RT-ANA-02 | Cao | Pivot không theo chèn hàng; refresh ra tổng sai (15 thay vì 17), còn hàng tổng cũ | `add-pivot-tables` |
| RT-ANA-03 | Cao | Kịch bản what-if ghi vào sai ô sau khi chèn hàng; vẫn áp dụng khi ô đã xoá | `add-what-if-and-solver-tools` |
| RT-ANA-04 | Cao | Hợp nhất theo nhãn cột trái làm mất Hà Nội, Cần Thơ; Huế không cộng dồn | `pivot-tables-and-analysis` |
| RT-ANA-05 | Cao | Thống kê mô tả ghi đè dữ liệu có sẵn (kể cả vùng nguồn) không cảnh báo | `pivot-tables-and-analysis` |
| RT-ANA-06 | Cao | Bảng dữ liệu what-if chỉ là giá trị tĩnh, không tính lại, không lưu định nghĩa | `add-what-if-and-solver-tools` |
| RT-ANA-07 | Cao | Phân cấp (nhóm, tổng phụ) mất khi lưu XLSX, không cảnh báo | `add-auto-filter-and-outline` |
| RT-ANA-08 | Cao | Ảnh không được lưu vào XLSX (chỉ ghi "bytes:75") | `add-pictures-shapes-and-textboxes` |
| RT-CALC-01 | Cao | Chuỗi số kiểu Việt không ép thành số: =VALUE("8,5") và ="8,5"+1 ra #VALUE! | `locale-and-number-formats` |
| RT-CALC-03 | Cao | formulas.defineLambda có tham số luôn thất bại ở vi-VN ("Invalid formula at position 8") | `formula-engine` |
| RT-CALC-04 | Cao | Tên vùng không điều chỉnh khi chèn/xoá hàng, cột (SUM ra 35 thay vì 65) | `workbook-model-and-editing` |
| RT-CALC-05 | Cao | formulas.calculateSheet ở chế độ thủ công bỏ sót ô phụ thuộc bắc cầu (C1 vẫn 11) | `formula-engine` |
| RT-CALC-06 | Cao | Hằng mảng hiển thị đảo dấu phân tách; nhập lại đổi kết quả COLUMNS từ 3 thành 1 | `locale-and-number-formats` |
| RT-CALC-07 | Cao | NOW()/TODAY() dùng giờ UTC; từ 00:00–07:00 TODAY() ra ngày hôm qua | `formula-engine` |
| RT-CI-01 | Cao | ci-gate trên main đỏ: clippy -D warnings lỗi ở vietcell-engine (cf_store.rs:419, cmd/sheet.rs:197, printing/drawings.rs nhiều dòng) | `runnable-shell-and-feature-reachability` |
| RT-CI-02 | Cao | Bộ test giao diện vietcell-ui --test it: 59 ca đỏ (mốc QA trước 36); phần lớn không tìm thấy nút theo nhãn, một số do lệnh từ chối vùng cả cột | `ui-shell-and-accessibility` |
| RT-EDIT-03 | Cao | Không chuẩn hoá NFC khi nhập: NFC và NFD của cùng chữ khác nhau (EXACT=FALSE) | `locale-and-number-formats` |
| RT-EDIT-04 | Cao | Tìm/thay thế mặc định bỏ qua dấu (ignoreAccents = true): thay Ma→Bo đổi cả Má, Mà; spec engine/editing-operations: tìm bỏ qua dấu phải là tùy chọn bật thêm | `workbook-model-and-editing` |
| RT-EDIT-06 | Cao | Dán giá trị và edit.fill bỏ qua ràng buộc dữ liệu kiểu chặn | `add-checkbox-and-dropdown` |
| RT-EDIT-07 | Cao | Cắt xoá nguồn ngay; dán xong công thức tham chiếu vẫn trỏ ô cũ | `add-paste-special` |
| RT-EDIT-15 | Cao | Bỏ bảo vệ sổ tính với mật khẩu sai vẫn thành công | `add-threaded-comments-and-sheet-protection` |
| RT-EDIT-21 | Cao | Chèn hàng/cột khi hàng/cột cuối lưới có dữ liệu làm mất dữ liệu không báo | `add-row-column-insert-delete` |
| RT-EDIT-27 | Cao | Kiểm tra chính tả báo sai từ tiếng Việt đúng ("Minh", "nay", "trời", "đẹp") | `add-spelling-and-accessibility-checks` |
| RT-X-01 | Cao | Không lưu được XLSX khi sổ có ô ở xa (A1 và XFD1048576 hoặc Z100000): báo "2000000 cells in dense import rectangle", không ghi tệp. Trùng FILE-01, EDIT-01, CALC OUT-01 | `file-formats-print-and-export` |
| RT-X-02 | Cao | Đổi sang en-US nhưng ô vẫn đọc số/ngày theo vi-VN (8.5 thành văn bản, SUM ra sai). Trùng CALC-02, FILE-02 | `locale-and-number-formats` |
| RT-X-03 | Cao | Giá trị giờ không kèm ngày (serial < 1) hiển thị trống, ví dụ 12:30. Trùng CALC-23, EDIT-02 | `locale-and-number-formats` |
| RT-X-04 | Cao | Lưu XLSX âm thầm bỏ ràng buộc dữ liệu và cố định/chia khung, thu phóng, đường lưới; mở lại nhập được giá trị sai. Trùng FILE-13, EDIT-05, EDIT-31 | `file-formats-print-and-export` |

## Lỗi Trung bình và Thấp

| Mã | Mức | Lỗi | Change |
|---|---|---|---|
| RT-ANA-10 | Trung bình | Ảnh nền trang tính không được lưu | `add-sheet-background-image` |
| RT-ANA-11 | Trung bình | Pivot tính ô lỗi như số 0 (trung bình 2,5) | `add-pivot-tables` |
| RT-ANA-12 | Trung bình | Pivot hiện 0 ở ô không có bản ghi | `add-pivot-tables` |
| RT-ANA-13 | Trung bình | Trường văn bản ở vùng giá trị mặc định Tổng (ra 0) thay vì Đếm | `add-pivot-tables` |
| RT-ANA-14 | Trung bình | Pivot thiếu hàm stdev, var, product, count numbers | `add-pivot-tables` |
| RT-ANA-15 | Trung bình | Bộ lọc pivot sai bị bỏ qua mà vẫn báo done | `add-pivot-tables` |
| RT-ANA-16 | Trung bình | Tổng phụ trên 10 000 dòng chưa sắp xếp mất 475 giây | `add-auto-filter-and-outline` |
| RT-ANA-17 | Trung bình | automate.stopAction được nhận như một dòng trong kịch bản | `automation-cli-mcp-and-sandbox` |
| RT-ANA-18 | Trung bình | Macro và kịch bản lệnh không chạy được ngoài giao diện (spec yêu cầu chạy headless) | `automation-cli-mcp-and-sandbox` |
| RT-ANA-19 | Trung bình | Hướng dẫn sử dụng §5.11 nói thẻ Thiết kế bảng thêm được slicer, nhưng Slicer/Timeline trả unsupported; sửa tài liệu ở PR riêng | `add-vietnamese-user-guide` |
| RT-ANA-20 | Trung bình | Thiếu biểu đồ bubble, stock, histogram, box, treemap; lệnh báo failed thay vì unsupported | `add-charts-and-sparklines` |
| RT-ANA-21 | Trung bình | Lệnh tạo đối tượng không trả id; không có lệnh liệt kê/đọc đối tượng | `charts-and-visual-objects` |
| RT-ANA-22 | Trung bình | Hợp nhất ép chữ thành 0, không báo ô bị bỏ qua | `pivot-tables-and-analysis` |
| RT-ANA-25 | Trung bình | Bộ giải không báo giá trị mục tiêu; mô hình không lưu cùng sổ | `add-what-if-and-solver-tools` |
| RT-CALC-08 | Trung bình | Lệnh Hàm tiếng Việt (formulas.vnFunction) liệt kê DOCSO, TACHTEN… thay vì VN.*, =DOCSO() ra #NAME? | `vietnamese-language-features` |
| RT-CALC-09 | Trung bình | Báo "Tính lặp: Bật" nhưng vòng tham chiếu vẫn #CALC!; XLSX không ghi iterate | `formula-engine` |
| RT-CALC-10 | Trung bình | Ngày dạng văn bản "17/02/2026" không ép kiểu: DATEVALUE, YEAR ra #VALUE! | `locale-and-number-formats` |
| RT-CALC-11 | Trung bình | SORT xếp theo mã Unicode, không theo thứ tự tiếng Việt (Dê, Ân, Ăn) | `locale-and-number-formats` |
| RT-CALC-12 | Trung bình | Số chuyển thành văn bản dùng dấu en-US: ="x"&1,5 ra x1.5; FIXED, DOLLAR, TEXT sai | `locale-and-number-formats` |
| RT-CALC-17 | Trung bình | Tên vùng không kèm tên trang dùng ở trang khác ra #CALC!; XLSX lưu không kèm tên trang | `workbook-model-and-editing` |
| RT-CALC-22 | Trung bình | Mã định dạng #,##0 [$₫-42A] bị từ chối | `locale-and-number-formats` |
| RT-CI-03 | Trung bình | Kiểm tra reachability đỏ với automation.script và history.versionRestore. Giao diện có đường gọi (crates/ui/src/shell.rs:1867 mở cửa sổ Kịch bản lệnh; shell.rs:3152 nút khôi phục trong Lịch sử phiên bản) nhưng xtask không nhận ra và không có lý do miễn | `runnable-shell-and-feature-reachability` |
| RT-CI-04 | Trung bình | i18n-report đỏ: 10 chuỗi thiếu bản vi-VN, 330 chuỗi giao diện viết cứng ngoài t!, 24 mục catalogue thừa | `locale-and-number-formats` |
| RT-EDIT-09 | Trung bình | Dán sai kích thước (3×1 vào 2×1) vẫn ghi | `add-paste-special` |
| RT-EDIT-10 | Trung bình | Dán tạo #REF! không cảnh báo | `add-paste-special` |
| RT-EDIT-11 | Trung bình | Sao chép/dán không mang ghi chú, bình luận | `add-paste-special` |
| RT-EDIT-12 | Trung bình | Điền nhanh không báo dòng chưa điền được | `add-flash-fill-and-text-to-columns` |
| RT-EDIT-14 | Trung bình | Ô chọn trên ô có số hiển thị "c0eckbox" | `add-checkbox-and-dropdown` |
| RT-EDIT-16 | Trung bình | Bảo vệ sổ tính không được lưu vào tệp | `add-threaded-comments-and-sheet-protection` |
| RT-EDIT-17 | Trung bình | Gộp ô âm thầm xoá dữ liệu các ô bị gộp | `add-merge-alignment-and-borders` |
| RT-EDIT-18 | Trung bình | Kiểu ô tự đặt mất sau khi lưu; định nghĩa lại không cập nhật ô đang dùng | `add-conditional-formatting-and-styles` |
| RT-EDIT-20 | Trung bình | Vùng ràng buộc dữ liệu không dịch khi chèn hàng | `add-checkbox-and-dropdown` |
| RT-EDIT-22 | Trung bình | Trang ẩn ở vị trí đầu bị lưu thành trang hiện | `workbook-model-and-editing` |
| RT-EDIT-24 | Trung bình | Gõ ngay dưới bảng không tự mở rộng bảng | `add-tables-and-design-tab` |
| RT-EDIT-26 | Trung bình | Xoá hết hàng dữ liệu thì bảng hỏng, công thức ra #REF! | `add-tables-and-design-tab` |
| RT-EDIT-28 | Trung bình | Lệnh Dịch trả nguyên văn mà vẫn báo thành công | `add-spelling-and-accessibility-checks` |
| RT-EDIT-29 | Trung bình | Bộ lọc không được lưu; mở lại clearFilter báo done nhưng hàng vẫn ẩn | `add-auto-filter-and-outline` |
| RT-FILE-06 | Trung bình | importCsv nhập ngày thành số sê-ri, mất định dạng ngày | `file-formats-print-and-export` |
| RT-FILE-14 | Trung bình | setHeaderFooter nhận đầu trang > 255 ký tự, sau đó không lưu được XLSX | `file-formats-print-and-export` |
| RT-X-05 | Trung bình | Thông báo lỗi lẫn tiếng Anh (địa chỉ ô, Zip, tên trang, lỗi hệ điều hành, "Invalid formula at position N", khôi phục). Gộp CALC-13, FILE-03/04/05/09, EDIT-33, ANA-26, quét lệnh | `foundation-core-and-command-model` |
| RT-X-06 | Trung bình | CLI --json: lỗi tham số in văn bản thường ra stderr, dừng cả kịch bản và không in kết quả các dòng trước; cảnh báo vẫn exit 0, không hỗ trợ exit 1 (trái spec mã thoát). Gộp FILE-09, ANA-27 | `automation-cli-mcp-and-sandbox` |
| RT-X-07 | Trung bình | Bảng, bình luận luồng, biểu đồ, pivot, sparkline, đối tượng, phiên bản, mật khẩu bảo vệ chỉ lưu thành JSON trong tên ẩn _vc_*; Excel không thấy; listNames hiện _vc_versions. Gộp FILE-08, ANA-09 | `file-formats-print-and-export` |
| RT-X-08 | Trung bình | Vùng cả cột (B:B, A:A) và vùng nhiều khối (A1:A2,C1:C2) bị từ chối ở định dạng, thống kê, biểu đồ, chọn vùng. Gộp EDIT-34, EDIT-35, ANA-32, ANA-35 | `workbook-model-and-editing` |
| RT-ANA-23 | Thấp | Điền nhanh, tách cột chỉ báo "Đã hoàn tất", không nêu số ô | `add-flash-fill-and-text-to-columns` |
| RT-ANA-24 | Thấp | Dò tìm mục tiêu không nêu giá trị gần nhất khi không đạt | `add-what-if-and-solver-tools` |
| RT-ANA-28 | Thấp | Không kiểm tra neo, tên biểu tượng, kiểu WordArt, errorBar âm | `charts-and-visual-objects` |
| RT-ANA-29 | Thấp | Thao tác không làm gì vẫn báo thành công; sparkline không báo vùng rỗng | `charts-and-visual-objects` |
| RT-ANA-30 | Thấp | Lỗi chính tả "giự", dấu chấm thập phân trong câu tiếng Việt, mean=0 khi không có số | `pivot-tables-and-analysis` |
| RT-ANA-31 | Thấp | Trang dự báo mất định dạng ngày | `add-forecast-seasonality` |
| RT-ANA-34 | Thấp | Pivot không nhận tên bảng làm nguồn | `add-pivot-tables` |
| RT-CALC-14 | Thấp | =ROUND() thiếu đối số được nhận khi nhập rồi ra #VALUE! | `formula-engine` |
| RT-CALC-15 | Thấp | Mảng tràn bị chặn nhưng lệnh vẫn "done", không nêu ô cản | `formula-engine` |
| RT-CALC-16 | Thấp | row.delete không báo công thức nào thành #REF! | `add-row-column-insert-delete` |
| RT-CALC-18 | Thấp | CLI không có lệnh mô tả/tìm hàm | `automation-cli-mcp-and-sandbox` |
| RT-CALC-19 | Thấp | 15 nhãn lệnh formulas.* còn tiếng Anh | `locale-and-number-formats` |
| RT-CALC-20 | Thấp | Cửa sổ theo dõi hiện 4.640000000000001 và công thức kiểu en-US ở vi-VN | `formula-auditing-and-view-modes` |
| RT-CALC-21 | Thấp | Cảnh báo tham chiếu vòng chỉ nêu một ô | `formula-engine` |
| RT-CALC-24 | Thấp | Chế độ thủ công: công thức mới nhập hiển thị trống đến khi F9 | `formula-engine` |
| RT-CALC-25 | Thấp | =DATE(…), =NOW() không tự nhận định dạng ngày | `locale-and-number-formats` |
| RT-EDIT-19 | Thấp | Danh sách quy tắc CF thiếu ưu tiên, stopIfTrue, hiệu ứng | `add-conditional-formatting-and-styles` |
| RT-EDIT-23 | Thấp | Tiêu đề trùng tự đổi thành "Số lượng2" không báo | `add-tables-and-design-tab` |
| RT-EDIT-25 | Thấp | convertToRange không báo số công thức đã viết lại | `add-tables-and-design-tab` |
| RT-EDIT-30 | Thấp | Lệnh lọc trên trang chưa có bộ lọc báo done mà không làm gì | `add-auto-filter-and-outline` |
| RT-EDIT-32 | Thấp | view.zoom, view.gridlines tạo bước hoàn tác | `add-freeze-panes-split-and-zoom` |
| RT-FILE-07 | Thấp | Mẫu Danh sách lớp lưu ngày sinh dạng văn bản | `file-formats-print-and-export` |
| RT-FILE-10 | Thấp | Danh sách khôi phục đặt tên sổ là "Unsaved workbook" (tiếng Anh) | `file-formats-print-and-export` |
| RT-FILE-11 | Thấp | Tỷ lệ in dùng dấu chấm thập phân ở vi-VN ("100.00%") | `file-formats-print-and-export` |
| RT-FILE-12 | Thấp | Trường đường dẫn &Z ở đầu/chân trang in rỗng hoặc tương đối | `file-formats-print-and-export` |
| RT-GUI-02 | Thấp | Ctrl+; nhập ngày vào cột độ rộng mặc định hiện #####, cột không tự giãn | `add-everyday-keyboard-shortcuts` |
| RT-X-09 | Thấp | list --json không liệt kê giá trị hợp lệ của tham số kiểu choice. Gộp ANA-33 và GAP mảng chỉnh sửa | `automation-cli-mcp-and-sandbox` |

## Phần chạy tốt

- Nhập CSV với 7 bảng mã (UTF-8 có/không BOM, UTF-16LE/BE, Windows-1258, TCVN3, VNI), xuất rồi nhập
  lại giống từng byte; nhận dạng tệp theo nội dung; mã thoát riêng cho tệp hỏng/không hỗ trợ/mã hoá.
- Khôi phục bản chưa lưu; phân trang in và PDF (chữ Việt trích được, xuất lặp lại giống từng byte).
- 300 công thức vi-VN thuộc các nhóm toán, thống kê, logic, văn bản, ngày, tra cứu, tài chính, LET/LAMBDA,
  mảng; mọi ca tham chiếu VN.WORDS/NAME/LUNAR/SOLAR; mảng tràn; chế độ tính thủ công và F9.
- Điều chỉnh tham chiếu ô khi điền, sao chép, chèn/xoá hàng cột, đổi tên/xoá trang.
- Sắp xếp theo thứ tự tiếng Việt (An < Ánh < Ăn < Ân, D < Đ); dán đặc biệt; điền dãy; định dạng và CF
  (lưu rồi mở lại); thao tác trang tính; hoàn tác/làm lại của hầu hết lệnh.
- Giao diện: gõ `8,5`, công thức `=SUM`, chữ có dấu, `VN.WORDS`, `VN.LUNAR`, Ctrl+B hiển thị đúng
  ([ảnh](gui/nhap-lieu.png)).

## NOT RUN và giới hạn

- **Không ghi thành lỗi:** mở lại XLSX do VietCell lưu vẫn báo "Chỉ nhập giá trị ô và định dạng cơ bản"
  và bắt xác nhận chuyển đổi khi lưu ([ảnh](gui/luu-xac-nhan-chuyen-doi.png)). `docs/demo-progress.md`
  mô tả đây là hành vi có chủ đích; phần dữ liệu mất thật đã nằm ở RT-X-04 và RT-X-07.

- **AI thật** (`assist.*`, M-50..M-54): không dùng API key.
- **In ra máy in thật** (`print.submit`), **chia sẻ** (`collab.share`): không chạy.
- **Giao diện:** checklist `qa/MANUAL_TEST_CHECKLIST.md` chỉ chạy M-31 và một phần M-20, M-30
  (lưới chỉ hiện đầu chuỗi VN.WORDS; toàn văn kiểm bằng CLI). M-01 không chạy vì luôn mở kèm tệp. Kiểm thử GUI tự động dừng khi cửa sổ VietCell mất focus; các bước sau đó NOT RUN, gồm
  giao diện tối, đổi cỡ cửa sổ, gợi ý hàm và hộp thoại Chèn hàm.
- **Không mở bằng Excel/LibreOffice**, nên khả năng tương thích (RT-X-07) mới dựa trên đọc XML.
- **XLSB:** không có tệp mẫu. **TCVN3/VNI:** mẫu tự dựng, chưa đối chiếu toàn bộ bảng mã.
- **Độ phủ code:** không đo.

## Ảnh hưởng ngoài thư mục kiểm thử

`history.versionSave` ghi vào `%LOCALAPPDATA%\VietCell\versions` thật. Biến `VIETCELL_RECOVERY_DIR`
không cách ly được kho này, nên các lượt chạy giao diện, quét lệnh và agent đã tạo 7 thư mục phiên bản lúc 12:08–12:36
ngày 21/12/2026. Agent tệp đã xoá 2 thư mục do chính nó tạo. Ngoài ra còn 1 tệp `.lock` lúc 11:43 trong
kho khôi phục. Ngày 21/12/2026, sau khi kiểm tra nội dung là dữ liệu kiểm thử (tên giả), agent đã xoá 7 thư mục và tệp `.lock` này. Kiểm thử sau nên đặt thêm
`LOCALAPPDATA`/`APPDATA` vào thư mục tạm.

## Cách chạy lại

```powershell
powershell -File qa\run_all.ps1                     # test tự động
.\vietcell-cli.exe list --json > cmds.json
$env:VC_CLI = (Resolve-Path .\vietcell-cli.exe); $env:VC_CMDS = 'cmds.json'; $env:VC_WORK = "$env:TEMP\vc-sweep"
python qa\retest-2026-12-21\sweep\sweep.py         # kết quả lần này: sweep\sweep-results.csv
```

Các kịch bản tái hiện nằm trong `repro/`. Mỗi tệp `.vcs`/`.txt` chạy bằng
`vietcell-cli script --json`, thêm dòng `file.new` ở đầu nếu tệp chưa có.
Đường dẫn máy đã được thay bằng `<WORK>`, `<REPO>`.
