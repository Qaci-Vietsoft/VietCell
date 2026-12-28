# Design

- Dựng bản sao `GBook` như hiện nay; với mọi trang **khác** trang đang chọn, bỏ `formula` của từng ô
  (giữ giá trị đã lưu), để bộ tính toán coi chúng là hằng.
- `let mut calc = gridcraft_calc::Calc::new(); calc.fixed_now = Some(calculation::local_now_serial())`
  nếu hàm đó có trên `main`, nếu chưa thì để mặc định; `calc.recalc_all(&mut shadow)`.
- Đọc giá trị kết quả của các ô công thức trên trang đang chọn từ `shadow.sheets[idx]` và ghi vào
  `cached`, `dirty: false` như mã hiện tại.
