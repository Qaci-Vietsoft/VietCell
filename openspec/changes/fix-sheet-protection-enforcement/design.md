# Design

## Bối cảnh

`cell.set` đã kiểm tra bảo vệ và trả "Ô đang được bảo vệ…". Các lệnh khác ghi thẳng vào mô hình
nên bỏ qua kiểm tra. Sửa từng lệnh riêng lẻ dễ sót lệnh mới về sau.

## Quyết định

1. **Một hàm kiểm tra chung** trong `review_protect.rs`, ví dụ
   `ensure_writable(book, sheet, range, kind) -> Result<(), Outcome>`, với `kind` là loại thao
   tác (`Content`, `Format`, `FormatRows`, `FormatColumns`, `Sort`, `Filter`, `Structure`…). Hàm
   đọc cờ khoá từng ô, vùng "Cho phép sửa vùng", và tùy chọn của `protectSheet`.
2. **Mọi lệnh ghi ô gọi hàm này trước khi ghi**, trong cùng giao dịch hoàn tác. Thất bại thì
   không có bước hoàn tác nào được tạo.
3. **Dán** dùng biến thể trả danh sách ô bị chặn để giữ hành vi kết quả một phần đã có trong spec
   `engine/editing-operations`.
4. **Chặn ở tầng lệnh**, không ở giao diện, để CLI, MCP và kịch bản lệnh chịu cùng quy tắc
   (scenario "Automation is subject to protection").
5. **Kiểm tra đủ lệnh:** thêm một test duyệt registry, với mỗi lệnh có nhãn ghi ô thì chạy trên
   ô khoá của trang đã bảo vệ và mong đợi thất bại. Lệnh mới thêm sau này bị bắt bởi test này.
6. **Mật khẩu sổ tính** lưu dạng băm giống mật khẩu bảo vệ trang hiện có; không lưu bản rõ.

## Rủi ro

- Lệnh nội bộ do VietCell tự chạy (ví dụ làm mới PivotTable ghi ra vùng kết quả) có thể bị chặn.
  Theo Excel: các vùng đó cũng bị chặn khi trang được bảo vệ; ghi rõ trong thông báo.
- Hiệu năng: kiểm tra từng ô trên vùng lớn. Dùng phép giao vùng với tập ô mở khoá thay vì duyệt
  từng ô khi có thể.
