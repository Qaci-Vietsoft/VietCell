# Design

## Bối cảnh

`vietcell-numfmt` đọc một đoạn mã qua nhiều bộ đọc nhỏ trong `parse/`:

| Bộ đọc | Việc | Xử lý `[...]` hiện nay |
|---|---|---|
| `select.rs::read` | màu, điều kiện | lạ thì `UnknownBracket` |
| `elapsed.rs` | `[h]`, `[mm]`, `[ss]` | đọc riêng |
| `scale.rs` | dấu phẩy co giãn | bỏ qua nội dung |
| `literal.rs::pieces` | chữ quanh số | bỏ qua nội dung |
| `datetime.rs::parse` | trường ngày giờ | **không** bỏ qua |

## Quyết định

- Thêm hàm `currency_tag(inside) -> Option<Tag>` trong `select.rs`: nhận `$` rồi ký hiệu (có thể rỗng),
  tuỳ chọn `-` và 1–8 chữ số thập lục phân. `Tag { symbol: String, locale: Option<u32> }`. `read` thử
  màu, điều kiện, thời gian trôi, rồi thẻ tiền tệ; chỉ khi cả bốn không khớp mới trả `UnknownBracket`.
  Thẻ bắt đầu bằng `$` mà phần sau `-` không phải thập lục phân thì trả lỗi mới `BadLocaleTag` (thông
  báo nêu thẻ), không im lặng bỏ qua.
- `literal.rs::pieces`: ngoặc vuông là thẻ tiền tệ thì đẩy `symbol` thành `Piece::Text` đúng vị trí;
  ngoặc khác vẫn không in gì. Khoảng trắng quanh thẻ là chữ thường của mã, giữ như cũ.
- `datetime.rs::parse` và `is_temporal`: bỏ qua mọi nội dung trong ngoặc vuông, trừ ngoặc thời gian
  trôi mà `elapsed.rs` đã xử lý trước. Rà các bộ đọc còn lại (`digits.rs`, `forms.rs`) cùng điều kiện.
- Mã locale chỉ được lưu trong `Tag`, chưa dùng để chọn quy ước (xem proposal).
- Mã lưu nguyên văn: `home.numberFormat` lưu chuỗi người dùng nhập; XLSX ghi `numFmt formatCode` như
  trong bảng kiểu. Không đổi `crates/io`.

## Rủi ro

- Bỏ qua ngoặc trong `datetime.rs` làm đổi kết quả của mã đang có ngoặc lạ lọt qua bộ đọc khác. Hiện
  `Format::parse` từ chối ngoặc lạ nên không có mã nào như vậy trong sổ; mã có `[h]` có test sẵn.
