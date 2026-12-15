# Design

## Context

`model/visual-objects` đã đặc tả neo, hình học, alt text và giới hạn đối tượng, nhưng chưa có lệnh người dùng để chèn. `io/print-layout` và `io/pdf-export` đã tồn tại và có thể tiêu thụ đầu trang/chân trang. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`, MIT) có phần mô hình và UI kéo-thả tham chiếu; đường dẫn tệp cụ thể sẽ được xác minh và ghi vào `sources.json` khi tái sử dụng.

## Decisions

- **Lệnh trước, giao diện sau**: đột biến qua `object.*`, `page.setHeaderFooter`, `insert.equation` trong `crates/engine/src/cmd/`.
- **Ảnh không mã hoá lại**: lưu byte gốc, chỉ nhận PNG/JPEG/GIF; kiểm tra định dạng bằng chữ ký tệp, không dựa vào đuôi tệp.
- **Neo mặc định theo ô** (move with cells), đổi được qua `object.update`.
- **Phương trình là văn bản tuyến tính** trong hộp văn bản; không có engine dàn trang toán học.
- **Đầu/chân trang dùng mã trường** `&[Trang]`, `&[Tổng]`, `&[Ngày]`, `&[Sheet]` lưu dạng chuẩn hoá để round trip XLSX.
- **Truy cập**: đối tượng chọn được bằng `Tab`, di chuyển bằng phím mũi tên, nhãn AccessKit lấy từ alt text.

## Risks / Trade-offs

- Ảnh lớn làm phình tệp: áp dụng giới hạn kích thước đã quy định và báo lỗi tiếng Việt.
- Đầu/chân trang kiểu khác nhau theo ứng dụng: chỉ cam kết các mã trường nêu trên.
