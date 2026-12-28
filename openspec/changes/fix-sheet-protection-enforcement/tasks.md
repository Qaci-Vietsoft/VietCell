# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết
      `crates/engine/tests/protection_enforcement_scenarios.rs` cho từng scenario của delta; chạy
      thấy đỏ trên `main`. PIC đọc test.
      (Agent kiểm thử đã viết 36 test ngày 28/12/2026, commit 706fd7e: 4 đạt, 32 đỏ trên
      75168dc. Còn chờ PIC đọc test và quyết định điểm mơ hồ "điền A1:A2 hỗn hợp" trong
      `evidence/scenario-tests-pre-implementation.md`.)

## 2. Cài đặt

- [x] 2.1 Thêm hàm kiểm tra bảo vệ chung trong `crates/engine/src/cmd/review_protect.rs`.
- [x] 2.2 Gọi hàm này trong mọi lệnh ghi ô nêu ở scenario "Every write path refuses a locked cell".
      (Cài đặt khác design mục 2: kiểm tra chung `check_protected_writes` chạy một lần ở
      `session/execute.rs` sau mọi lệnh hoàn tác được, so trang đã bảo vệ trước/sau và khôi phục
      khi chạm ô khoá, nên lệnh mới không thể bỏ sót. `edit.fill`, `home.fillDown/Right` kiểm
      tra thêm cả khối trước khi chạy bằng `check_range_write`. Miễn: history.*, file.*,
      recovery.*, chèn/xoá hàng cột, vốn đã tự kiểm tra tùy chọn insert/delete.)
- [x] 2.3 Dán dùng biến thể trả danh sách ô bị chặn, giữ kết quả một phần.
- [x] 2.4 `review.protectWorkbook`: lưu mật khẩu dạng băm khi bật; kiểm tra khi tắt.
- [x] 2.5 Thêm thông báo vi-VN mới vào `crates/i18n/locales/vi-VN.toml`.
- [x] 2.6 Test duyệt registry: mọi lệnh ghi ô thất bại trên ô khoá của trang được bảo vệ.

## 3. Kiểm chứng

- [x] 3.1 Test scenario và test registry đạt; `cargo test -p vietcell-engine` không có test mới đỏ.
- [x] 3.2 Chạy lại `qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-13.txt` và `repro-EDIT-15.txt`.
- [x] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
      (Vòng 1 trên 876d0aa: CHƯA ĐẠT, 2 lỗi Cao QA-PSE-01/02, đã sửa ở 930b9b5. Vòng 2 trên 09036c7:
      không còn lỗi Cao/Chặn; còn Trung bình QA-PSE-02 (lệnh không đổi gì trên ô khoá vẫn báo xong),
      QA-PSE-03, 04, 06 và Thấp QA-PSE-05, ghi vào `defects.csv`, chờ PIC phân loại.)
- [x] 3.4 Gỡ cảnh báo bảo vệ trong `docs/huong-dan-su-dung/README.md`; cập nhật `defects.csv`
      (RT-EDIT-13, RT-EDIT-15), `changes.csv`, `tests.csv`, `daily.csv`.
