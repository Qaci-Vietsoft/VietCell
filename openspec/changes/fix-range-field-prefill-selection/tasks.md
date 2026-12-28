# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test trong
      `crates/ui/tests/it/` cho năm scenario của delta; chạy thấy đỏ trên `main` ở các scenario
      bị lỗi. PIC đọc test.
      (Commit 67236a3; 2/5 đỏ trên `main`. Còn chờ PIC đọc test.)

## 2. Cài đặt

- [x] 2.1 `crates/ui/src/sheet_tabs.rs`: bôi đen giá trị điền sẵn khi đặt focus ban đầu của hộp
      thoại; giữ đường `gained_focus()` cho Tab và bấm chuột từ ngoài vào.
- [x] 2.2 Sửa trợ giúp gõ (không đổi điều kiểm tra) của sáu test đỏ vì giá trị bị nối:
      `bigfeatures::reaches_analysis_describe`, `bigfeatures::reaches_whatif_data_table`,
      `bigfeatures::reaches_whatif_goal_seek`, `data_outline::reaches_data_consolidate`,
      `files::reaches_collab_lock_range`, `objects::reaches_sparkline_clear`.

## 3. Kiểm chứng

- [x] 3.1 Scenario test đạt; sáu test ở 2.2 đạt; `cargo test -p vietcell-ui --test it` không có
      test mới đỏ so với `main` (so tên từng ca).
      (53 đỏ, đều có sẵn trong 59 của `main`; xem `evidence/kiem-chung-cai-dat.md`.)
- [ ] 3.2 Chạy thử bản build: chọn A1, mở **Khoá vùng**, gõ `B2:C3`, OK → lệnh khoá đúng B2:C3.
- [x] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
      (87cf832: 5/5 scenario + 11/11 test QA đạt, 0 test mới đỏ; chưa chạy thử GUI bằng tay.)
- [x] 3.4 Cập nhật `defects.csv` (RT-X-10, RT-CI-02), `changes.csv`, `tests.csv`, `daily.csv`.
