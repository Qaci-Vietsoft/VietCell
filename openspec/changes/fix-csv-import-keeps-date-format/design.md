# Design

## Bối cảnh

`io::text::read_with_details` trả `TextImport` có `read.workbook.styles` (một `StyleTable` riêng
của tệp) và mỗi `FileCell.style` là chỉ số trong bảng đó. `file.open` thay cả bảng kiểu của sổ bằng
bảng này nên chỉ số khớp. `file.importCsv` ghi vào sổ đã có bảng kiểu riêng, nên không thể dùng
thẳng chỉ số của tệp.

## Cách làm

- Trước khi lấy `book.sheet_mut(sheet_id)`, dựng bảng ánh xạ `StyleId (tệp) -> StyleId (sổ)`:
  với mỗi kiểu xuất hiện trong `imported.read.workbook.styles`, gọi
  `book.styles.intern(src.get(id).clone())`. Làm như `cmd/clipboard.rs` (bảng ánh xạ
  `or_insert_with(|| book.styles.intern(...))`). Kiểu mặc định ánh xạ về `StyleId(0)` nên ô văn bản
  và số thường không đổi so với hiện nay.
- Khi ghi ô, đặt `style` theo bảng ánh xạ. Lấy `sheet_mut` sau khi đã intern xong để tránh mượn hai
  lần `book`.
- Không đổi phần đọc trong `crates/io`, không đổi `TextOptions`.

## Hoàn tác

`file.importCsv` khai `Undo::Undoable`, phiên chụp trạng thái trước lệnh. Kiểu mới được intern chỉ
thêm vào bảng kiểu. Sau hoàn tác, sổ trở về ảnh chụp trước lệnh nên bảng kiểu và các ô cũng về như
cũ. Scenario test kiểm điều này.

## Rủi ro

- Bảng kiểu có giới hạn số kiểu: CSV chỉ sinh tối đa chín kiểu (`typing::format_code`), nên không
  đáng kể.
