# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main` khi múi giờ máy khác UTC. PIC đọc test.

## 2. Cài đặt

- [x] 2.1 `local_now_serial()` và bật `clock`/`wasmbind` cho chrono trong engine.
- [x] 2.2 Đặt `fixed_now` ở `calculation.rs` và `whatif_solver.rs`.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-07 bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-07), `changes.csv`, `tests.csv`, `daily.csv`.
