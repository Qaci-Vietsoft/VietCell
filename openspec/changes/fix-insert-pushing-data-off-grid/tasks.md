# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho bốn
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.
      (Agent kiểm thử đã viết 17 test, commit d6c1436: 12 đỏ, 5 đạt trên gốc. Còn chờ PIC đọc test.)

## 2. Cài đặt

- [x] 2.1 Hàm tìm ô có nội dung ở dải hàng/cột biên.
- [x] 2.2 `row.insert`, `column.insert` kiểm tra trước khi dịch; thông báo vi-VN mới.
- [x] 2.3 `data.subtotal` kiểm tra trước khi chèn hàng.

## 3. Kiểm chứng

- [x] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ.
- [x] 3.2 Chạy lại `repro-EDIT-21` bằng CLI.
      (Tệp repro-EDIT-21.txt không có trong repo; QA dựng lại từ `chinh-sua.md`: row.insert/column.insert bị từ chối, nêu A1048576/XFD1.)
- [x] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [x] 3.4 Cập nhật `defects.csv` (RT-EDIT-21), `changes.csv`, `tests.csv`, `daily.csv`.
