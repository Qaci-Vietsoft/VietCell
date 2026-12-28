# Design

- `controls::check_cell_write` nhận thêm sổ tính (hoặc bản sao bóng) để tính `ValidationKind::Custom`:
  phân tích công thức (bỏ `=`, theo quy ước đã lưu), `shift_relative` từ ô trên cùng bên trái của vùng
  đầu tiên tới ô đang kiểm, đặt giá trị mới vào ô đó trong bản sao bóng, `gridcraft_calc::evaluate_expr`.
  `Logical(true)`/số ≠ 0 → hợp lệ.
- Bước kiểm sau lệnh (như bước kiểm bảo vệ trang trong `session/execute.rs`), chỉ cho danh sách lệnh ghi
  giá trị: `edit.paste`, `edit.pasteSpecial`, `edit.fill*`, `data.flashFill`, `edit.replace`. So sánh ô
  trước/sau trên các trang có ràng buộc; với mỗi ô đổi sang giá trị hằng nằm trong vùng ràng buộc:
  Dừng + vi phạm → khôi phục ô cũ, ghi vào danh sách từ chối; Cảnh báo/Thông tin → ghi vào cảnh báo.
  Mọi ô đổi đều bị từ chối → lệnh thất bại, khôi phục trạng thái trước.
- Thông báo vi-VN mới trong `vi-VN.toml`.
