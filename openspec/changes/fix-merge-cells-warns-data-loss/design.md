# Design

## Bối cảnh

`crates/engine/src/cmd/format_extra.rs`:

- `record_merge` ghi vùng gộp vào `sheet.merges` và đẩy cảnh báo "Absorbed existing merged cells" khi
  vùng mới chứa trọn vùng gộp cũ.
- `clear_non_top_left_cells(book, sheet_id, area) -> Result<(), Outcome>` duyệt các ô có nội dung trong
  `area`, bỏ qua ô trên cùng bên trái và ô `Value::Blank`, đặt `content` của các ô còn lại về mặc định
  (giữ định dạng) rồi `write_batch`. Hàm không cho biết đã xoá ô nào.
- `merge_cells`, `merge_across` (mỗi hàng một vùng) và `merge_center` (thêm căn giữa) đều gọi hai hàm trên
  rồi trả `Outcome::done_with(warnings)`.

`Outcome::DoneWithWarnings` được coi là hoàn tất (`Outcome::is_complete`), nên test cũ dùng `run_ok` vẫn
đạt khi có thêm cảnh báo.

## Quyết định

- `clear_non_top_left_cells` trả về danh sách `CellAddr` đã bị xoá nội dung (theo thứ tự hàng rồi cột).
- Ba lệnh gộp gom danh sách đó qua mọi vùng; nếu khác rỗng thì thêm **một** cảnh báo
  `Warning::about(t!("Merging kept only the upper-left value; values were removed from"), <danh sách>)`
  với chuỗi vi-VN "Gộp ô chỉ giữ giá trị ô trên cùng bên trái; đã xoá giá trị ở". Danh sách là địa chỉ A1
  nối bằng ", "; quá 20 ô thì nêu 20 ô đầu, thêm "…" và tổng số ô.
- Thứ tự cảnh báo: cảnh báo hấp thụ vùng gộp (nếu có) rồi đến cảnh báo mất dữ liệu.
- Không đổi điều kiện "ô trống": ô `Value::Blank` (kể cả chỉ có định dạng) không bị tính.
- Không thêm tham số, không đổi khai báo hoàn tác: lệnh vẫn là một bước hoàn tác.

## Rủi ro

- Test và script đang so khớp kết quả `done` tuyệt đối của lệnh gộp trên ô có dữ liệu sẽ thấy thêm cảnh
  báo; test trong `merge_borders_scenarios.rs` chỉ kiểm `is_complete` nên không bị ảnh hưởng.
- Giao diện hiển thị cảnh báo theo đường chung của mọi lệnh; không cần sửa UI.
