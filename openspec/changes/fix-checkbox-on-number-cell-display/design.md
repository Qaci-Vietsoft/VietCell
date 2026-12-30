# Design

## Bối cảnh

- Ô chọn được đánh dấu bằng `style.num_fmt == "checkbox"` (`controls.rs::is_checkbox_cell`,
  `insert_checkbox`). Trường `CellAttributes::checkbox` trong `crates/model/src/cells/cell.rs` có sẵn
  nhưng chưa dùng.
- `crates/model/src/display.rs::value` và `value_in_column` là hai cửa hiển thị giá trị theo mã định dạng.
  Chúng gọi `is_general(code)` (rỗng, `General`, `@`) rồi mới `Format::parse(code)`. `"checkbox"` không
  phải General nên được phân tích như mã định dạng.
- Người gọi: xuất văn bản (`cmd/file/text_export.rs`), `cmd/file.rs`, sao chép (`cmd/clipboard.rs`), in
  (`printing.rs`, đã xử lý riêng `Logical` thành `[x]`/`[ ]`), `cmd/axis_format.rs`, UI (`grid.rs`,
  `grid/geometry.rs`, `autofit.rs`, `shell.rs`).
- `grid.rs`: `is_checkbox` chỉ xét mã định dạng; khi đúng thì vẽ hộp kiểm thay cho chữ và đặt
  `widget_info` kiểu checkbox, bất kể giá trị.

## Quyết định

- Trong `display.rs`, thêm hằng `CHECKBOX_MARKER = "checkbox"` (công khai để engine/UI dùng chung thay cho
  chuỗi lặp lại) và cho `value`/`value_in_column` xử lý mã đó như General. Giá trị logic vẫn ra
  `TRUE`/`FALSE` qua `Subject::Verbatim` như hiện nay; số, văn bản, ngày, lỗi ra như General.
  Sửa ở một chỗ nên mọi đường hiển thị trên đều đúng.
- `grid.rs`: vẽ hộp kiểm và báo trạng thái chọn cho trợ năng chỉ khi ô là ô chọn **và** giá trị
  (đã tính) là `Logical` hoặc `Blank`; ngược lại vẽ chữ như ô thường. Điều kiện này khớp với
  `cell.toggleCheckbox`, vốn chỉ nhận ô `Logical`/`Blank`.
- Không đổi `insert.checkbox`, `cell.toggleCheckbox`, đọc/ghi XLSX.

## Rủi ro

- Test so khớp chuỗi hiển thị của ô chọn có giá trị số (nếu có) sẽ đổi; ô `TRUE`/`FALSE` không đổi.
- Không đổi cách lưu nên tệp cũ mở lại cho cùng kết quả.
