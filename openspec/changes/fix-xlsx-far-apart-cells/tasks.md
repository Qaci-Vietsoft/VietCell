# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho ba
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `crates/io/src/spreadsheet.rs`: đọc trang theo luồng thay cho lưới đặc.
- [ ] 2.2 `array_metadata.rs`, `package/text_budget.rs`: thay giới hạn hình chữ nhật bằng giới
      hạn số ô có lưu; sửa test giới hạn hiện có theo giới hạn mới, ghi lý do.
- [ ] 2.3 Cập nhật bảng giới hạn trong `docs/file-formats.md`.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-io -p vietcell-engine` không có test mới đỏ;
      bộ tệp độc vẫn bị từ chối hoặc mở có cảnh báo, không panic.
- [ ] 3.2 Tái hiện RT-X-01 bằng CLI (A1 + XFD1048576, A1 + Z100000): lưu và mở lại được.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-X-01), `changes.csv`, `tests.csv`, `daily.csv`.
