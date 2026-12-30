# Design

## Bối cảnh

- Cờ `Workbook::protect_workbook: bool` đã có trong mô hình; lệnh `review.protectWorkbook` kiểm
  mật khẩu bằng băm lưu trong tên ẩn `_vc_bookpw`. Tên ẩn này đã đi qua `export_book`/`import_book`
  như mọi tên khác, nên chỉ còn thiếu cờ.
- `rust_xlsxwriter` 0.105 không có API cho `workbookProtection` (chỉ có `Worksheet::protect*`).
- `spreadsheet::write` đã viết lại `xl/workbook.xml` sau khi thư viện ghi xong
  (`patch_package`: chèn `definedNames`, thêm `date1904`). Chèn `workbookProtection` theo cùng cách.

## Cách làm

1. `crates/io/src/lib.rs`: thêm `pub protect_structure: bool` vào `FileWorkbook` (mặc định `false`).
   Cập nhật các nơi dựng `FileWorkbook` (ODS, XLS, CSV, test).
2. Ghi (`patch_package`):
   - Điều kiện viết lại `xl/workbook.xml` thêm `|| book.protect_structure`.
   - Khi gặp phần tử đầu tiên sau `workbookPr` theo thứ tự lược đồ CT_Workbook (`bookViews`, hoặc
     `sheets` nếu không có `bookViews`), chèn `<workbookProtection lockStructure="1"/>` một lần.
     Thứ tự lược đồ: `fileVersion`, `fileSharing`, `workbookPr`, `workbookProtection`, `bookViews`,
     `sheets`… Ghi sai thứ tự thì Excel báo tệp hỏng.
3. Đọc: trong phần đọc `xl/workbook.xml` (`array_metadata::read`), gặp `workbookProtection` thì
   `protect_structure = lockStructure ∈ {"1", "true"}`; đưa vào `ReadResult.workbook`.
4. Engine: `export_book` đặt `protect_structure = book.protect_workbook`; `import_book` đặt
   `book.protect_workbook = file.protect_structure`. Không đổi `_vc_bookpw`.

## Kiểm thử

- Scenario test bằng lệnh: bật bảo vệ có/không mật khẩu, `file.saveAs`, `file.open`, thử
  `sheet.add`, `review.protectWorkbook on=false` với mật khẩu sai/đúng.
- Đọc `xl/workbook.xml` của tệp đã lưu: có đúng một `workbookProtection lockStructure="1"`, đứng
  trước `bookViews`/`sheets`; không phần nào của gói chứa mật khẩu rõ.
- Test `crates/io`: đọc một `workbook.xml` mẫu có `<workbookProtection lockStructure="1"
  workbookPassword="CC3D"/>` (kiểu Excel ghi) ra `protect_structure = true`.

## Rủi ro

- Thứ tự phần tử trong `workbook.xml` phải đúng lược đồ; test kiểm vị trí.
