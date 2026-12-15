# Báo cáo kiểm thử RED — `add-pictures-shapes-and-textboxes`

- **Trạng thái kiểm thử**: RED (trước khi cài đặt tính năng, viết từ `proposal.md` và delta spec đã duyệt G1).
- **Hệ điều hành**: Windows
- **Thời điểm chạy**: 2026-12-14T17:33:56Z
- **Lệnh đã chạy**: `cargo test -p vietcell-engine --test visual_objects_scenarios`
- **Mã thoát**: `101` (0 đạt, 12 không đạt)
- **File test**: `crates/engine/tests/visual_objects_scenarios.rs`
- **Bằng chứng log**: `openspec/changes/add-pictures-shapes-and-textboxes/evidence/qa-red.txt`

## Bảng kết quả theo scenario

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Image insertion validates file format by signature | Insert a PNG at a cell | `scenario_insert_a_png_at_a_cell` | Không đạt (RED) | `evidence/qa-red.txt` |
| Image insertion validates file format by signature | File with image extension but wrong content is rejected | `scenario_file_with_image_extension_but_wrong_content_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Image insertion validates file format by signature | Oversized image exceeds the declared limit | `scenario_oversized_image_exceeds_the_declared_limit` | Không đạt (RED) | `evidence/qa-red.txt` |
| Shapes and text boxes are inserted with default geometry | Insert a text box with Vietnamese text | `scenario_insert_a_text_box_with_vietnamese_text` | Không đạt (RED) | `evidence/qa-red.txt` |
| Shapes and text boxes are inserted with default geometry | Unknown shape kind is refused | `scenario_unknown_shape_kind_is_refused` | Không đạt (RED) | `evidence/qa-red.txt` |
| Object update and delete address objects by identifier | Move and resize then undo | `scenario_move_and_resize_then_undo` | Không đạt (RED) | `evidence/qa-red.txt` |
| Object update and delete address objects by identifier | Update a missing object | `scenario_update_a_missing_object` | Không đạt (RED) | `evidence/qa-red.txt` |
| Header and footer use field codes in three sections | Footer with page number field | `scenario_footer_with_page_number_field` | Không đạt (RED) | `evidence/qa-red.txt` |
| Header and footer use field codes in three sections | Unknown field code is rejected | `scenario_unknown_header_footer_field_code_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Equation insertion stores a linear text expression | Insert a linear equation | `scenario_insert_a_linear_equation` | Không đạt (RED) | `evidence/qa-red.txt` |
| Equation insertion stores a linear text expression | Empty equation is rejected | `scenario_empty_equation_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Grid selects, moves and resizes floating objects with keyboard and mouse | Dragging an image updates its anchor (engine `object.update` + alt text) | `scenario_object_update_anchor_and_alt_text_undoable` | Không đạt (RED) | `evidence/qa-red.txt` |
| Grid selects, moves and resizes floating objects with keyboard and mouse | Keyboard nudge moves the selected object | *(Chưa kiểm được ở tầng engine — cần UI test)* | Chưa kiểm được | `—` |
| Grid selects, moves and resizes floating objects with keyboard and mouse | Selected object announces its alt text | *(Chưa kiểm được ở tầng engine — cần UI/AccessKit test)* | Chưa kiểm được | `—` |
| Grid prompts for missing alternative text | Skip alt text | *(Chưa kiểm được ở tầng engine — cần UI test)* | Chưa kiểm được | `—` |
| Grid prompts for missing alternative text | Provide alt text | *(Chưa kiểm được ở tầng engine — cần UI test; đã phủ phần lệnh `object.update`)* | Chưa kiểm được | `—` |

## Lỗi / Khoảng trống ghi nhận ở pha RED

1. **Các lệnh đối tượng trực quan chưa được đăng ký (`object.insertImage`, `object.insertShape`, `object.insertTextBox`, `object.update`, `object.delete`)**
   - **Bước tái hiện**: Gọi `Session::execute("object.insertImage", ...)` với PNG hợp lệ hoặc gọi `object.insertTextBox`, `object.insertShape`, `object.update`.
   - **Mong đợi theo spec**: Nhận diện đúng chữ ký ảnh PNG/JPEG/GIF, kiểm tra kích thước tối đa, chèn hình/hộp văn bản Unicode tiếng Việt, cập nhật/xoá hoàn tác một bước.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand(...)`.
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

2. **Lệnh đầu trang/chân trang và phương trình chưa được đăng ký (`page.setHeaderFooter`, `insert.equation`)**
   - **Bước tái hiện**: Gọi `Session::execute("page.setHeaderFooter", ...)` hoặc `Session::execute("insert.equation", ...)`.
   - **Mong đợi theo spec**: Hỗ trợ mã trường `&[Trang]`, `&[Tổng]`, ngày, tên sheet khi in/PDF và lưu XLSX; từ chối mã trường sai và phương trình rỗng bằng tiếng Việt.
   - **Thực tế**: Lệnh trả chẩn đoán `UnknownCommand(...)`.
   - **Mức đề nghị**: Chặn (tính năng chưa được cài đặt).

## Trường hợp ngoài spec & Cần người xem

- Các scenario tương tác giao diện trên lưới (`ui/grid-view`: kéo chuột di chuyển ảnh sang E5, phím mũi tên dịch đối tượng không đổi ô chọn, AccessKit đọc alt text tiếng Việt, hộp nhắc nhập alt text `"Bỏ qua"` / xác nhận) cần kiểm thử thêm ở `crates/ui/tests/` bằng `egui_kittest` và AccessKit khi giao diện được cài đặt.
- **Cần người xem**: kiểm tra thao tác kéo/đổi kích thước trực quan, căn chỉnh chữ tiếng Việt trong hộp văn bản và hiển thị đầu/chân trang trên bản PDF xuất ra.
