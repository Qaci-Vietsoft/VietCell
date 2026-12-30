# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **kiểu ô (Cell Style) tự đặt mất sau khi lưu**, và **định
nghĩa lại một kiểu không cập nhật các ô đang dùng kiểu đó** (RT-EDIT-18, mức Trung bình; ảnh hưởng
TC_HOME_04). Tái hiện (`qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-18.txt`, rồi
`repro-EDIT-18b.txt` trong phiên mới):

```
cell.set cell=A1 text=a
selection.set cell=A1 range=A1
home.bold
home.newCellStyle name="Kiểu Việt" source=A1
file.saveAs path=ns18.xlsx
--- phiên mới
file.open path=ns18.xlsx
selection.set cell=C1 range=C1
home.cellStyle name="Kiểu Việt"   -> failed "Không tìm thấy kiểu ô"
```

XLSX chỉ có cellStyle `Normal`. Gọi lại `home.newCellStyle` cùng tên với ô nguồn khác thì định nghĩa
đổi, nhưng các ô đã áp kiểu đó giữ định dạng cũ.

Spec `model/styles-and-formatting`, requirement "Named cell styles apply and track", yêu cầu sổ giữ
các kiểu ô có tên và "Editing a named style SHALL update every cell using it"; spec
`io/spreadsheet-package` yêu cầu mọi thứ mô hình mang theo được lưu và mở lại. Nguyên nhân:

- **Mất khi lưu**: định nghĩa kiểu nằm trong `Workbook::cell_styles`
  (`crates/model/src/workbook.rs`), nhưng `FileWorkbook` không có chỗ chứa và
  `crates/engine/src/cmd/file.rs::export_book`/`import_book` không chuyển trường này. Các phần khác
  chưa có dạng gốc trong tệp (định dạng có điều kiện, luồng bình luận, bảng) được lưu trong tên ẩn
  (`cf_store`, `thread_store`, `table_store`); kiểu ô thì không.
- **Không cập nhật ô đang dùng**: `crates/engine/src/cmd/cf_styles.rs::cell_style` chép thuộc tính
  của kiểu vào một `Style` thường rồi gán cho ô; `Style` (`crates/core/src/style.rs`) không ghi ô
  dùng kiểu nào. `new_cell_style` khi gặp tên đã có chỉ thay định nghĩa trong `cell_styles`, không
  có cách nào tìm ra các ô đã áp kiểu.

Đây là lỗi cài đặt; delta thêm scenario lưu/mở lại và định nghĩa lại.

App: VietCell. Mã lỗi: RT-EDIT-18. PIC: HuyNV99. Nhánh: `fix-custom-cell-styles-persist`.

## What Changes

- Ô được áp kiểu ô có tên (`home.cellStyle`) **nhớ tên kiểu** đã áp. Định dạng trực tiếp sau đó
  (đậm, màu nền…) không xoá liên kết này.
- Định nghĩa lại một kiểu (`home.newCellStyle` với tên đã có) **cập nhật mọi ô đang dùng kiểu đó** ở
  mọi trang: nhóm thuộc tính (phông, nền, viền, căn lề, định dạng số, bảo vệ) nào của ô còn giống
  định nghĩa cũ thì nhận giá trị của định nghĩa mới; nhóm người dùng đã sửa riêng thì giữ. Ô không áp
  kiểu, dù trùng định dạng, không đổi. Định nghĩa lại là một bước hoàn tác.
- Lưu XLSX giữ **định nghĩa** các kiểu tự đặt (tên, kể cả tiếng Việt có dấu, và thuộc tính) và
  **liên kết** ô–kiểu; mở lại thì áp được kiểu, và định nghĩa lại vẫn cập nhật các ô đã áp trước khi
  lưu. Định dạng hiển thị của từng ô vẫn ghi như hiện nay nên ứng dụng khác thấy đúng định dạng.

Không **BREAKING**: tệp cũ không có dữ liệu kiểu tự đặt mở như trước.

Ngoài phạm vi (không sửa ở đây):

- Tên kiểu dựng sẵn tiếng Việt ("Tốt", "Tiêu đề"…) và tên hiển thị tiếng Việt trong thư viện kiểu
  (ghi chú thêm của RT-EDIT-18; scenario "Built-in style names are translated"): change riêng.
- Ghi kiểu tự đặt thành `cellStyles`/`cellStyleXfs` gốc của định dạng gói để Excel thấy trong danh
  sách kiểu; đọc kiểu tự đặt từ tệp của ứng dụng khác.
- Xoá, đổi tên kiểu ô; hộp thoại sửa từng thuộc tính của kiểu.
- Lưu sang ODS.

## Agent đã chọn, PIC cần xác nhận

- Định nghĩa kiểu và liên kết ô–kiểu được lưu trong một **tên ẩn** (ví dụ `_vc_cellstyles`, JSON),
  giống cách VietCell đang lưu định dạng có điều kiện, luồng bình luận và bảng. Excel không thấy
  kiểu tự đặt trong danh sách kiểu nhưng vẫn thấy đúng định dạng từng ô. Cách khác: ghi
  `cellStyles`/`cellStyleXfs` và `xfId` gốc; `rust_xlsxwriter` 0.105 không hỗ trợ nên phải viết lại
  `xl/styles.xml` sau khi ghi, phạm vi lớn hơn nhiều.
- Liên kết ô–kiểu là một trường của kiểu định dạng ô (`Style`), nên đi theo ô khi chép, dán, sắp xếp,
  chèn/xoá hàng như mọi định dạng khác. Ô dán sang sổ khác không có kiểu cùng tên thì vẫn giữ định
  dạng, liên kết không còn tác dụng.
- Quy tắc cập nhật theo **nhóm thuộc tính**: nhóm còn giống định nghĩa cũ thì theo định nghĩa mới. Ô
  nguồn dùng để tạo kiểu (`source`) không tự được liên kết với kiểu (giống Excel khi tạo kiểu theo
  mẫu), nên không đổi khi định nghĩa lại.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/styles-and-formatting`: requirement "Named cell styles apply and track" thêm scenario định
  nghĩa lại kiểu tự đặt cập nhật ô đang dùng, giữ phần đã sửa riêng, không đụng ô không áp kiểu, hoàn
  tác, và lưu XLSX rồi mở lại; nội dung requirement giữ nguyên.

## Impact

- `crates/core/src/style.rs`: thêm trường tên kiểu đã áp vào `Style` (`serde(default)`, tham gia so
  sánh khi intern).
- `crates/engine/src/cmd/cf_styles.rs`: `cell_style` ghi tên kiểu; `new_cell_style` cập nhật các ô
  đang dùng khi định nghĩa lại.
- Lưu/mở: kho tên ẩn mới (cùng dạng `crates/engine/src/cf_store.rs`), gọi từ
  `crates/engine/src/cmd/file.rs::export_book`/`import_book`.
- `crates/io` không đổi định dạng ghi ô; kiểm `export_format` bỏ qua trường mới.
- `docs/huong-dan-su-dung/README.md`: bảng "mất khi lưu" bỏ "kiểu ô tự đặt".
- Xung đột văn bản có thể có với PR #79 và các change lưu XLSX khác ở `cmd/file.rs`.
