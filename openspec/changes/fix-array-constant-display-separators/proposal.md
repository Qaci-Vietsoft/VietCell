# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy hằng mảng hiển thị sai dấu phân tách ở vi-VN (RT-CALC-06, ảnh
hưởng TC_FORM_01). Gõ `=COLUMNS({1\2\3})` thì A1 = 3, nhưng thanh công thức và chế độ "Hiện công thức"
hiển thị `=COLUMNS({1;2;3})`. Gõ lại đúng văn bản đó thì được **1**, vì `;` là ngăn hàng.
`=SUM({1\2;3\4})` hiển thị `{1;2\3;4}`, gõ lại thì báo lỗi cú pháp. Người dùng sao chép công thức từ
thanh công thức sẽ nhận kết quả khác mà không được báo.

Nguyên nhân: khi nhập ở vi-VN, bộ phân tích (`gridcraft` dialect `Pl`) đọc `\` là ngăn cột và `;` là
ngăn hàng trong hằng mảng, như Excel ở các locale dùng dấu phẩy thập phân. Hàm hiển thị
`crates/engine/src/calculation.rs::display_formula` đổi mọi dấu phẩy thành `;` và mọi `;` thành `\`,
không phân biệt dấu phẩy ngăn đối số với dấu phẩy ngăn cột trong mảng.

Spec `calc/formula-syntax` hiện viết "list separator … for function arguments and array columns",
không khớp với cách nhập đang có và cũng không nói ngăn hàng là gì. Change này nói rõ quy ước.

App: VietCell. Mã lỗi: RT-CALC-06. PIC: HuyNV99. Nhánh: `fix-array-constant-display-separators`.

## What Changes

- Hiển thị công thức ở vi-VN: trong hằng mảng, ngăn cột là `\` và ngăn hàng là `;`; ngoài mảng, ngăn
  đối số vẫn là `;`. Văn bản hiển thị gõ lại cho cùng công thức.
- Cách nhập giữ nguyên.
- Spec nói rõ quy ước ngăn cột/ngăn hàng trong mảng ở vi-VN.

Không **BREAKING** (cách nhập và tệp không đổi; chỉ đổi văn bản hiển thị, vốn đang sai).

## Agent đã chọn, PIC cần xác nhận

- Giữ quy ước nhập hiện có (`\` ngăn cột, `;` ngăn hàng, giống Excel ở locale dấu phẩy thập phân) và
  sửa spec cho khớp, thay vì đổi cách nhập theo câu chữ spec cũ ("list separator for array columns"):
  câu chữ cũ không nói ngăn hàng là gì, và đổi cách nhập sẽ làm sai công thức người dùng đã quen gõ.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `calc/formula-syntax`: requirement "Entry uses the locale's separators; storage uses the
  interchange form" nói rõ ngăn cột/hàng của mảng ở vi-VN; thêm scenario.
- `calc/formula-printing`: requirement "Dialect controls separators and decimal marks" thêm scenario
  hiển thị hằng mảng ở vi-VN.

## Impact

- `crates/engine/src/calculation.rs::display_formula` (đếm độ sâu `{}` khi đổi dấu).
- Có thể ảnh hưởng nơi khác dùng chung hàm hiển thị (thanh công thức, Hiện công thức, xuất CSV công
  thức).
