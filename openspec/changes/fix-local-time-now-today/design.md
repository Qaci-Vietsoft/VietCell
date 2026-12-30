# Design

## Bối cảnh

`gridcraft_calc::Calc` có trường công khai `fixed_now: Option<f64>`; khi có giá trị, `Calc::now()` dùng
nó thay cho `now_serial()` (UTC). VietCell tạo `Calc` ở `crates/engine/src/calculation.rs` (luồng
`vietcell-calculate`) và `crates/engine/src/cmd/whatif_solver.rs`.

## Quyết định

- Thêm hàm `local_now_serial()` trong engine: lấy `chrono::Local::now()`, đổi sang sê-ri hệ 1900
  (ngày giờ địa phương naive → số ngày từ 30/12/1899 + phần ngày). Bật `features = ["clock",
  "wasmbind"]` cho chrono trong `vietcell-engine` (giống `vietcell-ui`, đã có trong đồ thị build).
- Đặt `calc.fixed_now = Some(local_now_serial())` ngay sau `Calc::new()` ở cả hai chỗ; đọc một lần
  mỗi lần tính lại nên mọi ô dùng cùng thời điểm.
- Nếu `Local` không xác định được offset (chrono trả về UTC), giữ hành vi như cũ.
- Hệ 1904: `gridcraft` đổi sê-ri 1900 sang hệ của sổ tính trong `NOW`/`TODAY` (`serial_in_system`), nên
  chỉ cần đưa sê-ri 1900.

## Rủi ro

- Test dùng giờ cố định không bị ảnh hưởng (chưa test nào đặt `fixed_now`); test so `NOW()` với giờ
  máy cần dùng giờ địa phương.
- `evaluate_expr` của thư viện vẫn UTC (xem proposal, "Không làm").
