# Tasks

## 1. Duyệt G1 và kiểm thử độc lập trước code
- [ ] 1.1 Người duyệt xác nhận G1 cho `proposal.md` và các delta `spec.md`; chạy `openspec validate add-pictures-shapes-and-textboxes --strict` đạt.
- [ ] 1.2 Agent kiểm thử độc lập viết scenario tests cho `object.*`, `page.setHeaderFooter`, `insert.equation` từ delta spec đã duyệt và lưu lượt RED.

## 2. Mô hình và lệnh engine (adapt từ GridCraft)
- [ ] 2.1 Hoàn thiện kiểu đối tượng ảnh/hình/hộp văn bản và cấu hình đầu/chân trang trong `crates/model/`.
- [ ] 2.2 Cài đặt `object.insertImage`, `object.insertShape`, `object.insertTextBox`, `object.update`, `object.delete` trong `crates/engine/src/cmd/`, kèm unit test và undo một bước.
- [ ] 2.3 Cài đặt `page.setHeaderFooter` và `insert.equation`, nối đầu/chân trang vào in và xuất PDF.
- [ ] 2.4 Bổ sung round trip XLSX cho đối tượng và đầu/chân trang trong `crates/io/`.
- [ ] 2.5 Cập nhật `crates/i18n/locales/vi-VN.toml` và ghi provenance GridCraft vào `ATTRIBUTION.md` + `third_party/gridcraft/sources.json`.

## 3. Giao diện và xác minh
- [ ] 3.1 Thêm chọn/kéo/đổi kích thước đối tượng, hộp thoại chèn và điều khiển ribbon/CLI reachability trong `crates/ui/`.
- [ ] 3.2 Cập nhật `docs/process/wbs.csv` (CEL-03.3, CEL-03.8) chỉ sau khi có bằng chứng.
- [ ] 3.3 Agent kiểm thử độc lập chạy xác minh GREEN trên bản build, lưu bằng chứng và `test-report.md`; chạy `cargo xtask ci --no-skips` đạt.
