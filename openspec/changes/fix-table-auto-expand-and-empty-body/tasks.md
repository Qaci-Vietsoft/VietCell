# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `cell.set` mở rộng bảng khi gõ ở hàng ngay dưới (không hàng tổng), điền công thức cột, một bước
      hoàn tác.
- [ ] 2.2 `row.delete` xoá hết hàng dữ liệu thì bảng giữ một hàng dữ liệu trống (và hàng tổng), không kéo
      dữ liệu ngoài bảng vào.
- [ ] 2.3 `insert.table` báo các nhãn tiêu đề đã đổi.
- [ ] 2.4 `table.convertToRange` báo số công thức đã viết lại.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt.
- [ ] 3.2 `cargo test --workspace` và `cargo test -p vietcell-ui --test it` không có test mới đỏ so
      với `main`; `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` sạch.
- [ ] 3.3 Chạy lại tái hiện RT-EDIT-23, RT-EDIT-24, RT-EDIT-25, RT-EDIT-26 bằng CLI.
- [ ] 3.4 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.5 Cập nhật `defects.csv` (RT-EDIT-23, RT-EDIT-24, RT-EDIT-25, RT-EDIT-26), `changes.csv`,
      `tests.csv`, `daily.csv`.
