# Kiểm chứng cài đặt (agent cài đặt, tạm thời — chưa phải nghiệm thu)

Ngày: 2026-12-28. Bản: `181dd0e` trên nhánh `fix-insert-pushing-data-off-grid` (gốc `1f5a701`).

## Thay đổi

- `crates/engine/src/cmd/row_col_ops.rs`: thêm `content_pushed_off` (ô đầu tiên theo hàng rồi cột có
  giá trị/công thức, ghi chú, bình luận hoặc siêu liên kết trong dải sẽ bị đẩy ra ngoài lưới; định dạng
  không tính, ô tràn của mảng động không tính vì được tính lại) và `pushed_off_refusal` (thông báo có
  tham số `{cell}`). `row.insert` và `column.insert` kiểm tra trước khi dịch: dải mất là
  `max(MAX - count + 1, vị trí chèn)` đến hết lưới.
- `crates/engine/src/cmd/filter_outline.rs`: `data.subtotal` kiểm tra trước khi chèn hàng tổng phụ,
  với dải `inserted + 1` hàng cuối (tính từ hàng tổng phụ đầu tiên), dùng cùng thông báo.
- `crates/i18n/locales/vi-VN.toml`: bản dịch "Không thể chèn: ô {cell} có dữ liệu sẽ bị đẩy ra ngoài
  trang tính. Hãy xoá hoặc di chuyển dữ liệu đó trước."

## Kết quả

| Lệnh | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test insert_off_grid_scenarios` | 17/17 đạt (trên gốc: 12 đỏ, 5 đạt) |
| `cargo test -p vietcell-engine -p vietcell-i18n --no-fail-fast` | 59 tệp test, không có test đỏ |
| `cargo test -p vietcell-ui --no-fail-fast` | 59 test đỏ, trùng tên từng ca với `main` gốc (RT-CI-02 có sẵn); không có test đỏ mới |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` | sạch |

Tệp scenario test độc lập không bị sửa (sha256 `f13097148b69d146…`).
