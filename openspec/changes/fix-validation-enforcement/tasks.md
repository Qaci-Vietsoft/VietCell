# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Tính ràng buộc công thức tuỳ chỉnh với giá trị mới.
- [ ] 2.2 Bước kiểm ràng buộc sau các lệnh dán, điền, Flash Fill, thay thế; dán một phần; thông báo vi-VN.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-EDIT-06 (`repro-EDIT-06`, `repro-EDIT-06b`) bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-EDIT-06, QA-X04-O1), `changes.csv`, `tests.csv`, `daily.csv`.
