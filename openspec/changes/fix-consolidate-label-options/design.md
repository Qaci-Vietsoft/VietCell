# Design

- `top = if has_default(p, "topRow") { by_labels } else { topRow }`; tương tự `left` với `leftColumn`.
  `has_default` đã có trong tệp.
- Nhãn chỉ có ở một số vùng: đếm mỗi khoá nhãn xuất hiện ở bao nhiêu vùng; khoá có số vùng nhỏ hơn số
  vùng được ghi vào cảnh báo của kết quả (nếu hiện chưa báo).
