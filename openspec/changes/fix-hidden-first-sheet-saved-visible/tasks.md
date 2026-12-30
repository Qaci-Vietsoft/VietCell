# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `spreadsheet::write` đánh dấu trang hiện đầu tiên là trang đang chọn; trang ẩn và ẩn sâu
      ở mọi vị trí giữ đúng trạng thái trong `workbook.xml`.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt.
- [ ] 3.2 `cargo test --workspace` và `cargo test -p vietcell-ui --test it` không có test mới đỏ so
      với `main`; `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` sạch.
- [ ] 3.3 Chạy lại tái hiện RT-EDIT-22 bằng CLI (lưu, mở lại, đọc `xl/workbook.xml`).
- [ ] 3.4 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.5 Cập nhật `defects.csv` (RT-EDIT-22), `changes.csv`, `tests.csv`, `daily.csv`.
