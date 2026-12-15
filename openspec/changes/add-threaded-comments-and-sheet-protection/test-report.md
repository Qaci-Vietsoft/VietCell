# Báo cáo kiểm thử (Pha RED — trước cài đặt): `add-threaded-comments-and-sheet-protection`

- **Bản build đã kiểm:** commit `2fa5fda2b2a71e358defe17d752a320a0b34d998`
- **Hệ điều hành:** Windows
- **Thời điểm chạy:** `2026-12-15T00:37:25+07:00`
- **Lệnh đã chạy:** `cargo test --offline -p vietcell-engine --test comments_protection_scenarios` (kèm `cargo clippy --offline`: 0 cảnh báo trong `comments_protection_scenarios.rs`)
- **Mã thoát:** `101` (`0 passed; 17 failed`)
- **Pha:** RED (viết test độc lập từ spec sau G1, trước cài đặt; toàn bộ test thất bại như kỳ vọng vì các lệnh `review.*` chưa được cài đặt).

## Bảng truy vết từ spec tới kết quả (RED)

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Threaded comment lifecycle | Add comment and reply | `scenario_add_comment_and_reply` | Không đạt (RED) | `evidence/qa-red.txt` |
| Threaded comment lifecycle | Empty comment is rejected | `scenario_empty_comment_is_rejected` | Không đạt (RED) | `evidence/qa-red.txt` |
| Threaded comment lifecycle | Resolve and reopen | `scenario_resolve_and_reopen` | Không đạt (RED) | `evidence/qa-red.txt` |
| Delete and navigate comment threads | Delete comment on cell | `scenario_delete_comment_on_cell` | Không đạt (RED) | `evidence/qa-red.txt` |
| Delete and navigate comment threads | Delete on cell without comment | `scenario_delete_on_cell_without_comment` | Không đạt (RED) | `evidence/qa-red.txt` |
| Notes coexist with threaded comments | Cell has both | `scenario_cell_has_both_note_and_threaded_comment` | Không đạt (RED) | `evidence/qa-red.txt` |
| Threaded comments XLSX round trip | Round trip preserves Vietnamese text | `scenario_round_trip_preserves_vietnamese_comment_text` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sheet protection blocks edits to locked cells | Edit locked cell on protected sheet | `scenario_edit_locked_cell_on_protected_sheet` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sheet protection blocks edits to locked cells | Edit unlocked cell on protected sheet | `scenario_edit_unlocked_cell_on_protected_sheet` | Không đạt (RED) | `evidence/qa-red.txt` |
| Sheet protection blocks edits to locked cells | Unprotected sheet ignores lock flag | `scenario_unprotected_sheet_ignores_lock_flag` | Không đạt (RED) | `evidence/qa-red.txt` |
| Allowed operations and editable ranges on protected sheet | Insert rows not allowed | `scenario_insert_rows_not_allowed_on_protected_sheet` | Không đạt (RED) | `evidence/qa-red.txt` |
| Allowed operations and editable ranges on protected sheet | Edit inside allowed range with password | `scenario_edit_inside_allowed_range_with_password` | Không đạt (RED) | `evidence/qa-red.txt` |
| Workbook structure protection enforcement | Delete sheet on protected workbook | `scenario_delete_sheet_on_protected_workbook` | Không đạt (RED) | `evidence/qa-red.txt` |
| Protection configuration and password verification | Wrong password on unprotect | `scenario_wrong_password_on_unprotect` | Không đạt (RED) | `evidence/qa-red.txt` |
| Protection configuration and password verification | Unprotect without password is undoable | `scenario_unprotect_without_password_is_undoable` | Không đạt (RED) | `evidence/qa-red.txt` |
| Protection XLSX round trip | Round trip keeps flags and edit ranges | `scenario_protection_round_trip_keeps_flags_and_edit_ranges` | Không đạt (RED) | `evidence/qa-red.txt` |
| Threaded comments & protection commands | Registration check (`review.*`) | `scenario_comment_navigation_and_note_conversion_commands_registered` | Không đạt (RED) | `evidence/qa-red.txt` |
| Comments pane and protection dialogs in Vietnamese | Reply in comments pane | *(UI / pane — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Comments pane and protection dialogs in Vietnamese | Protect sheet dialog with mismatched confirmation | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Comments pane and protection dialogs in Vietnamese | Cancel dialog | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |

## Trường hợp ngoài spec đã gộp / dự kiến kiểm ở pha GREEN

- Bình luận chỉ gồm khoảng trắng (`"   \t  "`), văn bản tiếng Việt có dấu qua khứ hồi XLSX (`threadedComments`, `persons`), đồng tồn tại với Notes cổ điển, hoàn tác xóa bình luận và gỡ bảo vệ không mật khẩu trong một bước.
- Kiểm tra đủ 12 lệnh `review.*` (`newComment`, `replyComment`, `resolveComment`, `deleteComment`, `previousComment`, `nextComment`, `showComments`, `convertToComments`, `protectSheet`, `unprotectSheet`, `protectWorkbook`, `allowEditRanges`).

## Lỗi ghi nhận ở pha RED

- Toàn bộ 17 test trong `crates/engine/tests/comments_protection_scenarios.rs` thất bại tại bước kiểm tra đăng ký lệnh `review.*` vì tính năng chưa được triển khai (hành vi RED hợp lệ theo quy trình).

## Cần người xem / kiểm thử tầng UI ở pha GREEN

- Ngăn `"Bình luận"` (`review.showComments`): nhập `"Đã xử lý"` và nhấn `"Trả lời"`.
- Hộp thoại `"Bảo vệ trang tính"` và `"Cho phép sửa vùng"`: thông báo xác nhận mật khẩu không khớp (`"Mật khẩu xác nhận không khớp."`), hủy bằng `Escape`, thông báo rõ đây là cơ chế chống sửa vô ý (không phải bảo mật), chuẩn AccessKit và điều hướng bàn phím.
- Lưu ý khi triển khai mở khóa ô: test `scenario_edit_unlocked_cell_on_protected_sheet` tìm lệnh mở khóa ô (như `home.locked` / `home.lockCell` / `format.locked` / `cell.lock` / `review.lockCell`) để thiết lập B1 mở khóa trước khi `review.protectSheet`.
