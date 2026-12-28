# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho hai
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `crates/model/src/display.rs::moment`: tách sê-ri `0 ≤ x < 1` (hệ 1900) thành ngày 0 và giờ.
- [ ] 2.2 Test đơn vị cho mẫu giờ, AM/PM, ngày 0, hệ 1904.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt; `cargo test -p vietcell-model -p vietcell-numfmt -p vietcell-engine`
      không có test mới đỏ.
- [ ] 3.2 Chạy lại tái hiện CALC-23 trong `qa/retest-2026-12-21/cong-thuc.md` bằng CLI.
- [ ] 3.3 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.4 Cập nhật `defects.csv` (RT-X-03), `changes.csv`, `tests.csv`, `daily.csv`.
