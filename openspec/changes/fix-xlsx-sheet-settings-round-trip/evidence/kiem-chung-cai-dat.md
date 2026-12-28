# Bằng chứng: kiểm chứng sau cài đặt

- Ngày: 2026-12-28
- Change: `fix-xlsx-sheet-settings-round-trip` (RT-X-04, RT-ANA-07)
- Người thực hiện: agent cài đặt
- Trạng thái: **tạm thời (provisional), bằng chứng của agent**. Đây không phải QA độc lập.
  Agent kiểm thử độc lập (task 3.3) và người duyệt vẫn phải xem lại.
- Commit được kiểm chứng: `5334471` (mã), `ccdd306` (tài liệu), nhánh
  `fix-xlsx-sheet-settings-round-trip`.

## Đã thay đổi gì

### Lớp tệp (`crates/io`)

- `lib.rs`: `FileLayout` có thêm `validations: Vec<FileValidation>`, `view: FileSheetView`,
  `outline: FileOutline`. `FileValidationRule` gồm danh sách, vùng cùng trang, số nguyên, số
  thập phân, ngày, giờ, độ dài chuỗi, công thức. `FileOutline` lưu cấp (0–7) và cờ thu gọn
  của từng hàng/cột, cùng `summary_below`/`summary_right`.
- `sheet_settings.rs` (mới):
  - Đọc `<dataValidations>`, `<sheetView>` đầu tiên (`zoomScale`, `showGridLines`,
    `showRowColHeaders`, `<pane>`), `<outlinePr>`, `outlineLevel`/`collapsed` trên `<row>`/`<col>`.
  - `showDropDown="1"` đọc thành *ẩn* mũi tên.
  - Phần tử không hiểu được thì bỏ qua và thêm cảnh báo `Unreadable`, vị trí dạng `Trang!D2:D5`
    hoặc `Trang!7:7`. Gồm: kiểu lạ, toán tử không biểu diễn được, cận không phải số, danh sách
    lấy từ trang khác, cấp phân cấp không phải số 0–7. Các phần khác của tệp vẫn mở.
  - Ghi `<dataValidations>` bằng XML của dự án, chèn đúng vị trí theo thứ tự lược đồ (sau
    `conditionalFormatting`, trước `hyperlinks`/`pageMargins`…). Quy tắc không ghi được (mục
    danh sách có dấu phẩy, danh sách dài hơn 255 ký tự) bị bỏ ra và báo `Loss` có tên trang và
    vùng. Tiêu đề dài hơn 32 ký tự và nội dung dài hơn 255 ký tự bị cắt ngắn, cũng báo `Loss`.
- `layout.rs`:
  - Ghi cố định khung, thu phóng, đường lưới qua `rust_xlsxwriter`.
  - Cấp phân cấp ghi qua `group_rows`/`group_columns`, mỗi lần một cấp, để thư viện ghi đủ
    hàng/cột.
  - Khi vá gói: thêm `showRowColHeaders="0"` vào `<sheetView>`, đặt `collapsed` và
    `outlineLevel` đúng trên `<row>`/`<col>`, đặt `outlineLevelRow/Col` trên `<sheetFormatPr>`.
    `<col>` gộp được tách khi các cột khác nhau.
- `spreadsheet.rs`: thêm `write_reporting` trả kèm danh sách mất dữ liệu. `write` gọi nó. Cảnh
  báo đọc của các thiết lập được đưa vào kết quả mở.
- `package.rs`: bỏ `dataValidations` khỏi danh sách "phần không mô hình hoá".

### Chuyển đổi mô hình ↔ tệp (`crates/engine/src/cmd/file.rs`, `file/sheet_settings.rs` mới)

- Ràng buộc: chuyển hai chiều. Công thức tự đặt ghi ở dạng trao đổi (`text_to_file`), đọc lại
  bằng `from_file` rồi thêm `=`. `message.authored` = có tiêu đề hoặc nội dung lỗi.
- Khung nhìn: `freeze`, `view_zoom`, `show_gridlines`, `show_headings`.
- Phân cấp:
  - Khi lưu: cấp của một dòng là số nhóm chứa dòng đó. Nhóm thu gọn đánh dấu `collapsed` ở dòng
    tổng (dòng sau nhóm nếu tổng ở dưới/phải, dòng trước nhóm nếu tổng ở trên/trái).
  - Khi mở: dựng lại nhóm từ các dải dòng liên tiếp có cấp ≥ k (k = 1..7). Dòng ẩn nằm trong
    nhóm thu gọn được ẩn kiểu `ByFilter`, như lệnh thu gọn, để lệnh mở rộng vẫn hiện được dòng.
  - Báo mất dữ liệu khi lưu nếu nhóm liền kề hoặc chồng một phần bị gộp, nhóm sâu hơn 7 cấp,
    hoặc nhóm phủ hơn 100 000 dòng.
