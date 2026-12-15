# Báo cáo kiểm thử (Pha RED — trước cài đặt): `add-flash-fill-and-text-to-columns`

- **Bản build đã kiểm:** commit `2fa5fda2b2a71e358defe17d752a320a0b34d998`
- **Hệ điều hành:** Windows
- **Thời điểm chạy:** `2026-12-15T00:37:32+07:00`
- **Lệnh đã chạy:** `cargo test --offline -p vietcell-engine --test flash_fill_t2c_scenarios` (kèm `cargo clippy --offline`: 0 cảnh báo trong `flash_fill_t2c_scenarios.rs`)
- **Mã thoát:** `101` (`0 passed; 12 failed`)
- **Pha:** RED (viết test độc lập từ spec sau G1, trước cài đặt; toàn bộ test thất bại như kỳ vọng vì `data.textToColumns`, `data.flashFill`, `edit.flashFill` chưa được cài đặt).

## Bảng truy vết từ spec tới kết quả (RED)

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Text to Columns by delimiter | Split full name by comma | `scenario_split_full_name_by_comma` | Không đạt (RED) | `evidence/qa-red.txt` |
| Text to Columns by delimiter | Quoted delimiter is kept | `scenario_quoted_delimiter_is_kept` | Không đạt (RED) | `evidence/qa-red.txt` |
| Text to Columns by delimiter | Destination overwrite is rejected | `scenario_destination_overwrite_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Text to Columns fixed width | Fixed width split on Vietnamese text | `scenario_fixed_width_split_on_vietnamese_text` | Không đạt (RED) | `evidence/qa-red.txt` |
| Text to Columns fixed width | Invalid break positions | `scenario_invalid_break_positions` | Không đạt (RED) | `evidence/qa-red.txt` |
| Text to Columns type detection | Numbers detected under vi-VN | `scenario_numbers_detected_under_vi_vn` | Không đạt (RED) | `evidence/qa-red.txt` |
| Text to Columns type detection | Keep as text | `scenario_keep_as_text` | Không đạt (RED) | `evidence/qa-red.txt` |
| Flash Fill from examples | Extract given name | `scenario_flash_fill_extract_given_name` | Không đạt (RED) | `evidence/qa-red.txt` |
| Flash Fill from examples | Inconsistent examples refuse to fill | `scenario_flash_fill_inconsistent_examples_refuse_to_fill` | Không đạt (RED) | `evidence/qa-red.txt` |
| Flash Fill from examples | No examples | `scenario_flash_fill_no_examples` | Không đạt (RED) | `evidence/qa-red.txt` |
| Flash Fill from examples | Case transform keeps diacritics | `scenario_flash_fill_case_transform_keeps_diacritics` | Không đạt (RED) | `evidence/qa-red.txt` |
| Flash Fill & Text to Columns commands | Alias `edit.flashFill` and command registration | `scenario_edit_flash_fill_alias_registered` | Không đạt (RED) | `evidence/qa-red.txt` |
| Text to Columns dialog and Flash Fill preview in Vietnamese | Apply after preview | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Text to Columns dialog and Flash Fill preview in Vietnamese | Cancel keeps data | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Text to Columns dialog and Flash Fill preview in Vietnamese | Flash Fill shortcut shows preview | *(UI / shortcut — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Text to Columns dialog and Flash Fill preview in Vietnamese | Flash Fill failure message | *(UI / shortcut — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |

## Trường hợp ngoài spec đã gộp / dự kiến kiểm ở pha GREEN

- Tách chuỗi tiếng Việt theo vị trí ký tự Unicode (không cắt nhầm theo byte UTF-8), giữ số `0` đầu khi chọn giữ văn bản, nhận dạng dấu phẩy thập phân theo `vi-VN`, hoàn tác một bước, bí danh `edit.flashFill`.

## Lỗi ghi nhận ở pha RED

- Toàn bộ 12 test trong `crates/engine/tests/flash_fill_t2c_scenarios.rs` thất bại tại bước kiểm tra đăng ký lệnh `data.textToColumns` / `data.flashFill` vì tính năng chưa được triển khai (hành vi RED hợp lệ theo quy trình).

## Cần người xem / kiểm thử tầng UI ở pha GREEN

- Hộp thoại `"Chuyển văn bản thành cột"`: xem trước kết quả trước khi nhấn `"Hoàn tất"`, nút `"Hủy"` / `Escape` giữ nguyên dữ liệu và lịch sử undo, chuẩn AccessKit và điều hướng bàn phím.
- Phím tắt `Ctrl+E` hiển thị xem trước điền theo mẫu, chỉ ghi khi nhấn `Enter` và hiển thị `"Không tìm thấy mẫu nhất quán để điền."` khi thất bại.
