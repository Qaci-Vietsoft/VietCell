# Design

- `Formula::new(format!("{{={source}}}"))` thay cho `Formula::new(source)`: thư viện bỏ `{`, rồi `=`, rồi
  `}` — mỗi bước đúng một ký tự đã bọc thêm — và giữ nguyên `source` (kể cả `{…}` của nó).
- Test đơn vị ở `crates/io` cho `={1,2,3}`, `{1,2}*{3;4}`, `SUM(1)` (không đổi byte so với trước).
