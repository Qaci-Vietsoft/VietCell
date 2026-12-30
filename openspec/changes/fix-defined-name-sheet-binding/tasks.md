# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `formula.defineName` có `definition`: xác định phạm vi trước, rồi gắn tên trang (trang đang
      hoạt động hoặc trang phạm vi) cho tham chiếu không kèm trang trước khi lưu, cả khi thay định nghĩa.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` và `cargo test -p vietcell-ui --test it`
      không có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-17 (ca R-15), QA-CALC04-01 (E2), QA-CP-01 (N1, N7) bằng CLI, kèm lưu
      XLSX và mở lại.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-17, QA-CALC04-01, QA-CP-01), `changes.csv`, `tests.csv`,
      `daily.csv`.