- `file.save`/`file.saveAs` đưa các cảnh báo mất dữ liệu (từ bước chuyển đổi và bộ ghi) vào kết
  quả lưu.
- `crates/i18n/locales/vi-VN.toml`: thêm bản dịch cho 7 cảnh báo mới.

### Test và tài liệu

- `crates/io/tests/sheet_settings.rs` (mới, test của agent cài đặt):
  - Kiểm XML ghi ra: vị trí `<dataValidations>`, `showRowColHeaders`, `pane`, `outlinePr`,
    `outlineLevelRow/Col`.
  - Đọc lại cho đúng mô hình tệp; trang thứ hai không bị lẫn thiết lập; hai lần ghi giống nhau
    từng byte.
  - Quy tắc không ghi được thì báo `Loss`.
- Unit test trong `crates/io/src/sheet_settings.rs` và `crates/engine/src/cmd/file/sheet_settings.rs`.
- `docs/file-formats.md`, `docs/huong-dan-su-dung/README.md`: cập nhật những gì được lưu và
  những trường hợp còn báo mất dữ liệu. Bộ lọc tự động vẫn ghi là "Mất".

Không sửa tệp scenario test độc lập. SHA-256 trước và sau:
`827d4f37f0cb5a827c9bdc6d701d9f35482ebc49d027a8a3013363d33ad0f1d6`. Không sửa test có sẵn nào.

## Lệnh đã chạy và kết quả

Tất cả dùng `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-xlsx`, Windows.

| Lệnh | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test xlsx_sheet_settings_round_trip_scenarios` | `13 passed; 0 failed` (trước cài đặt: 2 passed, 11 failed) |
| `cargo test -p vietcell-io -p vietcell-engine --no-fail-fast` | 70 tệp kết quả, tổng `677 passed; 0 failed; 0 ignored`, exit 0 |
| `cargo test -p vietcell-i18n` | `42 + 12 + 1 passed; 0 failed` |
| `cargo fmt --all --check` | sạch |
| `cargo clippy --workspace --all-targets -- -D warnings` | sạch, exit 0 |
| `cargo xtask i18n-report` | 7 khoá mới đều có bản dịch vi-VN. Lệnh vẫn exit 1 vì các mục có sẵn trên nhánh (10 khoá thiếu bản dịch có dấu `"` thoát, 330 chuỗi viết cứng ở `crates/ui`), không do change này |
| `sha256sum crates/engine/tests/xlsx_sheet_settings_round_trip_scenarios.rs` | không đổi |

### Chạy lại bước tái hiện bằng CLI (task 3.2)

CLI: `target/wt-xlsx/debug/vietcell-cli.exe script --json`. Thư mục làm việc tạm nằm ngoài repo.

- **RT-ANA-07**: chạy `qa/retest-2026-12-21/repro/phan-tich/R04.vcs` (thêm `file.new` ở đầu).
  - Tệp `R04.xlsx` có `<row hidden="1" outlineLevel="1">` cho hàng 2–3, `<row collapsed="1" r="4">`
    và `outlineLevelRow="1"`.
  - Phiên mới `file.open path=R04.xlsx` rồi `data.showDetail rows=2:3` trả `done`, tức nhóm còn
    sau khi mở lại.
- **RT-X-04, phần khung**: chạy `qa/retest-2026-12-21/repro/tep/X01.vcs`.
  - `x01.xlsx` có `<pane ySplit="1" … state="frozen"/>`.
  - Mở lại ở phiên mới, sửa một ô, lưu `x01c.xlsx`: khung cố định vẫn còn.
- **RT-X-04, phần ràng buộc/thu phóng/lưới/tiêu đề**: thư mục `repro/` không có kịch bản cho
  phần này, nên agent dùng kịch bản tạm theo mô tả lỗi:
  - Ràng buộc số nguyên 1–10 (chặn) ở B2:B10 và danh sách `Có,Không` (chặn) ở C2:C10.
  - Cố định tại C4, thu phóng 135%, tắt đường lưới, tắt tiêu đề, nhóm hàng 2:3 và thu gọn.
  - Lưu `rt.xlsx`. Phiên mới mở lại và thử ba lần nhập:
    - `cell.set B3=11`: **bị chặn** ("Giá trị không nằm trong danh sách hoặc quy tắc cho phép").
    - `cell.set C3="Có lẽ"`: **bị chặn**.
    - `cell.set B3=7`: `done`.
  - Mở lại, sửa, lưu `rt2.xlsx`: vẫn còn `showGridLines="0" showRowColHeaders="0"
    zoomScale="135"`, `pane xSplit="2" ySplit="3" state="frozen"`, hai ràng buộc, nhóm thu gọn.

## Agent đã chọn, PIC cần xác nhận

