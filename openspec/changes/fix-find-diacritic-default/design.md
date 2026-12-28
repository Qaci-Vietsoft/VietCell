# Design

- Đổi giá trị mặc định khai báo trong `ParamSpec::optional("ignoreAccents", …, "true")` thành
  `"false"` ở `SEARCH_PARAMS`, `REPLACE_PARAMS` (`find.rs`) và `FIND` (`workbook.rs`).
- Kiểm tra hộp thoại tìm/thay trong `crates/ui`: nếu nó tự đặt trạng thái ban đầu của ô chọn thì đặt
  `false`; nếu lấy từ mặc định của lệnh thì không cần sửa.
- Cập nhật `docs/commands.md` nếu tệp sinh từ registry (chạy lại bộ sinh, không sửa tay).
