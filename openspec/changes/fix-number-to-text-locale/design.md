# Design

## Bối cảnh

Change `fix-text-coercion-follows-locale` chép `gridcraft-core` bản `0f2589b` vào repo, khai
`[patch]` và thêm điểm đặt quy ước locale (thread-local, guard) mà luồng tính của engine đặt theo
locale dữ liệu. Change này dùng lại điểm đó và mở rộng quy ước thêm ký hiệu tiền, vị trí ký hiệu.

Ba chỗ in số thành văn bản nằm ở ba crate khác nhau:

| Chỗ | Crate GridCraft | Hàm |
|---|---|---|
| `&`, `CONCAT`, `TEXTJOIN`, đối số văn bản | `gridcraft-core` | `Value::to_text` → `number_to_text` |
| `FIXED`, `DOLLAR` | `gridcraft-functions` | `text.rs::fixed`, `dollar`, `format_fixed` |
| `TEXT` | `gridcraft-numfmt` (gọi từ `gridcraft-calc`) | `lib.rs::text_function` |

## Quyết định

- **Không đổi `number_to_text`.** Bộ in công thức (`gridcraft-formula/src/printer.rs`) dùng nó để lưu
  số trong công thức dạng chuẩn; đổi nó sẽ làm hỏng công thức lưu trong ô và tệp. Thêm hàm
  `number_to_text_locale(n)` trong bản vá core: gọi `number_to_text` rồi thay dấu `.` thập phân bằng
  dấu của quy ước (dạng chung không có dấu nhóm, dạng khoa học `1,5E+20`). `Value::to_text` gọi hàm này.
- **`FIXED`, `DOLLAR`**: chép `gridcraft-functions` vào bản vá (cùng cách, commit chép nguyên trước).
  `format_fixed` nhận dấu nhóm, dấu thập phân từ quy ước. `DOLLAR` ở vi-VN: `<số> ₫`, âm là `-<số> ₫`;
  en-US giữ `$1,234.50` và `($1,234.50)`.
- **`TEXT`**: chép `gridcraft-numfmt` vào bản vá. Trong `text_function`:
  1. Đổi mã từ quy ước locale sang dạng chuẩn: chỉ ở các đoạn số (không có mã ngày, giờ), đổi chỗ
     dấu thập phân và dấu nhóm ngoài ngoặc kép, ngoặc vuông và ký tự sau `\`. Ở en-US không đổi gì.
  2. Định dạng như hiện nay.
  3. In lại dấu theo quy ước: thực hiện trong bước dựng chữ số của bộ định dạng (không thay chuỗi kết
     quả, để chữ văn bản trong mã như `"x.y"` giữ nguyên).
- Không chuyển `TEXT` sang `vietcell-numfmt`: `gridcraft-calc` không phụ thuộc được vào crate
  VietCell, và giải pháp vòng ngoài như `calc_vn.rs` làm `TEXT` trong `LET`/`LAMBDA` ra `#VALUE!`.

## Rủi ro

- Bản vá GridCraft lớn hơn (thêm hai crate). Phần sửa vẫn nhỏ; commit chép nguyên tách riêng để
  người duyệt chỉ đọc phần sửa.
- Công thức ở vi-VN so khớp với chuỗi số kiểu Mỹ do `&` tạo ra sẽ đổi kết quả. Ghi vào ghi chú phát
  hành cùng RT-CALC-01.
- Bước đổi mã của `TEXT` phải bỏ qua đoạn ngày, giờ: `"dd.mm.yyyy"` không được thành `"dd,mm,yyyy"`.
  Có scenario cho việc này.
