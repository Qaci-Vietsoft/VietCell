# Design

## Bối cảnh

- Ghi: `crates/io/src/spreadsheet.rs::write` dùng `rust_xlsxwriter` (=0.105.0). Mỗi trang gọi
  `notes::write_sheet`, `layout::write`, `conditional::write`, rồi ghi từng ô.
- Đọc: bộ đọc XML riêng (`quick_xml`) trong `crates/io/src/layout.rs`, `spreadsheet.rs` và
  `package.rs`. Hiện `package.rs` chỉ đánh dấu `dataValidations` là "phần không mô hình hoá", và
  không đọc `sheetView`/`pane` hay `outlineLevel`.
- Chuyển đổi: `crates/engine/src/cmd/file.rs` dựng `FileSheet` từ `Sheet` khi lưu và ngược lại
  khi mở. `FileSheet`/`FileLayout` (`crates/io/src/lib.rs`) chưa có trường cho các thuộc tính này,
  nên chúng mất ngay ở bước chuyển đổi.

## Quyết định

1. **Mô hình tệp.** Thêm vào `FileLayout`:
   - `validations: Vec<FileValidation>` (vùng, loại, toán tử/giới hạn, danh sách hoặc công thức,
     mức cảnh báo, thông báo lỗi, thông báo nhập, hiện mũi tên);
   - `view: FileSheetView` (điểm cố định khung, zoom, đường lưới, tiêu đề);
   - cấp phân cấp và cờ thu gọn trên `FileLine`, cùng `summary_below`/`summary_right`.

   `crates/io` không phụ thuộc mô hình engine, giống cách `FileConditional` đang làm.
2. **Ghi.** Dùng API sẵn có của `rust_xlsxwriter` cho ràng buộc dữ liệu, cố định khung, zoom, đường
   lưới và nhóm hàng/cột. Trước khi code, tra tài liệu đúng phiên bản 0.105 cho từng API.
   - Thuộc tính mà thư viện không ghi được (ví dụ ẩn tiêu đề hàng cột, nếu không có API) thì vá
     XML của trang sau khi thư viện ghi, theo cách dự án đang làm với phần khác. Nếu không vá được,
     báo mất dữ liệu đúng như requirement "Preservation that is impossible is reported as loss",
     **không** bỏ âm thầm.
   - Công thức trong ràng buộc ghi ở dạng trao đổi (dấu `,`), như công thức ô.
3. **Phân cấp.** Mô hình lưu nhóm `(start, end, collapsed)`; tệp lưu cấp của từng dòng.
   - Khi ghi: cấp của một dòng là số nhóm chứa dòng đó; nhóm thu gọn thì các dòng chi tiết ẩn và
     dòng tổng mang `collapsed`.
   - Khi đọc: dựng lại nhóm từ các dải dòng liên tiếp có cấp ≥ k, với k = 1..7.
   - Test lưu rồi mở lại phải cho đúng tập nhóm ban đầu.
4. **Đọc.** Đọc `<sheetViews>`/`<pane>`, `<sheetFormatPr outlineLevelRow/Col>`, `<sheetPr><outlinePr>`,
   `outlineLevel`/`collapsed` trên `<row>`/`<col>`, và `<dataValidations>`. Công thức ràng buộc đọc
   ở dạng trao đổi rồi chuyển sang dạng hiển thị theo locale như công thức ô. Phần tử hỏng thì bỏ
   qua và thêm cảnh báo vào kết quả mở, không trả lỗi cả tệp.
5. **Hai lần lưu giống từng byte:** ghi theo thứ tự cố định (theo trang, theo vùng), giữ đúng
   scenario "Two saves are byte-identical".

## Rủi ro

- `rust_xlsxwriter` có thể không hỗ trợ đủ một kiểu ràng buộc (ví dụ danh sách tham chiếu sang
  trang khác) hoặc giới hạn độ dài danh sách 255 ký tự. Khi đó báo mất dữ liệu có tên trang và
  vùng, và ghi vào `docs/file-formats.md`.
- Tệp cũ đã lưu thiếu các phần này: mở vẫn như trước, không có gì để khôi phục.
