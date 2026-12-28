# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Lớp lưu ô chuẩn hoá giá trị văn bản về NFC.
- [ ] 2.2 `cell.set` chuẩn hoá công thức gõ vào trước khi phân tích.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-model -p vietcell-engine` không có test mới đỏ;
      clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-EDIT-03 bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-EDIT-03), `changes.csv`, `tests.csv`, `daily.csv`.
