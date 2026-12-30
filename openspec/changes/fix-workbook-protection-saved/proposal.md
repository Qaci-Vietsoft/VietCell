# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **bảo vệ sổ tính (cấu trúc) không được lưu vào tệp**
(RT-EDIT-16, mức Trung bình; ảnh hưởng TC_REV_05). Tái hiện
(`qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-16.txt`, rồi `repro-EDIT-16b.txt` trong phiên mới):

```
sheet.add name=Hai
review.protectWorkbook on=true password=xyz
file.saveAs path=wbp.xlsx
--- phiên mới
file.open path=wbp.xlsx
sheet.add name=Ba          -> done (đáng ra bị từ chối)
```

`xl/workbook.xml` không có `workbookProtection`. Trong phiên làm việc, bảo vệ sổ tính chặn đúng
thêm/đổi tên/xoá/chép/chuyển/ẩn trang (S51 đạt); chỉ phần lưu bị thiếu.

Spec `model/workbook-structure`, requirement "Protection restricts edits without providing
security", yêu cầu bảo vệ sổ tính hạn chế thay đổi cấu trúc; spec `io/spreadsheet-package` yêu cầu
mọi thứ mô hình mang theo được lưu và mở lại. Nguyên nhân:

- Mô hình giữ cờ `Workbook::protect_workbook` (`crates/model/src/workbook.rs`), lệnh
  `review.protectWorkbook` (`crates/engine/src/cmd/review_protect.rs::protect_workbook`) bật cờ này
  và lưu băm mật khẩu vào tên ẩn `_vc_bookpw`.
- Mô hình tệp `FileWorkbook` (`crates/io/src/lib.rs`) không có chỗ cho cờ này; `export_book` và
  `import_book` (`crates/engine/src/cmd/file.rs`) không chuyển nó. Bảo vệ trang thì có
  (`FileLayout::protected`, ghi bằng `Worksheet::protect`, đọc `sheetProtection`).
- `rust_xlsxwriter` 0.105 không có hàm ghi `workbookProtection`; bộ đọc
  (`crates/io/src/array_metadata.rs::read`, phần đọc `xl/workbook.xml`) cũng không đọc phần tử này.

Vì vậy tên ẩn `_vc_bookpw` (băm mật khẩu) vẫn được lưu, còn cờ bảo vệ thì mất. Đây là lỗi cài đặt;
delta chỉ thêm scenario lưu rồi mở lại.

App: VietCell. Mã lỗi: RT-EDIT-16. PIC: HuyNV99. Nhánh: `fix-workbook-protection-saved`.

## What Changes

- Lưu XLSX ghi `<workbookProtection lockStructure="1"/>` vào `xl/workbook.xml` khi sổ đang được bảo
  vệ cấu trúc, đúng vị trí theo lược đồ (sau `workbookPr`, trước `bookViews`). Sổ không bảo vệ thì
  không ghi phần tử này.
- Mở XLSX đọc `workbookProtection`: `lockStructure` bật (`1` hoặc `true`) thì sổ mở ra ở trạng thái
  bảo vệ cấu trúc. Áp dụng cho cả tệp do ứng dụng khác ghi.
- Mật khẩu VietCell vẫn kiểm sau khi mở lại: băm mật khẩu tiếp tục nằm trong tên ẩn `_vc_bookpw`
  như hiện nay; tệp không chứa mật khẩu dạng rõ.
- Hướng dẫn sử dụng bỏ ghi chú "Bảo vệ sổ tính chưa được ghi vào tệp" (mục 5.8, bảng mất dữ liệu khi
  lưu, mục giới hạn).

Không **BREAKING**: tệp cũ không có `workbookProtection` mở như trước.

Ngoài phạm vi (không sửa ở đây):

- Ghi mật khẩu theo kiểu của Excel (`workbookPassword` hoặc `workbookHashValue`/`saltValue`) để Excel
  đòi mật khẩu; kiểm mật khẩu Excel khi mở tệp của ứng dụng khác.
- Khoá cửa sổ (`lockWindows`), khoá sửa đổi theo dõi (`lockRevision`): mô hình chưa có.
- Lưu sang ODS.
- Các phần khác chưa được lưu (bộ lọc, kiểu ô, ảnh nền…): change riêng.

## Agent đã chọn, PIC cần xác nhận

- Chỉ ghi `lockStructure="1"`, không ghi mật khẩu kiểu Excel. Hệ quả: mở tệp trong Excel thì cấu trúc
  vẫn được bảo vệ nhưng Excel cho bỏ bảo vệ mà không hỏi mật khẩu; trong VietCell mật khẩu vẫn được
  kiểm nhờ `_vc_bookpw`. Điều này khớp requirement "không phải tính năng bảo mật". Cách khác: lúc
  bật bảo vệ tính thêm băm kiểu Excel từ mật khẩu rõ và ghi `workbookPassword`; cần thêm dữ liệu vào
  `_vc_bookpw` và không áp được cho sổ đã bảo vệ trước khi sửa.
- Tệp của ứng dụng khác có `workbookProtection` kèm mật khẩu Excel: VietCell mở ở trạng thái bảo vệ;
  vì không có `_vc_bookpw`, bỏ bảo vệ trong VietCell không đòi mật khẩu. Cách này giống cách VietCell
  đang xử lý `sheetProtection` của ứng dụng khác.
- `lockWindows`, `lockRevision` trong tệp đọc vào bị bỏ qua, không cảnh báo.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/workbook-structure`: requirement "Protection restricts edits without providing security"
  thêm scenario bảo vệ sổ tính còn hiệu lực sau khi lưu XLSX rồi mở lại, mật khẩu vẫn được kiểm, và
  đọc bảo vệ cấu trúc từ tệp của ứng dụng khác; nội dung requirement giữ nguyên.

## Impact

- `crates/io/src/lib.rs`: thêm trường bảo vệ cấu trúc vào `FileWorkbook`.
- `crates/io/src/spreadsheet.rs::patch_package`: chèn `workbookProtection` khi viết lại
  `xl/workbook.xml`.
- `crates/io/src/array_metadata.rs::read` (hoặc nơi đọc `xl/workbook.xml`): đọc `workbookProtection`.
- `crates/engine/src/cmd/file.rs::export_book`, `import_book`: chuyển `protect_workbook`.
- Các chỗ khác dựng `FileWorkbook` (bộ đọc ODS, XLS, CSV, test) thêm giá trị mặc định.
- `docs/huong-dan-su-dung/README.md`: bỏ các ghi chú chưa lưu.
- Xung đột văn bản có thể có với PR #79 (`fix-xlsx-sheet-settings-round-trip`) và các change lưu XLSX
  khác vì cùng sửa `crates/io/src/lib.rs`, `spreadsheet.rs`, `cmd/file.rs`; phạm vi không chồng nhau.
