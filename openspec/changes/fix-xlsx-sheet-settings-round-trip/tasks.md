# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho
      năm scenario mới của delta (lưu XLSX rồi mở lại qua lệnh; tệp mẫu do ứng dụng khác ghi);
      chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [x] 2.1 `crates/io/src/lib.rs`: thêm ràng buộc dữ liệu, khung nhìn trang, cấp phân cấp vào mô
      hình tệp.
- [x] 2.2 Ghi XLSX: ràng buộc dữ liệu, khung nhìn trang, phân cấp (tra tài liệu `rust_xlsxwriter`
      0.105 trước khi dùng API).
- [x] 2.3 Đọc XLSX: các phần trên, kèm cảnh báo khi phần tử hỏng.
- [x] 2.4 `crates/engine/src/cmd/file.rs`: chuyển đổi hai chiều giữa `Sheet` và `FileSheet`.
- [x] 2.5 Cập nhật `docs/file-formats.md` và mục chưa lưu được trong
      `docs/huong-dan-su-dung/README.md`.

## 3. Kiểm chứng

- [x] 3.1 Scenario test đạt; `cargo test -p vietcell-io -p vietcell-engine` không có test mới đỏ;
      hai lần lưu vẫn giống từng byte.
- [x] 3.2 Chạy lại các bước tái hiện RT-X-04 và RT-ANA-07 trong `qa/retest-2026-12-21/repro/`
      bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-X-04, RT-ANA-07), `changes.csv`, `tests.csv`, `daily.csv`.
