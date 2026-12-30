# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Kiểm `from`/`to`; ngôn ngữ chưa hỗ trợ trả `unsupported`.
- [ ] 2.2 Tra bảng thuật ngữ theo mục, báo mục nào chưa dịch được; quyết định `unsupported` /
      `partial` / `done-with-text` trước khi ghi ô đích.
- [ ] 2.3 Chuỗi mới qua `t!` và có bản vi-VN; sửa dòng **Ngôn ngữ** trong `docs/huong-dan-su-dung/README.md`
      ("lệnh trả lại nguyên văn") thành: chỉ dịch theo bảng thuật ngữ, ngoài bảng thì báo chưa dịch được.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` và test i18n không có test mới đỏ; clippy,
      fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-EDIT-28 (`repro-EDIT-28.txt`) bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-EDIT-28), `changes.csv`, `tests.csv`, `daily.csv`.
