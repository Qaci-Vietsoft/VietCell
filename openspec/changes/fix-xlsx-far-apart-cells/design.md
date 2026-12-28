# Design

## Bối cảnh

`spreadsheet::read_archive` lấy ba lưới đặc của `calamine` cho mỗi trang: giá trị, công thức và
kiểu. Kích thước mỗi lưới là hình chữ nhật bao quanh mọi ô. Trước đó `array_metadata::read` và
`package::text_budget` quét XML trang và từ chối khi hình chữ nhật vượt `MAX_CELLS`, để chặn cấp
phát lớn trước khi `calamine` dựng lưới. Đường lưu (`cmd/file.rs`) gọi `spreadsheet::read` trên
bytes vừa ghi trước khi thay tệp, nên lỗi đọc thành lỗi lưu.

## Quyết định

1. **Đọc theo luồng.** Thay ba lưới đặc bằng `worksheet_cells_reader` của `calamine` 0.40
   (`next_cell_with_formula`, và `next_style_id` hoặc `next_cell_with_style_id`), chỉ đi qua các ô
   có trong XML. Dựng `FileCell` trực tiếp, giữ đúng quy tắc hiện có:
   - ô chỉ có định dạng khác mặc định thì được nhập, ô định dạng mặc định thì bỏ;
   - công thức mảng gắn `array_range` từ `array_metadata`.

   Trước khi code, đọc mã nguồn `calamine` 0.40 trong registry để xác nhận chữ ký từng hàm.
2. **Giới hạn.** Bỏ kiểm tra hình chữ nhật trong `array_metadata` và `text_budget`. Đếm số ô có
   lưu khi quét, từ chối khi vượt `MAX_CELLS` với thông báo nêu giới hạn ô có lưu. Giữ kiểm tra vùng
   công thức mảng.
3. **Kết quả giống hệt** với mọi tệp đang mở được: so `FileWorkbook` đọc bằng đường cũ và đường
   mới trên các tệp mẫu trong test hiện có và `qa/retest-2026-12-21/repro/tep`.

## Rủi ro

- Thứ tự sự kiện trong luồng khác lưới đặc (ô trùng địa chỉ, `<c>` thiếu `r`). Bộ quét hiện có đã
  xử lý `r` thiếu; kiểm thử bằng bộ tệp độc hiện có.
- Hiệu năng: đọc luồng thường nhanh hơn với tệp thưa và tương đương với tệp đặc. Đo lại tệp lớn
  theo benchmark có sẵn nếu có.
