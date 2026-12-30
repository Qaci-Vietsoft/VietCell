# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `FileWorkbook` có cờ bảo vệ cấu trúc; lưu XLSX chèn `workbookProtection lockStructure="1"`
      đúng vị trí trong `xl/workbook.xml`.
- [ ] 2.2 Mở XLSX đọc `workbookProtection` (cả tệp của ứng dụng khác); `export_book`/`import_book`
      chuyển `protect_workbook`.
- [ ] 2.3 Bỏ ghi chú "Bảo vệ sổ tính chưa được ghi vào tệp" trong `docs/huong-dan-su-dung/README.md`.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt.
- [ ] 3.2 `cargo test --workspace` và `cargo test -p vietcell-ui --test it` không có test mới đỏ so
      với `main`; `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` sạch.
- [ ] 3.3 Chạy lại tái hiện RT-EDIT-16 bằng CLI (`repro-EDIT-16.txt` rồi `repro-EDIT-16b.txt`).
- [ ] 3.4 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.5 Cập nhật `defects.csv` (RT-EDIT-16), `changes.csv`, `tests.csv`, `daily.csv`.
