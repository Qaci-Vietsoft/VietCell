# Design

## Bối cảnh

`cmd/names.rs::define` có hai nhánh:

- Không có `definition`: dựng `'<trang>'!$A$1:$B$2` từ vùng chọn, đã kèm trang.
- Có `definition`: `calculation::parse_entry` đổi cú pháp vi-VN sang dạng chuẩn rồi lưu chuỗi đó. Sau
  đó hàm chỉ kiểm tham chiếu tương đối (`adjust::has_relative_refs`).

Các phần khác đã đúng với tên kèm trang: dời khi chèn/xoá hàng cột (`fix-defined-names-on-row-column-edit`),
đi theo khi cắt dán (`fix-cut-paste-moves-cells`), tính ở trang khác, ghi XLSX.

## Quyết định

- Trong nhánh có `definition`, sau khi kiểm tham chiếu tương đối và xác định phạm vi (`scope`):
  1. `gridcraft_formula::parse_name(&formula)`.
  2. `expr.map`: `Expr::Ref` có `sheet == SheetSel::Current` đổi thành `SheetSel::Named(<trang>)`; mọi
     nút khác giữ nguyên. Giống đoạn qualify trong `cmd/clipboard.rs` (dán sang trang khác).
  3. `gridcraft_formula::print` rồi lưu.
- `<trang>`: phạm vi sổ tính → trang đang hoạt động (`selection.sheet`); phạm vi một trang → trang đó.
- Phải xác định `scope` trước bước gắn trang (hiện `scope` được đọc sau khi đã có `formula`): đổi thứ tự,
  không đổi thông báo lỗi.
- Không đụng tham số `LAMBDA`: chúng là `Expr::Name`, không phải `Expr::Ref`.
- Định nghĩa không phân tích được thì giữ đường lỗi hiện có (`parse_entry` đã từ chối).

## Rủi ro

- Tên trang có dấu cách, chữ Việt: dùng `print` của GridCraft, đã tự thêm nháy (`'Trang 1'!`). Có
  scenario.
- Tên không kèm trang cũ vẫn mang lỗi QA-CALC04-01, QA-CP-01. Ghi rõ trong proposal (ngoài phạm vi).
