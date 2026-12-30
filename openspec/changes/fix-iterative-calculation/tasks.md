# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho
      requirement mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Thêm thiết lập tính lặp vào `Workbook`; `recalculate` truyền thiết lập cho `gridcraft-calc`.
- [ ] 2.2 `formulas.calculationOptions` đọc/ghi thiết lập trên sổ, chỉ đổi tham số được nêu, từ chối giá trị sai; bỏ
      `CalcOptions` thread-local.
- [ ] 2.3 Lưu và đọc `calcPr iterate`, `iterateCount`, `iterateDelta` trong XLSX; thêm trường vào
      `FileWorkbook` và bản tự lưu.
- [ ] 2.4 Sửa `docs/formulas.md` (thiết lập tính lặp đã tích hợp; nêu giới hạn chưa báo lý do dừng).

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine -p vietcell-io -p vietcell-model` không có
      test mới đỏ; clippy, fmt sạch.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-09 (ca C-07) bằng CLI, kiểm `calcPr` trong tệp đã lưu.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-09), `changes.csv`, `tests.csv`, `daily.csv`.
