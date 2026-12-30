# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Cắt xoá ô nguồn ngay lập tức và không chuyển tham chiếu**
(RT-EDIT-07, mức Cao; ảnh hưởng TC_HOME_01). Với A1 = 5, C1 = `=A1*10`: cắt A1 thì A1 trống ngay và C1
thành 0; dán vào E5 thì C1 vẫn là `=A1*10` (ra 0); ghi chú không đi theo ô. Cắt ô có công thức thì bị
từ chối.

Spec `engine/editing-operations`, requirement "Copy and cut capture a complete picture of a range", yêu
cầu nguồn còn nguyên đến khi dán ("Cut source survives until paste") và tham chiếu chuyển theo ("Cut moves
references rather than adjusting them"). Nguyên nhân: `cmd/clipboard.rs::copy_block` với `cut` xoá ô nguồn
ngay khi cắt; `edit.paste` chỉ ghi như dán bản sao, không có bước di chuyển. Delta thêm scenario cho
đường dán sau khi cắt.

App: VietCell. Mã lỗi: RT-EDIT-07. PIC: HuyNV99. Nhánh: `fix-cut-paste-moves-cells`.

## What Changes

- `edit.cut` chỉ ghi khối vào bảng tạm và đánh dấu nguồn cần chuyển; không đổi ô nào, không tạo bước
  hoàn tác.
- `edit.paste` khi bảng tạm là khối vừa cắt: trong **một** bước hoàn tác, chuyển giá trị, công thức,
  định dạng, liên kết, ghi chú và bình luận từ nguồn sang đích; ô nguồn trở thành trống; mọi công thức
  (kể cả tên định nghĩa) trỏ vào vùng nguồn chuyển sang trỏ vào vùng đích, cả khi dán sang trang khác.
  Sau đó dấu cắt bị xoá; dán lần nữa thì dán như bản sao của khối đích.
- Cho phép cắt ô có công thức; công thức được chuyển nguyên văn, tham chiếu trong khối tới chính khối đó
  đi theo khối.
- Huỷ (Esc) hoặc sao chép khối khác thì bỏ dấu cắt, nguồn không đổi.

Không **BREAKING** với dán bản sao.

## Agent đã chọn, PIC cần xác nhận

- Nếu nguồn đã bị sửa giữa lúc cắt và lúc dán, dán vẫn chuyển nội dung **hiện tại** của nguồn (không bỏ
  dấu cắt như Excel).
- `edit.pasteSpecial` với khối cắt bị từ chối (như Excel), kèm thông báo.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `engine/editing-operations`: requirement "Copy and cut capture a complete picture of a range" thêm
  scenario cắt rồi dán chuyển ô, ghi chú và tham chiếu trong một bước hoàn tác.

## Impact

- `crates/engine/src/cmd/clipboard.rs` (cắt, dán), dùng `gridcraft_formula::adjust::Edit::Move` /
  `MoveToSheet` qua `rewrite_formulas` của `cmd/row_col_ops.rs`; giao diện gọi `edit.cut`/`edit.paste`
  như cũ.
