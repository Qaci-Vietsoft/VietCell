# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Bốn hàm điều chỉnh cấu trúc dời vùng áp dụng và vùng nguồn danh sách của ràng buộc; bỏ ràng
      buộc khi toàn bộ vùng bị xoá.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-EDIT-20 bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-EDIT-20), `changes.csv`, `tests.csv`, `daily.csv`.
