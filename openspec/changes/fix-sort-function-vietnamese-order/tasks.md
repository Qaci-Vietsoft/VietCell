# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt (sau khi `fix-text-coercion-follows-locale` đã merge)

- [ ] 2.1 Bản vá `gridcraft-core`: quy ước của luồng tính thêm hàm so văn bản; `compare_text` dùng hàm
      này khi có, mặc định như bản gốc; test riêng trong bản vá.
- [ ] 2.2 Engine đặt `VietnameseCollation::text_order` khi locale dữ liệu là tiếng Việt, ở luồng
      `vietcell-calculate` và Solver.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` và `cargo test -p vietcell-ui --test it`
      không có test mới đỏ; clippy, fmt sạch; build wasm đạt.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-11 (`qa/retest-2026-12-21/cong-thuc.md`, ca T-03 đến T-15, L-15)
      bằng CLI; đo thời gian `SORT` 10.000 dòng trước và sau.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-11), `changes.csv`, `tests.csv`, `daily.csv`.
