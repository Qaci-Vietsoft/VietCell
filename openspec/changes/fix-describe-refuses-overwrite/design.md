# Design

- Sau khi tính số hàng/cột của bảng kết quả, dựng vùng kết quả từ `dest`; nếu vùng đó giao vùng đầu vào
  hoặc có ô không trống (giá trị khác Blank hoặc công thức) thì trả `Outcome::failed` với
  `t!("Destination range already contains data.")` (đã có bản dịch) và vùng đích.
- Kết quả thành công nêu vùng đã ghi.
