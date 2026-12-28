# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho bốn
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Hàm tìm ô có nội dung ở dải hàng/cột biên.
- [ ] 2.2 `row.insert`, `column.insert` kiểm tra trước khi dịch; thông báo vi-VN mới.
- [ ] 2.3 `data.subtotal` kiểm tra trước khi chèn hàng.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ.
- [ ] 3.2 Chạy lại `repro-EDIT-21` bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-EDIT-21), `changes.csv`, `tests.csv`, `daily.csv`.
