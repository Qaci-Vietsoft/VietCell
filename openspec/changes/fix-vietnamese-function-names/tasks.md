# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `formulas.vnFunction` lấy danh sách và mô tả từ danh mục `VN.*`, nhận tên không phân biệt hoa
      thường, từ chối tên khác; bỏ `input` và các phép tính cũ; thêm mô tả `VN.SOLAR`.
- [ ] 2.2 Menu Hàm Việt Nam liệt kê bốn hàm `VN.*`, bấm thì mở Chèn hàm có sẵn tên; cập nhật chuỗi vi-VN
      và test UI `reaches_formulas_vn_function`.
- [ ] 2.3 Bỏ hai cảnh báo ⚠️ về tên cũ trong `docs/huong-dan-su-dung/README.md`.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` và test UI liên quan không có test mới đỏ;
      clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-08 (mục CALC-08 trong `cong-thuc.md`) bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-08), `changes.csv`, `tests.csv`, `daily.csv`.
