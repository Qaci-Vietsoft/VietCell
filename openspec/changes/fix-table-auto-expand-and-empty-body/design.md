# Design

## 1. Tự mở rộng khi gõ (`cmd/workbook.rs::set`)

Sau khi ghi ô `at` thành công trên trang `sheet`, và chỉ khi giá trị mới khác rỗng và ô trước đó trống:

1. Tìm bảng `t` trên trang thoả: `!t.totals_row`, `at.row() == t.range.bottom_row() + 1`,
   `t.range.left_column() <= at.column() <= t.range.right_column()`, `at.row() <= MAX_ROW`.
2. Bỏ qua nếu hàng mới cắt bảng khác hoặc vùng gộp trong các cột của `t`.
3. Đặt `t.range` xuống thêm một hàng.
4. Công thức cột: với mỗi cột `c` của `t` (trừ cột của `at`), nếu mọi ô dữ liệu `(r, c)` cũ có công thức
   và với mọi `r`, `shift_formula(f(r0), r - r0, 0) == f(r)` (`crate::calculation::shift_formula`, `r0`
   là hàng dữ liệu đầu), thì ghi vào `(at.row(), c)` công thức `shift_formula(f(last), 1, 0)` nếu ô đó
   đang trống.
5. Mọi thay đổi nằm trong cùng lệnh `cell.set` (`Undo::Undoable`, phiên chụp trước lệnh), nên một lần
   hoàn tác trả lại cả giá trị và phạm vi.

Dải màu được vẽ theo `t.range` và kiểu bảng nên không cần ghi định dạng ô.

## 2. Xoá hết hàng dữ liệu (`row.delete`)

Trong `row_delete`, trước khi `adjust_structural_ranges_for_row_delete`, ghi lại các bảng mà khối xoá
`[at, at+count-1]` phủ toàn bộ vùng dữ liệu (`body_range`) nhưng không phủ hàng tiêu đề. Sau khi dịch:

1. Phạm vi mới của bảng `t` lúc này là tiêu đề (+ hàng tổng nếu có, ngay dưới tiêu đề). Gọi `h` là hàng
   tiêu đề, `cols` là các cột của bảng.
2. Nếu bảng có hàng tổng, hoặc hàng `h+1` có ô khác rỗng trong `cols`: dịch các ô trong `cols` từ hàng
   `h+1` đến cuối dữ liệu của các cột đó xuống một hàng (cùng hàm dịch ô của chèn ô; nếu dữ liệu sẽ ra
   ngoài lưới thì lệnh xoá thất bại trước khi sửa gì, như quy tắc chèn hàng hiện có).
3. Đặt `t.range` = hàng `h` đến `h+1` (+ `h+2` nếu có hàng tổng).
4. Hàng tổng giữ công thức tổng (`SUBTOTAL(…, Bang[Cột])`), nay trỏ vào một hàng trống nên ra 0.

`body_range` lúc này trả hàng `h+1`, `grid_table` chuyển cho bộ tính một bảng có một hàng dữ liệu, nên
`BangHang[Số lượng]` không còn `#REF!`.

## 3. Báo nhãn đã đổi (`tables.rs`)

- `build_columns` trả thêm `Vec<(String, String)>` các cặp (nhãn gốc, nhãn mới) khi đổi do trùng (không
  tính nhãn tự sinh `CộtN` cho ô tiêu đề trống, giữ như hiện nay).
- `insert_table`: danh sách khác rỗng → `Outcome::DoneWithContext` với thông điệp dịch được và đối số
  là danh sách cặp đã nối; rỗng → `Outcome::Done`.

## 4. Báo số công thức viết lại (`tables.rs::table_convert_to_range`)

- Đếm số ô có công thức thay đổi sau `expr.map` (so sánh chuỗi trước/sau); trả
  `Outcome::DoneWithContext` "Đã viết lại {count} công thức dùng tham chiếu bảng." kể cả khi 0.

## Kiểm thử

- Scenario test bằng lệnh theo delta; đọc phạm vi bảng qua API engine (`Sheet::tables`) và giá trị ô.
- Kiểm hoàn tác một bước cho mở rộng và cho xoá.
