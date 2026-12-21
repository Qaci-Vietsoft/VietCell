# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 (`qa/retest-2026-12-21/chinh-sua.md`) thấy bảo vệ trang tính
chỉ chặn `cell.set`, chèn/xoá hàng cột và bình luận. Mọi đường ghi khác vẫn sửa được ô bị khoá
trên trang đang bảo vệ: dán, thay thế, điền, xoá nội dung, cắt, sắp xếp, gộp ô, định dạng, tách
cột, chèn ô chọn, liên kết, ghi chú, ràng buộc dữ liệu, định dạng có điều kiện, tạo bảng. Spec
hiện có đã yêu cầu "an edit targets a locked cell → the command fails", nên đây là lỗi cài đặt
(RT-EDIT-13, mức Chặn).

Cùng lúc, **Bỏ bảo vệ sổ tính** chấp nhận mật khẩu sai hoặc để trống (RT-EDIT-15, mức Cao):
`review.protectWorkbook` bỏ qua hoàn toàn tham số `password`.

App: VietCell. Mã lỗi: RT-EDIT-13, RT-EDIT-15. PIC: HuyNV99. Nhánh:
`fix-sheet-protection-enforcement`.

## What Changes

- Mọi lệnh ghi vào ô (giá trị, công thức, định dạng, cấu trúc ô) đi qua **một** kiểm tra bảo vệ
  chung trước khi ghi. Lệnh nhắm vào ô bị khoá trên trang đang bảo vệ thất bại, không ghi gì,
  với lý do nêu tên bảo vệ bằng ngôn ngữ giao diện, giống `cell.set` hiện nay.
- Lệnh tác động lên vùng gồm cả ô khoá và ô mở khoá: dán ghi phần được phép và báo kết quả một
  phần (giữ nguyên scenario "Partial paste over protected cells" đã có); các lệnh khác thất bại
  toàn bộ, không ghi gì.
- Các tùy chọn của `review.protectSheet` (`formatCells`, `formatRows`, `formatColumns`, `sort`,
  `autofilter`, `insertRows`…) tiếp tục cho phép đúng loại thao tác tương ứng.
- `review.protectWorkbook` lưu mật khẩu (dạng băm, như mật khẩu bảo vệ trang) khi bật. Khi tắt,
  mật khẩu phải khớp; sai hoặc thiếu thì lệnh thất bại và sổ vẫn được bảo vệ.

Không **BREAKING** về giao diện lệnh. Hành vi đổi: các lệnh trước đây ghi được vào ô khoá nay
thất bại, đúng như spec.

## Không làm

- Lưu bảo vệ sổ tính vào XLSX (RT-EDIT-16) và các lỗi lưu tệp khác: change riêng.
- Không đổi cách bảo vệ trang được lưu/mở.
- Không coi bảo vệ là tính năng bảo mật (giữ nguyên requirement).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/workbook-structure`: thêm hai requirement "Every cell write path honours sheet
  protection" và "Workbook protection needs its password to turn off". Requirement hiện có
  "Protection restricts edits without providing security" giữ nguyên.

## Impact

- Mã: `crates/engine/src/cmd/review_protect.rs` và các lệnh ghi ô trong `crates/engine/src/cmd/`
  (clipboard, fill, find/replace, clear, sort, merge, format, text-to-columns, controls,
  validation, conditional format, tables, hyperlink, note).
- Người dùng: thao tác trên trang đã bảo vệ có thể bị từ chối ở những chỗ trước đây lọt qua.
- Tài liệu: gỡ cảnh báo ⚠️ về bảo vệ trong `docs/huong-dan-su-dung/README.md` sau khi sửa.
