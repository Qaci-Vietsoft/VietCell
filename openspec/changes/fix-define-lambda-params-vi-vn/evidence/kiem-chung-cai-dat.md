# Kiểm chứng cài đặt (agent cài đặt, tạm thời — chưa phải nghiệm thu)

Ngày: 2026-12-29. Bản cài đặt: `70cda6a`.

## Thay đổi

- `crates/engine/src/cmd/auditing.rs::define_lambda`: tách danh sách tham số theo `;`, `,` hoặc khoảng
  trắng, rồi ghép `LAMBDA(tham số…; thân)` bằng dấu ngăn đối số của locale (`;` ở vi-VN, `,` ở en-US)
  trước khi đọc công thức. Trước đây luôn ghép bằng `,`, nên ở vi-VN dấu phẩy bị hiểu là dấu thập
  phân và lệnh báo "Invalid formula at position …".
- `docs/huong-dan-su-dung/README.md`: bỏ cảnh báo "Nút Định nghĩa LAMBDA đang lỗi".

## Kết quả

| Lệnh | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test define_lambda_scenarios` | 15/15 đạt (trên gốc: 10 đỏ, 5 đạt) |
| `cargo test -p vietcell-engine --no-fail-fast` | không có test đỏ (doctest `docs/commands.md` lần đầu báo thiếu rlib do hai build chạy cùng thư mục target; chạy lại riêng: đạt) |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` | sạch |
| `cargo test -p vietcell-ui --no-fail-fast` | 53 đỏ, trùng tên từng ca với `main`; không có ca đỏ mới |

Tệp scenario test độc lập không bị sửa (sha256 `74f303fe…`).


## Kiểm lại trên thư mục build riêng (2026-12-29)

Các lần chạy trước dùng chung thư mục build với worktree khác nên được làm lại ở `target/wt-clippy`,
touch mọi tệp nguồn trước khi build, `CARGO_INCREMENTAL=0`:
fmt sạch; clippy toàn workspace sạch; engine 58 nhóm đạt, 1 test đỏ là `qa_fuzz::qa_fuzz_large_data_stays_within_time_bounds` (test đo thời gian, đỏ thất thường khi máy đang build song song; đạt khi chạy riêng ở các lần trước); `vietcell-ui` 53 đỏ, trùng tên từng ca với main. Tái hiện RT-CALC-03 bằng CLI (bản build sạch): LAMBDA hai tham số khai báo bằng `;` cho 6 và 20.
