# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `select.rs` nhận thẻ `[$…]` (ký hiệu, mã locale thập lục phân), thẻ sai báo lỗi riêng.
- [ ] 2.2 `literal.rs` in ký hiệu của thẻ đúng vị trí; `datetime.rs`, `is_temporal` và các bộ đọc khác
      bỏ qua nội dung ngoặc vuông.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-numfmt`, `cargo test -p vietcell-engine` và
      `cargo test -p vietcell-ui --test it` không có test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-22 (`home.numberFormat code="#,##0 [$₫-42A]"`), lưu XLSX và mở lại
      bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-22), `changes.csv`, `tests.csv`, `daily.csv`.
