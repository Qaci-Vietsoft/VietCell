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

## Kiểm lại trên thư mục build riêng (2026-12-29)

Các lần chạy bộ test giao diện trước đó dùng chung thư mục build với worktree khác nên được làm lại:
thư mục `target/wt-clippy`, touch mọi tệp nguồn trước khi build, bản e4f87af (đã gộp main b1683fb).
fmt sạch; clippy toàn workspace sạch; `vietcell-ui` 54 đỏ, so tên với main (53): ca thêm duy nhất là
test đo thời gian `status_aggregates::selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds`
(chạy riêng 4 lần: 2 đạt, 2 đỏ khi máy đang build song song; change này chỉ sửa
`crates/engine/src/calculation.rs` phần hiển thị công thức, không liên quan). QA độc lập (agent) chạy
lại trên bản build sạch: ĐẠT (`test-report.md`).
