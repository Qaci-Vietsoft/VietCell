# Design

- `Clipboard` thêm `cut_from: Option<(SheetId, RangeRef)>`. `copy_block(cut=true)` bỏ đoạn xoá nguồn và
  bỏ từ chối công thức; đặt `cut_from`.
- `paste` khi `clip.cut_from` là `Some` và dán nội bộ: từ chối nếu vùng chọn nhiều vùng hoặc
  `pasteSpecial`; dựng `RangeRef` nguồn và đích; đọc ô nguồn hiện tại (cell, hyperlink, note, thread),
  xoá nguồn, ghi đích (chồng lấn: đọc hết trước rồi ghi); gọi `rewrite_formulas(book, source_sheet,
  Edit::Move{..})` hoặc `Edit::MoveToSheet{..}` khi khác trang (đã gồm tên định nghĩa từ RT-CALC-04);
  rồi đặt lại bảng tạm không có `cut_from`.
- Undo: lệnh dán đã là Undoable với ảnh chụp sổ tính, nên mọi thay đổi trên cùng một bước.
