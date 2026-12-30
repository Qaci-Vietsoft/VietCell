# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Mô hình tệp có bộ lọc tự động; lưu XLSX ghi `<autoFilter>` và `filterColumn` đúng vị trí,
      cảnh báo khi bỏ điều kiện màu.
- [ ] 2.2 Mở XLSX đọc `<autoFilter>`; `import_book` khôi phục bộ lọc và phân loại hàng ẩn do bộ lọc.
- [ ] 2.3 `data.clearFilter`, `data.reapply`, `data.filterBy`, `data.advancedFilter` thất bại kèm lý do
      tiếng Việt khi không có bộ lọc hay dữ liệu để lọc; tài liệu không đổi.
- [ ] 2.4 Bỏ "bộ lọc" khỏi bảng mất dữ liệu khi lưu trong `docs/huong-dan-su-dung/README.md`.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt.
- [ ] 3.2 `cargo test --workspace` và `cargo test -p vietcell-ui --test it` không có test mới đỏ so
      với `main`; `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` sạch.
- [ ] 3.3 Chạy lại tái hiện RT-EDIT-29 (`repro-EDIT-29.txt` rồi `29b`) và RT-EDIT-30 (`30`, `30b`)
      bằng CLI.
- [ ] 3.4 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.5 Cập nhật `defects.csv` (RT-EDIT-29, RT-EDIT-30), `changes.csv`, `tests.csv`, `daily.csv`.
