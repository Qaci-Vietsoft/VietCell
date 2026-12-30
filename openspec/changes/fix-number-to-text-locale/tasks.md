# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt (sau khi `fix-text-coercion-follows-locale` đã merge)

- [ ] 2.1 Bản vá core: `Value::to_text` in số theo quy ước locale; `number_to_text` giữ nguyên cho bộ in
      công thức. Quy ước thêm ký hiệu tiền và vị trí.
- [ ] 2.2 Chép nguyên `gridcraft-functions` và `gridcraft-numfmt` bản `0f2589b` vào bản vá, khai
      `[patch]`, ghi nguồn gốc; commit riêng, chưa sửa gì.
- [ ] 2.3 `FIXED`, `DOLLAR` dùng dấu và ký hiệu tiền của quy ước; test riêng trong bản vá.
- [ ] 2.4 `TEXT` đổi mã từ quy ước locale sang dạng chuẩn (bỏ qua đoạn ngày giờ, ngoặc kép, ngoặc
      vuông) và in chữ số bằng dấu của quy ước; test riêng trong bản vá.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-engine` và `cargo test -p vietcell-ui --test it`
      không có test mới đỏ; clippy, fmt sạch; build wasm đạt.
- [ ] 3.2 Chạy lại tái hiện RT-CALC-12 (`qa/retest-2026-12-21/cong-thuc.md`, ca L-10, L-11, L-12) bằng
      CLI, kèm lưu XLSX và mở lại.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-CALC-12), `changes.csv`, `tests.csv`, `daily.csv`.
