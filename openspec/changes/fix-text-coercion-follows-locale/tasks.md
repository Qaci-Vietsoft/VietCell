# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 Chép nguyên `gridcraft-core` bản `0f2589b` vào repo, khai `[patch]`, ghi nguồn gốc
      (`third_party/gridcraft/sources.json`, `ATTRIBUTION.md`); `cargo xtask` về giấy phép, tầng,
      khả năng truy cập vẫn đạt. Commit riêng, chưa sửa gì.
- [ ] 2.2 Thêm điểm đặt quy ước locale (thread-local, guard) trong bản vá; `parse_plain`, `parse_date`,
      `parse_number_text_in`, `parse_input` đọc theo quy ước; mặc định en-US như cũ. Test riêng trong
      bản vá.
- [ ] 2.3 Engine đặt quy ước theo locale dữ liệu trong luồng `vietcell-calculate` và Solver;
      `data.setLocale` làm tính lại toàn bộ.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` và `cargo test -p vietcell-ui --test it`
      không có test mới đỏ; clippy, fmt sạch; build wasm đạt.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-01, RT-CALC-10 (`qa/retest-2026-12-21/cong-thuc.md`) bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-01, RT-CALC-10), `changes.csv`, `tests.csv`, `daily.csv`.
