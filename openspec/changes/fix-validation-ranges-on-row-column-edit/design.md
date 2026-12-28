# Design

- Trong bốn hàm `adjust_structural_ranges_for_{row,col}_{insert,delete}`: duyệt `sheet.validations`,
  dời từng `ranges[i]` bằng cùng hàm `shift_range_for_*` đang dùng cho CF; với xoá, vùng trả `None`
  (nằm trọn trong phần xoá) bị bỏ; ràng buộc không còn vùng nào bị bỏ khỏi `sheet.validations`.
- `ValidationKind::Range { source }`: dời `source` cùng cách (nguồn ở cùng trang).
- Hoàn tác: các lệnh này đã chụp cả trang trước khi chạy, nên không cần thêm gì.
