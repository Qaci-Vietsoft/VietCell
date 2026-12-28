# Kiểm chứng cài đặt (agent cài đặt, tạm thời — chưa phải nghiệm thu)

Ngày: 2026-12-28/29. Bản cài đặt: `120f1d6` (gộp `main` ở `79709ed`); sửa D1 của QA vòng 1 ở `8971958`;
test đơn vị ở `1c4898a`.

## Thay đổi

- `crates/model/src/display.rs::moment`: ở hệ 1900, sê-ri `0 ≤ x < 1` là "ngày 0" (00/01/1900, thứ
  Bảy) cộng phần giờ, thay vì `None` (ô trống). Giá trị âm và hệ 1904 giữ nguyên cách cũ.
- `crates/numfmt/src/parse/datetime.rs`: `m` đứng ngay trước trường giây (bỏ qua `:`, khoảng trắng,
  `.`) là phút, như Excel (`mm:ss`). Trước đây chỉ `m` sau giờ mới là phút, nên `0:05:30` với `mm:ss`
  hiện `01:30` (lỗi D1 do QA vòng 1 tìm thấy; lỗi có sẵn nhưng trước bị che vì ô trống).
- Test đơn vị: `a_time_without_a_date_keeps_its_clock`, `the_1904_system_has_a_real_day_at_serial_zero`
  (model), `m_before_a_second_is_a_minute` (numfmt).

## Kết quả

| Lệnh | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test time_only_display_scenarios` | 8/8 đạt |
| `cargo test -p vietcell-model -p vietcell-numfmt -p vietcell-engine` | không có test đỏ (QA vòng 2: engine 658/0, numfmt 95/0; model lib 87/0) |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` | sạch |
| Tái hiện CALC-23, EDIT-02, D1 bằng CLI | `12:30:00`, `12:00`, `23:58`, `00:01`; `0:05:30` + `mm:ss` → `05:30` |

Tệp scenario test độc lập không bị sửa (sha256 `398e2f777034d235…`).

## Còn mở (ghi vào `defects.csv`)

- D1b: `mm` cách `ss` bởi chữ/ký tự thoát (`mm\:ss`, `mm"m"ss"s"`) vẫn là tháng.
- D2: giây lẻ làm tròn trước khi ghi phần lẻ. D3–D6: lỗi có sẵn/ngoài phạm vi.
- S15 (lưới giao diện) chưa kiểm bằng tay.
