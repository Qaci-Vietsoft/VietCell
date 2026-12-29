# Design

- `params_raw.split(|c: char| c == ';' || c == ',' || c.is_whitespace())`, bỏ phần rỗng.
- Dấu ngăn đối số: `;` khi locale vi-VN (cùng điều kiện `vi` đang dùng cho `parse_entry`), `,` khi
  khác. Chuỗi: `LAMBDA(p1{sep}p2{sep}…{sep}body)`; không tham số: `LAMBDA(body)`.
- Giữ nguyên `parse_entry(&lambda_src, vi)` và phần lưu tên.
