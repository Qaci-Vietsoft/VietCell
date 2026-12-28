# Design

- Chuyển `entry_conventions(w)` từ `cmd/data_cleanup.rs` lên `cmd/mod.rs` (`pub(crate)`), dựa trên
  `w.locale()`: vi-VN (hoặc chưa có locale) → `EntryConventions::VIETNAMESE`; khác → `DOT_DECIMAL`,
  `DateOrder::MonthDayYear`; `date_system` từ sổ tính.
- Dùng hàm đó ở `workbook.rs::set`, hai chỗ dán trong `clipboard.rs`, `controls.rs`, `whatif_solver.rs`.
- Mã định dạng gán khi gõ: vi-VN như cũ; khác vi-VN: `m/d/yyyy`, `m/d/yyyy h:mm:ss`, `h:mm:ss`.
