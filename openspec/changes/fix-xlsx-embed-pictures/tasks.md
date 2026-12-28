# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho bốn
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Kho ảnh trong `Workbook`; `object.insertImage` lưu dữ liệu ảnh.
- [ ] 2.2 Ghi ảnh vào XLSX (drawing + media) kèm neo, kích thước, văn bản thay thế.
- [ ] 2.3 Đọc ảnh từ XLSX; ghép với `_vc_objects`; cảnh báo theo từng ảnh.
- [ ] 2.4 Sổ cũ chỉ có đường dẫn: nạp từ đường dẫn hoặc cảnh báo ảnh thiếu.
- [ ] 2.5 In/PDF vẽ ảnh từ kho; cập nhật `docs/file-formats.md` và hướng dẫn sử dụng.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-io -p vietcell-engine` không có test mới đỏ;
      hai lần lưu giống từng byte; PDF có ảnh vẫn xuất được.
- [ ] 3.2 Tái hiện RT-ANA-08 bằng CLI: chèn ảnh, lưu, xoá ảnh gốc, mở lại → ảnh còn.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-ANA-08), `changes.csv`, `tests.csv`, `daily.csv`.
