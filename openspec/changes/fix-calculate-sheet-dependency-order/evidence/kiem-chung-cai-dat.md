# Kiểm chứng cài đặt (agent cài đặt, tạm thời — chưa phải nghiệm thu)

Ngày: 2026-12-29. Bản cài đặt: `9babdbc` (test độc lập ở `747c203`).

## Thay đổi

- `crates/engine/src/cmd/auditing.rs::calculate_sheet`: thay vì tính từng công thức riêng lẻ bằng
  `evaluate_expr` trên giá trị cũ, dựng bản sao sổ tính, biến công thức của mọi trang khác thành hằng
  (giữ giá trị đang lưu, như Shift+F9 của Excel), rồi chạy `Calc::recalc_all` trên một luồng riêng có
  ngăn xếp 32 MiB (như tính lại toàn bộ). Kết quả của trang đang chọn được chép lại, `dirty: false`.
- `crates/engine/src/session/execute.rs`: `formulas.calculateSheet`, như `formula.recalculate`, không bị
  đánh dấu "cũ" lại sau lệnh ở chế độ thủ công (trước đây bước này xoá ngay kết quả vừa tính).

## Kết quả

| Lệnh | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test calculate_sheet_scenarios` | 9/9 đạt (trên gốc: 6 đỏ, 3 đạt) |
| `cargo test -p vietcell-engine --no-fail-fast` | 59 nhóm kết quả, không có test đỏ |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` | sạch |
| `cargo test -p vietcell-ui --no-fail-fast` | 53 đỏ, trùng tên từng ca với `main`; không có ca đỏ mới |

Tệp scenario test độc lập không bị sửa (sha256 `998d21d207b1a11b…`).

## Hạn chế đã biết

- `NOW()`/`TODAY()` trong lệnh này dùng đồng hồ của `Calc` (UTC của thư viện) cho đến khi
  `fix-local-time-now-today` vào `main`.


## Kiểm lại trên thư mục build riêng (2026-12-29)

Các lần chạy trước dùng chung thư mục build với worktree khác nên được làm lại ở `target/wt-clippy`,
touch mọi tệp nguồn trước khi build, `CARGO_INCREMENTAL=0`:
fmt sạch; engine 59 nhóm đạt, 0 lỗi; clippy toàn workspace sạch; `vietcell-ui` 53 đỏ, trùng tên từng ca với main. Tái hiện RT-CALC-05 bằng CLI (bản build sạch, chế độ thủ công, A1 đổi 1→3, `formulas.calculateSheet`): A1:C1 = 3; 30; 31 (đúng thứ tự phụ thuộc).
