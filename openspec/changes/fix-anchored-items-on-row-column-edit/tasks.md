# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Hàm điều chỉnh chung gọi từ mọi lệnh chèn/xoá hàng, cột, ô.
- [ ] 2.2 Hình, ảnh, hộp văn bản, biểu đồ, sparkline: dời neo/vùng; xoá hình bị xoá hết vùng phủ; đánh
      dấu hỏng chuỗi và sparkline; báo.
- [ ] 2.3 PivotTable: dời nguồn và đích; làm mới xoá hết kết quả cũ.
- [ ] 2.4 Kịch bản: dời ô; đánh dấu hỏng; áp dụng kịch bản hỏng thất bại.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-ANA-01/02/03 (`R01.vcs`, `U4.vcs`, `R02.vcs`, `R03.vcs`) bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-ANA-01/02/03), `changes.csv`, `tests.csv`, `daily.csv`.
