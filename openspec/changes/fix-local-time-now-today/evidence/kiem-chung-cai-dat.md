# Kiểm chứng cài đặt (agent cài đặt, tạm thời — chưa phải nghiệm thu)

Ngày: 2026-12-28. Bản cài đặt: `745f1c5`; gộp `main` ở `c0fcde5`.

## Thay đổi

- `crates/engine/src/calculation.rs`: `local_now_serial()` đọc `chrono::Local::now()` (giờ địa phương
  của hệ điều hành) và đổi sang sê-ri hệ 1900; đặt `calc.fixed_now = Some(local_now_serial())` mỗi lần
  tính lại toàn bộ, nên mọi ô dùng cùng một thời điểm.
- `crates/engine/src/cmd/whatif_solver.rs`: `Calc` của Solver cũng đặt `fixed_now`.
- `crates/engine/Cargo.toml`: chrono bật `clock` và `wasmbind` (như `vietcell-ui`). `Cargo.lock` không
  đổi. CI chỉ kiểm wasm cho `vietcell-io`, `vietcell-pdf`.

## Kết quả

| Lệnh | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test local_time_now_scenarios` | 2/2 đạt (trên gốc: test giờ địa phương đỏ, NOW lệch đúng 7 giờ) |
| `cargo test -p vietcell-engine --no-fail-fast` | 56 tệp test, không có test đỏ |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` | sạch |

Tệp scenario test độc lập không bị sửa (sha256 `6292f80be782e690…`).

## Hạn chế đã biết

- `gridcraft_calc::evaluate_expr` (Evaluate Formula, đối số hàm tiếng Việt) vẫn dùng đồng hồ UTC của
  thư viện.
- Khoảng 00:00–07:00 (ngày địa phương đi trước UTC) chỉ được kiểm khi chạy test vào giờ đó.
