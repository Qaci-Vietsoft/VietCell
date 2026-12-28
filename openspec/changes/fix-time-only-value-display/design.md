# Design

## Quyết định

- Trong `display::moment`, với hệ 1900 và `0 ≤ number < 1`: lấy giờ bằng `serial::time_from_serial`
  và trả `Moment { year: 1900, month: 1, day: 0, weekday: 5 (thứ Bảy, đếm từ thứ Hai = 0), … }`.
  Mọi trường hợp khác giữ nguyên đường `serial::split`.
- Không đổi `date_from_serial`/`split`: các hàm tính ngày (DATE, YEAR, điền chuỗi ngày) vẫn coi sê-ri
  0 là không phải ngày, giống hiện tại. Change này chỉ sửa phần hiển thị.
- Kiểm tra bộ định dạng chấp nhận `day = 0` (định dạng `dd` → `00`, `d` → `0`); thêm test đơn vị
  trong `crates/model` cho mẫu giờ, AM/PM, ngày 0.