1. **Thông tin phân cấp nằm trong `FileLayout.outline`, không nằm trên `FileLine`** (design ghi
   "trên `FileLine`"). Lý do: thêm trường vào `FileLine` buộc sửa struct literal trong test có
   sẵn (`crates/io/tests/exchange.rs`, `crates/engine/tests/text_export.rs`). Đặt riêng thì
   không đụng test nào. Ý nghĩa vẫn như design: tệp lưu cấp từng dòng.
2. **`<dataValidations>` do dự án tự ghi XML, không dùng `DataValidation` của
   `rust_xlsxwriter`.** API của thư viện không biểu diễn đúng được:
   - cận ngày dạng số sê-ri (đòi `ExcelDateTime`);
   - quy tắc không có cận;
   - công thức giữ nguyên văn bản;
   - cờ `showInputMessage`/mũi tên độc lập với nội dung.
   
   Thư viện còn trả lỗi làm hỏng cả lần lưu khi chữ quá dài. Design cho phép vá XML khi API
   không biểu diễn được. Cố định khung, thu phóng, đường lưới, nhóm và vị trí hàng tổng vẫn dùng
   API của thư viện.
3. **Quy tắc số/ngày/giờ/độ dài không có cận nào** được ghi chỉ có `type`, không có
   `operator`/`formula1` (hợp lệ theo lược đồ, `formula1` là tuỳ chọn). Chưa kiểm Excel xử lý
   thế nào vì không mở bằng Excel.
4. **Công thức tự đặt luôn có `=` ở đầu khi mở**, vì lệnh `data.validation` lưu công thức như
   người dùng gõ (`=A2>0`). Công thức không có `=` trước khi lưu sẽ có `=` sau khi mở lại.
   Công thức sai cú pháp trong quy tắc công thức được giữ nguyên văn bản, như công thức ô (mô
   hình chưa thực thi quy tắc công thức). Bỏ qua kèm cảnh báo chỉ áp dụng cho cận không phải số
   và kiểu/toán tử lạ.
5. **Ràng buộc tắt thông báo lỗi (`showErrorMessage` vắng hoặc `0`)** mở thành kiểu Thông tin
   (Information), vì Excel nhận mọi giá trị khi tắt thông báo. Mô hình không có cờ "không thực
   thi".
6. **Toán tử:**
   - `greaterThan`/`lessThan` đổi được chính xác chỉ với số nguyên và độ dài chuỗi (±1).
   - Với số thập phân, ngày, giờ thì chúng bị bỏ qua kèm cảnh báo, cùng `notBetween`/`notEqual`.
   - `type="none"` (chỉ có lời nhắc) cũng bị bỏ qua kèm cảnh báo, vì mô hình không có kiểu này.
7. **Nguồn danh sách là vùng**: ghi dạng tuyệt đối `$H$1:$H$3`. Khi đọc thì bỏ `$`, nên dấu
   tuyệt đối người dùng gõ không được giữ. Vùng sang trang khác bị bỏ qua kèm cảnh báo.
8. **Khung chia (`state="split"`, đơn vị twip)** mở thành khung cố định tại ô đầu của khung dưới
   phải (`topLeftCell`). Nếu thiếu `topLeftCell` thì không cố định. Mô hình coi chia khung là
   cố định khung.
9. **Dòng ẩn trong nhóm thu gọn khi mở** được ẩn kiểu `ByFilter` (như lệnh thu gọn), không phải
   `ByHand`, để "Hiện chi tiết" vẫn hoạt động sau khi mở lại.
10. **Nhóm có dòng tổng nằm ngoài trang** (ví dụ nhóm bắt đầu ở hàng 1 khi tổng ở trên) không có
    chỗ đặt cờ `collapsed`. Khi mở, nhóm đó được coi là thu gọn nếu mọi dòng của nó đều ẩn.
11. **Cảnh báo khi lưu XLSX lấy từ `write_reporting`.** `spreadsheet::write` (dùng cho bản chụp
    phiên bản trong `collab_extra` và nhiều test) vẫn bỏ qua danh sách này.
12. **Vị trí trong cảnh báo** viết `Trang!vùng` không có dấu nháy, theo mẫu cảnh báo có sẵn
    (`Bảng điểm!$A$1`).

## Còn lại, chưa làm

- 1.1: PIC đọc scenario test, chưa ghi nhận ở đây.
- 3.3: agent kiểm thử độc lập chạy trên bản build và viết `test-report.md`.
- 3.4: cập nhật `defects.csv`, `changes.csv`, `tests.csv`, `daily.csv`. Phiên điều phối làm.
- Chưa mở tệp bằng Excel/LibreOffice. Tương thích với ứng dụng khác mới dựa trên đọc XML và
  lược đồ.
- Chưa kiểm GUI bằng tay.
