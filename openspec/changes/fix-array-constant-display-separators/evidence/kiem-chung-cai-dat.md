# Kiểm chứng cài đặt (agent cài đặt, tạm thời — chưa phải nghiệm thu)

Ngày: 2026-12-28. Bản cài đặt: `9c8acbd`; gộp `main` ở `3a8cf6a`.

## Thay đổi

- `crates/engine/src/calculation.rs::display_formula`: đếm độ sâu `{}`; trong hằng mảng, dấu phẩy
  (ngăn cột) hiển thị `\` và dấu chấm phẩy (ngăn hàng) hiển thị `;`. Ngoài mảng giữ như cũ.

## Kết quả

| Lệnh | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test array_constant_display_scenarios` | 9/9 đạt (trên gốc: 6 đỏ, 3 đạt) |
| `cargo test -p vietcell-engine --no-fail-fast` | 56 tệp test, không có test đỏ |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` | sạch |

Tệp scenario test độc lập không bị sửa (sha256 `2dde633ab75da79c…`).
