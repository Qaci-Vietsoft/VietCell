# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `display.rs`: dấu hiệu ô chọn được xử lý như General trong `value` và `value_in_column`.
- [ ] 2.2 `grid.rs`: chỉ vẽ hộp kiểm và báo trạng thái chọn khi ô chọn giữ `TRUE`, `FALSE` hoặc trống.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-model -p vietcell-engine` và test UI liên quan không
      có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-EDIT-14 (`repro-EDIT-14.txt`) bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-EDIT-14), `changes.csv`, `tests.csv`, `daily.csv`.
