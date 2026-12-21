# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết
      `crates/engine/tests/protection_enforcement_scenarios.rs` cho từng scenario của delta; chạy
      thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Thêm hàm kiểm tra bảo vệ chung trong `crates/engine/src/cmd/review_protect.rs`.
- [ ] 2.2 Gọi hàm này trong mọi lệnh ghi ô nêu ở scenario "Every write path refuses a locked cell".
- [ ] 2.3 Dán dùng biến thể trả danh sách ô bị chặn, giữ kết quả một phần.
- [ ] 2.4 `review.protectWorkbook`: lưu mật khẩu dạng băm khi bật; kiểm tra khi tắt.
- [ ] 2.5 Thêm thông báo vi-VN mới vào `crates/i18n/locales/vi-VN.toml`.
- [ ] 2.6 Test duyệt registry: mọi lệnh ghi ô thất bại trên ô khoá của trang được bảo vệ.

## 3. Kiểm chứng

- [ ] 3.1 Test scenario và test registry đạt; `cargo test -p vietcell-engine` không có test mới đỏ.
- [ ] 3.2 Chạy lại `qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-13.txt` và `repro-EDIT-15.txt`.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Gỡ cảnh báo bảo vệ trong `docs/huong-dan-su-dung/README.md`; cập nhật `defects.csv`
      (RT-EDIT-13, RT-EDIT-15), `changes.csv`, `tests.csv`, `daily.csv`.
