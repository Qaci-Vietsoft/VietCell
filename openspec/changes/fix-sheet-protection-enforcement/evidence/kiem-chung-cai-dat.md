# Kiểm chứng cài đặt fix-sheet-protection-enforcement (tạm thời)

**Trạng thái:** kết quả agent triển khai tự chạy ngày 28/12/2026, Windows 11. Chưa phải QA độc
lập, chưa có người duyệt. G1: HuyNV99 (PIC) duyệt qua chat ngày 28/12/2026 trên đúng proposal
và delta tại `upstream/main` 75168dc; người duyệt không độc lập với PIC.

## Cách cài đặt

- `review_protect::check_protected_writes(before, after)`: với mỗi trang đang bảo vệ trước lệnh,
  so trước/sau: nội dung ô (công thức so theo văn bản, không theo kết quả; ô tràn mảng bỏ qua),
  định dạng ô (trừ khi trang cho phép `formatCells`), liên kết, ghi chú, ô gộp, ràng buộc dữ
  liệu, bảng, định dạng có điều kiện (trừ khi cho phép `formatCells`). Ô khoá nào đổi thì trả về
  lý do của `check_cell_write` (tôn trọng "Cho phép sửa vùng").
- `session/execute.rs` gọi kiểm tra này sau mọi lệnh `Undoable`, trước khi tính lại. Thất bại
  thì session khôi phục trạng thái cũ và không ghi bước hoàn tác, đúng cơ chế có sẵn cho lệnh
  thất bại. Áp dụng như nhau cho giao diện, CLI, MCP, kịch bản lệnh.
- Miễn: `history.*`, `file.*`, `recovery.*`, `row/column.insert/delete` (đã tự kiểm tra tùy
  chọn insert/delete và dời ô hợp lệ).
- `edit.fill`, `home.fillDown`, `home.fillRight` kiểm tra cả khối, kể cả ô nguồn, trước khi
  chạy (`check_range_write`), theo đúng chữ của scenario "Mixed range".
- `edit.paste` bỏ qua ô khoá, ghi phần còn lại và trả `partial` nêu địa chỉ ô bị bỏ qua (tối
  đa 10 ô rồi "…"). Không ghi được ô nào thì trả lý do bảo vệ. Dán đặc biệt
  (`edit.pasteSpecial`) chưa có kết quả một phần: chạm ô khoá thì bị từ chối toàn bộ.
- `review.protectWorkbook` lưu băm mật khẩu (cùng hàm băm của mật khẩu trang) trong tên ẩn
  `_vc_bookpw`; tắt bảo vệ khi có mật khẩu mà nhập sai/trống thì thất bại, sổ vẫn bảo vệ.

## Kết quả

| Kiểm tra | Kết quả |
|---|---|
| `cargo test -p vietcell-engine --test protection_enforcement_scenarios` (36 test độc lập) | 36 đạt (trên 75168dc: 4 đạt, 32 đỏ) |
| `cargo test -p vietcell-engine --test protection_registry_walk` | đạt; khi tạm tắt kiểm tra chung, test đỏ với 34 lệnh ghi vào ô khoá (kiểm chứng test có tác dụng) |
| `cargo test -p vietcell-engine -p vietcell-ui --no-fail-fast` | mọi bộ engine đạt; chỉ `vietcell-ui --test it` đỏ 59 ca, trùng tên từng ca với bản gốc (RT-CI-02) |
| `repro-EDIT-13.txt` qua `vietcell-cli script` | dán, thay thế, điền xuống, in đậm, xoá đều thất bại "Ô đang được bảo vệ, không thể chỉnh sửa." (chạy từng lệnh riêng vì CLI dừng ở lệnh lỗi đầu tiên, RT-X-06) |
| `repro-EDIT-15.txt` | tắt với mật khẩu sai: "Mật khẩu không đúng. Sổ tính vẫn được bảo vệ."; đúng mật khẩu thì `sheet.add` chạy được |
| `cargo fmt --all -- --check` | đạt |
| clippy | lib không thêm lỗi mới; lỗi còn lại là RT-CI-01 (PR #75). Ghép tạm với #75: tệp test độc lập còn 1 lỗi `is_ascii` (dòng 886), đã nhờ agent kiểm thử sửa |

## Còn mở

- PIC đọc test và quyết định điểm mơ hồ "điền A1:A2 hỗn hợp" (task 1.1).
- QA độc lập trên bản build và `test-report.md` (task 3.3); người duyệt PR; CI.
- RT-EDIT-16 (bảo vệ sổ tính không ghi vào tệp) ngoài phạm vi.
