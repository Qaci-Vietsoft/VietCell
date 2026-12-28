# Design

## Quyết định

- `display_formula(source, vietnamese)` duyệt token của dạng lưu (interchange). Thêm biến đếm độ sâu
  ngoặc nhọn: `Tok` mở/đóng mảng tăng/giảm độ sâu. Khi độ sâu > 0: `Tok::Comma` → `\`,
  `Tok::Semicolon` → `;`. Khi độ sâu = 0: `Tok::Comma` → `;` (như cũ).
- Số trong mảng vẫn đổi `.` → `,` như cũ.
- Không đổi `parse_entry`: dialect `Pl` của `gridcraft` đã đọc `\` là ngăn cột, `;` là ngăn hàng.

## Kiểm tra

- Vòng tròn: với mỗi công thức trong bộ thử có mảng, `parse_entry(display_formula(s)) == s`.
