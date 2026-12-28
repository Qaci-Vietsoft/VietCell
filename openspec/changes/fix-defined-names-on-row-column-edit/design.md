# Design

- Sau vòng điều chỉnh ô trong `rewrite_formulas`, duyệt `book.names`: phân tích `formula` (bỏ `=` đầu
  nếu có), gọi `adjust_if_changed(&expr, host, target_sheet, edit)` với `host` = tên trang của phạm vi
  (tên có phạm vi trang) hoặc chuỗi rỗng (tên phạm vi sổ tính, vốn luôn ghi tên trang), rồi in lại và
  giữ dạng có/không có `=` như cũ.
- Lỗi tham chiếu sau xoá do `adjust` sinh ra (`#REF!`), nên tên được giữ và danh sách tên đã báo hỏng.
- Lệnh hàng/cột vốn là một lệnh hoàn tác được, sổ tính chụp trước/sau nên tên được khôi phục cùng bước.
