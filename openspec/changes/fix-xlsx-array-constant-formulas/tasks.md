# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [x] 2.1 Bọc công thức `{=…}` khi tạo `Formula`; test đơn vị ở `crates/io`.

## 3. Kiểm chứng

- [x] 3.1 Scenario test đạt; `cargo test -p vietcell-io -p vietcell-engine` không có test mới đỏ;
      clippy, fmt sạch.
- [x] 3.2 Chạy lại tái hiện QA-A-01 bằng CLI.
- [x] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [x] 3.4 Cập nhật `defects.csv` (QA-A-01), `changes.csv`, `tests.csv`, `daily.csv`.
