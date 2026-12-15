# Báo cáo kiểm thử (Pha RED — trước cài đặt): `add-tables-and-design-tab`

- **Bản build đã kiểm:** commit `2fa5fda2b2a71e358defe17d752a320a0b34d998`
- **Hệ điều hành:** Windows
- **Thời điểm chạy:** `2026-12-15T00:37:18+07:00`
- **Lệnh đã chạy:** `cargo test --offline -p vietcell-engine --test tables_scenarios` (kèm `cargo clippy --offline`: 0 cảnh báo trong `tables_scenarios.rs`)
- **Mã thoát:** `101` (`0 passed; 12 failed`)
- **Pha:** RED (viết test độc lập từ spec sau G1, trước cài đặt; toàn bộ test thất bại như kỳ vọng vì các lệnh `insert.table`, `home.formatAsTable`, `table.*` chưa được cài đặt).

## Bảng truy vết từ spec tới kết quả (RED)

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Table creation from a range | Create a table with header row | `scenario_create_a_table_with_header_row` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table creation from a range | Header row missing text generates column names | `scenario_header_row_missing_text_generates_column_names` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table creation from a range | Overlapping table is rejected in Vietnamese | `scenario_overlapping_table_is_rejected_in_vietnamese` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table name validation | Rename to duplicate name | `scenario_rename_to_duplicate_name` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table name validation | Rename to cell-like name | `scenario_rename_to_cell_like_name` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table name validation | Rename with Vietnamese letters | `scenario_rename_with_vietnamese_letters` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table resize, options and convert to range | Convert table to range keeps values | `scenario_convert_table_to_range_keeps_values` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table resize, options and convert to range | Resize that drops the header row is rejected | `scenario_resize_that_drops_the_header_row_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Structured references and table persistence | Column reference in SUM | `scenario_column_reference_in_sum` | Không đạt (RED) | `evidence/qa-red.txt` |
| Structured references and table persistence | Unknown column yields reference error | `scenario_unknown_column_yields_reference_error` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table Design contextual tab in Vietnamese | Toggle Total Row | `scenario_toggle_total_row` | Không đạt (RED) | `evidence/qa-red.txt` |
| Structured references and table persistence | Structured references (`[@Cột]`, `Bang1[#Headers]`) and XLSX round-trip | `scenario_structured_references_and_xlsx_roundtrip` | Không đạt (RED) | `evidence/qa-red.txt` |
| Table Design contextual tab in Vietnamese | Tab hidden outside a table | *(UI / ribbon — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Format as Table dialog in Vietnamese | Confirm dialog creates styled table | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Format as Table dialog in Vietnamese | Cancel leaves sheet unchanged | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Format as Table dialog in Vietnamese | Invalid range shows Vietnamese error | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |

## Trường hợp ngoài spec đã gộp / dự kiến kiểm ở pha GREEN

- Tên bảng và tên cột tiếng Việt có dấu (`DoanhThuQuý`, `Điểm`, `Cột1`), đổi tên cập nhật công thức tham chiếu, tham chiếu hàng hiện tại `[@Điểm]` và `Bang1[#Headers]`, hoàn tác một bước, và khứ hồi tệp XLSX.
- Kiểm tra đủ 13 lệnh đã đăng ký trong proposal (`insert.table`, `home.formatAsTable`, `table.rename`, `table.resize`, `table.convertToRange`, `table.headerRow`, `table.totalRow`, `table.bandedRows`, `table.bandedColumns`, `table.firstColumn`, `table.lastColumn`, `table.style`, `table.totalFunction`).

## Lỗi ghi nhận ở pha RED

- Toàn bộ 12 test trong `crates/engine/tests/tables_scenarios.rs` thất bại tại bước kiểm tra đăng ký lệnh `insert.table` vì tính năng chưa được triển khai (hành vi RED hợp lệ theo quy trình).

## Cần người xem / kiểm thử tầng UI ở pha GREEN

- Hiển thị và ẩn tab ngữ cảnh `"Thiết kế bảng"` trên ribbon khi chọn ô trong/ngoài bảng (`Tab hidden outside a table`).
- Hộp thoại `"Định dạng thành bảng"`: chọn kiểu, bật `"Bảng có hàng tiêu đề"`, nút `"Đồng ý"` / `"Hủy"` / `Escape`, thông báo `"Vùng dữ liệu không hợp lệ."`, nhãn AccessKit và điều hướng bàn phím.
- Nút lọc hiển thị trực quan trên hàng tiêu đề và cảm nhận câu chữ tiếng Việt.
