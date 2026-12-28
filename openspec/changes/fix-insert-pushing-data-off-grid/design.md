# Design

## Quyết định

1. Thêm hàm dùng chung (trong `row_col_ops.rs` hoặc `crates/model` cạnh `SheetCells`) trả về ô có
   nội dung đầu tiên trong dải hàng `[MAX_ROW - count + 1, MAX_ROW]`, hoặc dải cột tương ứng.
   - "Nội dung": ô có giá trị khác rỗng hoặc có công thức; ghi chú (`sheet.notes`); luồng bình luận
     (`sheet.threads`); liên kết (`sheet.hyperlinks`).
   - Chỉ duyệt các ô đang lưu, không duyệt cả dải, nên chi phí tỉ lệ với số ô có trong dải.
2. Gọi kiểm tra này **trước** mọi thay đổi trong `row_insert`, `column_insert`, và trước mỗi lần
   chèn hàng của tổng phụ. Với tổng phụ, tính trước tổng số hàng sẽ chèn rồi kiểm tra một lần.
   Lệnh thất bại thì session khôi phục trạng thái trước lệnh (đường `Failed` hiện có), nên không có
   bước hoàn tác.
3. Thông báo là chuỗi `t!` mới có tham số địa chỉ ô, kèm bản dịch vi-VN.

## Rủi ro

- Tổng phụ trên dữ liệu rất lớn: tính số hàng chèn mà không chèn thử. Dùng cùng logic nhóm mà lệnh
  đang dùng.
