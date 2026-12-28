# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `analysis.describe` kiểm vùng kết quả trước khi ghi; nêu vùng đã ghi khi thành công.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-ANA-05 (`R08.vcs`) bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-ANA-05), `changes.csv`, `tests.csv`, `daily.csv`.
