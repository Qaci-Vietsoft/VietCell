# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test; chạy thấy
      đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [x] 2.1 Cắt không đổi ô; đánh dấu nguồn; cho phép cắt công thức.
- [x] 2.2 Dán sau khi cắt: chuyển ô, liên kết, ghi chú, bình luận; viết lại tham chiếu (cùng trang và
      khác trang); một bước hoàn tác; bỏ dấu cắt.

## 3. Kiểm chứng

- [x] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` không có test mới đỏ; bộ test giao diện
      không có ca đỏ mới; clippy, fmt sạch.
- [x] 3.2 Chạy lại tái hiện RT-EDIT-07 bằng CLI.
- [x] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [x] 3.4 Cập nhật `defects.csv` (RT-EDIT-07), `changes.csv`, `tests.csv`, `daily.csv`.
