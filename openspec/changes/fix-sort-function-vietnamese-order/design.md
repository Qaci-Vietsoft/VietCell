# Design

## Bối cảnh

`gridcraft-core/src/value.rs`:

- `compare_text(a, b)`: ba mức (ký tự chữ thường bỏ dấu Ả Rập; dấu Ả Rập; mọi ký tự chữ thường).
  Với chữ Việt, mức một là mã Unicode, nên `â` (U+00E2) < `ă` (U+0103) và `đ` (U+0111) nằm sau `z`.
- `compare(a, b)`: so giữa các loại; văn bản với văn bản gọi `compare_text`. Dùng cho toán tử
  (`gridcraft-calc/src/eval/array.rs`) và tra cứu.
- `sort_compare(a, b)`: thứ tự của `SORT`, `SORTBY` (`gridcraft-functions/src/dynamic.rs`), gọi `compare`.

VietCell có `vietcell_core::ord::VietnameseCollation`: tổng thứ tự trên mọi chuỗi (ký tự ngoài bảng
xếp theo mã), `text_order` không phân biệt hoa thường; lệnh Sắp xếp đã dùng.

## Quyết định

- Trong bản vá `gridcraft-core` (do `fix-text-coercion-follows-locale` tạo), thêm vào quy ước của luồng
  tính một trường `text_order: Option<fn(&str, &str) -> Ordering>`. `compare_text` gọi hàm này khi có,
  nếu không thì chạy như bản gốc. Bản vá không phụ thuộc `vietcell-core`: VietCell truyền con trỏ hàm.
- Engine đặt `text_order` là `VietnameseCollation::text_order` khi locale dữ liệu là tiếng Việt (cùng
  điều kiện `cmd/sort.rs` dùng), ở luồng `vietcell-calculate` và Solver.
- Phép `=`, `<>`: `compare(...) == Equal`. `VietnameseCollation::text_order` trả `Equal` khi hai chuỗi
  chỉ khác hoa thường, và khác nhau khi khác dấu, nên phép bằng giữ đúng như spec ("Case-insensitive
  equality"). Có scenario kiểm.
- `SORT`, `SORTBY` dùng sắp xếp ổn định của GridCraft, nên các phần tử bằng nhau (chỉ khác hoa
  thường) giữ thứ tự ban đầu như lệnh Sắp xếp.
- Không đổi `sort_compare` cho số, giá trị logic, lỗi, ô trống.

## Rủi ro

- Bảng dùng tra cứu nhị phân đã xếp theo thứ tự cũ (mã Unicode) sẽ cho kết quả khác. Đây là thứ tự
  sai trước đó; ghi vào ghi chú phát hành.
- `VietnameseCollation` quét bảng chữ cái cho mỗi ký tự (ghi ở đầu `ord.rs`). Đo thời gian `SORT` trên
  10.000 dòng trước và sau; nếu chậm rõ thì dựng chỉ mục một lần (việc riêng).
