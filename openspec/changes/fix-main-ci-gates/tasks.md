# Tasks

## 1. Test theo scenario

- [ ] 1.1 Agent kiểm thử độc lập viết scenario test từ proposal và delta. Chưa làm: change này sửa cổng
      CI theo yêu cầu trực tiếp của PIC để phát hành `v0.1.0`; ghi là bỏ qua cổng.

## 2. Cài đặt

- [x] 2.1 Thêm lại nút ribbon bị bỏ mất; binding cho `history.versionRestore`, `automation.script`.
- [x] 2.2 Tên truy cập cho combobox ribbon, ô chọn sắp xếp, ô chọn cột, bảng màu, ô Kịch bản lệnh.
- [x] 2.3 Chuyển chuỗi giao diện sang `t!`, sửa catalogue vi-VN.
- [x] 2.4 Lấy màu từ theme; cho phép `active_id` trong kiểm tra lệnh.
- [x] 2.5 Viết lại test giao diện theo ribbon mới; ảnh chụp; `docs/interface-testing.md`; test CLI theo
      RT-EDIT-04.

## 3. Kiểm chứng

- [x] 3.1 `cargo test -p vietcell-ui --test it` 366/366 đạt trên Windows.
- [ ] 3.2 `cargo xtask ci --no-skips` đạt trên máy và `ci-gate` xanh trên PR.
- [x] 3.3 Cập nhật `defects.csv` (RT-CI-02/03/04), `changes.csv`, `daily.csv`.
