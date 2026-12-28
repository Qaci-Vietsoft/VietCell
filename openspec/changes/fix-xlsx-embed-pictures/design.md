# Design

## Bối cảnh

- Đối tượng hình ảnh lưu dạng JSON trong tên ẩn `_vc_objects` (`VisualObject`: `kind`, `anchor`,
  `width`, `height`, `text` = đường dẫn, `extra` = `bytes:<n>`). Bản in/PDF đọc tệp ảnh qua đường
  dẫn.
- Bộ ghi XLSX dùng `rust_xlsxwriter` 0.105, có `Image::new_from_buffer` và
  `Worksheet::insert_image_with_offset` (xác nhận lại chữ ký trong mã nguồn registry trước khi
  code). Bộ đọc hiện không đọc phần `xl/drawings/*`.

## Quyết định

1. **Nơi giữ dữ liệu ảnh.** Thêm vào `Workbook` một kho ảnh: map khoá → (định dạng,
   `Arc<[u8]>`). Khoá là SHA-256 của dữ liệu, nên hai ảnh giống nhau dùng chung dữ liệu. Ảnh nằm
   trong bộ nhớ sổ, không đặt vào JSON tên ẩn. `VisualObject` giữ khoá trong `extra` (`sha256:<hex>`),
   `text` vẫn là đường dẫn nguồn. Bản chụp hoàn tác clone `Arc`, không sao chép byte.
2. **Chèn ảnh.** `object.insertImage` đọc toàn bộ tệp (đã kiểm tra ≤ 20 MB và định dạng), đưa vào
   kho, ghi khoá vào đối tượng.
3. **Ghi XLSX.** Với mỗi đối tượng ảnh có dữ liệu: `Image::new_from_buffer`, đặt kích thước hiển
   thị và văn bản thay thế, chèn tại ô neo. Ảnh thiếu dữ liệu thì báo mất dữ liệu trong kết quả lưu,
   theo requirement "Preservation that is impossible is reported as loss". Vẫn ghi `_vc_objects`
   cho thông tin mà phần drawing không chứa (id, revision).
4. **Đọc XLSX.** Đọc quan hệ trang → drawing → media; với mỗi `xdr:pic` lấy neo
   (`oneCellAnchor`/`twoCellAnchor`), kích thước (`ext`), `descr`, và byte media. Ghép với
   `_vc_objects` nếu có cùng neo, nếu không thì tạo đối tượng mới. Áp giới hạn kích thước theo từng
   ảnh; ảnh hỏng hoặc vượt giới hạn thì bỏ qua kèm cảnh báo.
5. **Sổ cũ.** Đối tượng ảnh không có khoá: thử nạp từ `text` (đường dẫn); không được thì cảnh báo
   "ảnh thiếu" kèm đường dẫn.
6. **In/PDF.** `printing/drawings.rs` lấy byte từ kho thay vì đọc tệp.

## Rủi ro

- Bộ nhớ: tối đa 20 MB mỗi ảnh; số đối tượng đã có giới hạn. Ghi rõ trong `docs/file-formats.md`.
- Hai lần lưu phải giống từng byte: ghi ảnh theo thứ tự đối tượng cố định.
- `rust_xlsxwriter` có thể đổi kích thước theo DPI của ảnh; dùng tỉ lệ để hiển thị đúng kích thước
  đối tượng, và kiểm tra bằng scenario lưu/mở lại.
