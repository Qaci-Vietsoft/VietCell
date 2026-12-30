# Design

## Quyết định

1. **Test đi theo giao diện mới, không kéo giao diện về cũ.** Ribbon kiểu Excel là thay đổi có chủ
   đích (ảnh chụp mới trên Windows và Linux khớp nhau). Test mở menu ("Điền", "Dọn ô", "Tìm kiếm",
   "Định dạng", "Sắp xếp") rồi chọn mục, qua helper `support::choose` (cuộn tới nút trước khi bấm).
2. **Lệnh nay mở hộp thoại thì test bấm "Áp dụng".** `review.protectSheet`, `review.unprotectSheet`,
   `review.allowEditRanges`, `history.versionSave`, `data.textToColumns` mở hộp thoại trước khi chạy
   (đã có trong `shell.rs`); test chấp nhận giá trị mặc định.
3. **Nút bị bỏ mất thì thêm lại**, không xoá binding: Tính lại sổ tính, Chế độ tính toán, Xóa liên kết,
   Xóa ghi chú.
4. **Combobox ribbon đặt tên theo tooltip**, giá trị hiện ra nằm ở `current_text_value`, để trình đọc
   màn hình nói "Tên phông chữ, Be Vietnam Pro" thay vì chỉ "Be Vietnam Pro".
5. **Thay đổi hiển thị do chuyển sang catalogue** (agent i18n báo):
   - nút khôi phục phiên bản ghi "Khôi phục phiên bản" (trước là "Khôi phục");
   - menu loại biểu đồ cột trước hiện tiếng Anh, nay toàn tiếng Việt ("Cột nhóm", "Thanh", "Vành khuyên");
   - dữ liệu mẫu (kịch bản ví dụ, WordArt, gợi ý) đi qua catalogue, nên giao diện tiếng Anh chèn chữ
     tiếng Anh;
   - một số khoá đổi tên vì `Catalogue::load` không nhận khoá có dấu chấm mà không có khoảng trắng.
6. **Test sắp xếp cột hẹp** đi qua hộp thoại Sắp xếp mới: chọn A1:A2 khi cột B còn dữ liệu thì lệnh
   từ chối (không tự mở rộng); chọn cả khối rồi sắp xếp theo cột A thì hàng đi cùng nhau.
7. **Test chọn ô bằng `focus()`** khi ô nhập trong hộp thoại có thể nằm dưới biểu đồ nổi trên lưới.
   Ghi nhận: biểu đồ mới có thể che hộp thoại lệnh khi bấm chuột (chưa sửa trong change này).
