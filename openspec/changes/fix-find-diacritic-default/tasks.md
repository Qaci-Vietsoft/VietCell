# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [x] 2.1 Mặc định `ignoreAccents = false` cho `edit.find`, `edit.findAll`, `edit.replace`; hộp thoại
      mở với ô bỏ qua dấu không được chọn.
- [x] 2.2 Bỏ cảnh báo trong `docs/huong-dan-su-dung/README.md`; cập nhật `docs/commands.md` nếu cần.

## 3. Kiểm chứng

- [x] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ; clippy, fmt sạch.
- [x] 3.2 Chạy lại tái hiện RT-EDIT-04 bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-EDIT-04), `changes.csv`, `tests.csv`, `daily.csv`.
