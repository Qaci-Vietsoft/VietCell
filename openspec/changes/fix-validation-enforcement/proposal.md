# Proposal

## Why

Ràng buộc dữ liệu hiện chỉ được kiểm khi gõ vào một ô (`cell.set`):

- **RT-EDIT-06** (mức Cao, kiểm thử lại 21/12/2026; TC_DATA_05, TC_HOME_01): ràng buộc chặn số nguyên
  0–10 ở A1:A3, nhưng **dán giá trị** 50 vào A1 hoặc **điền xuống** A1:A3 vẫn báo xong và ô nhận 50.
- **QA-X04-O1** (QA độc lập của `fix-xlsx-sheet-settings-round-trip`, 29/12/2026, đề nghị Trung
  bình–Cao): ràng buộc dạng **công thức tuỳ chỉnh** không bao giờ từ chối giá trị nào, kể cả `=FALSE()`
  ở kiểu Dừng. Mã nguồn ghi rõ "not yet enforced".

Spec `model/conditional-formatting-and-validation` đã yêu cầu ràng buộc áp dụng cho "typed entry, paste,
fill and automation writes alike" và có loại "a formula that must evaluate true". Đây là lỗi cài đặt;
delta thêm scenario cho điền, cho ràng buộc công thức và cho dán một phần.

App: VietCell. Mã lỗi: RT-EDIT-06, QA-X04-O1. PIC: HuyNV99. Nhánh: `fix-validation-enforcement`.

## What Changes

- Các lệnh ghi giá trị vào ô ngoài `cell.set` (dán, dán đặc biệt, điền xuống/phải/chuỗi, Flash Fill,
  thay thế) kiểm ràng buộc trên từng ô nhận giá trị hằng mới:
  - kiểu **Dừng**: ô vi phạm giữ giá trị cũ; các ô hợp lệ vẫn được ghi; kết quả liệt kê các ô bị từ chối;
    nếu mọi ô đều bị từ chối thì lệnh thất bại và không tạo bước hoàn tác;
  - kiểu **Cảnh báo/Thông tin**: ghi như cũ, kết quả cảnh báo liệt kê các ô vi phạm.
- Ràng buộc **công thức tuỳ chỉnh** được tính với giá trị mới đặt vào ô: công thức viết tương đối theo ô
  trên cùng bên trái của vùng, dịch tới ô đang kiểm; kết quả `TRUE` (hoặc số khác 0) là hợp lệ, `FALSE`,
  0 hoặc lỗi là vi phạm.
- Ô nhận **công thức** (không phải giá trị hằng) không bị kiểm, như Excel.

Không **BREAKING**.

## Agent đã chọn, PIC cần xác nhận

- Dán vào vùng có ô vi phạm: ghi phần hợp lệ, báo phần bị từ chối (đúng scenario "Paste is validated"),
  thay vì từ chối cả lệnh.
- Không kiểm sắp xếp, chèn/xoá, hoàn tác (Excel cũng không), và không kiểm ô nhận công thức.
- Kết quả công thức tuỳ chỉnh là lỗi được coi là vi phạm.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/conditional-formatting-and-validation`: requirement "Validation applies to every path that
  writes a cell" thêm scenario cho điền và dán một phần; requirement "Validation rules restrict what a
  cell accepts" thêm scenario cho ràng buộc công thức.

## Impact

- `crates/engine/src/cmd/controls.rs` (tính ràng buộc công thức), `crates/engine/src/session/execute.rs`
  hoặc các lệnh dán/điền (bước kiểm sau lệnh), `crates/i18n/locales/vi-VN.toml`.
