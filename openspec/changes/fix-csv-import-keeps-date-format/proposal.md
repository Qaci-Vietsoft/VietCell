# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Nhập CSV** (`file.importCsv`) đưa cột ngày vào sổ đang mở
dưới dạng số sê-ri trần, mất định dạng ngày (RT-FILE-06, mức Trung bình; ảnh hưởng TC_FILE_02,
TC_DATA_01). Với tệp `utf8.csv` có cột Ngày `21/12/2026`, `03/04/2025`, lệnh `file.importCsv`
cho ô hiển thị `46377` và `45750`. Giá trị là ngày đúng (`DAY(C2)=21`) nhưng không có định dạng
`dd/mm/yyyy`. Mở cùng tệp bằng `file.open` thì hiển thị đúng `21/12/2026`. Nhập vào trang mới
(`sheet="Mới"`) cũng bị như vậy. Tái hiện ở `qa/retest-2026-12-21/tep.md` (mục FILE-06, ca I01).

Spec `io/delimited-text`, requirement "Columns are typed on import with a preview and per-column
control", yêu cầu đọc ngày theo locale. Phần đọc đã đúng: `crates/io/src/text.rs::read_with_details`
gán cho mỗi ô một kiểu định dạng (`dd/mm/yyyy`, `hh:mm:ss`, `0.00%`) trong bảng kiểu của tệp đọc
được. Nguyên nhân nằm ở lệnh: `crates/engine/src/cmd/collab_extra.rs::import_csv` chỉ chép
`file_cell.value` vào `Cell { content, ..Cell::default() }`, bỏ `file_cell.style`. Vì vậy mọi ô nhập
đều mang kiểu mặc định General. `file.open` không bị vì nó lấy nguyên bảng kiểu của tệp
(`cmd/file.rs::import_book`). Delta thêm scenario cho việc nhập vào sổ đang mở.

App: VietCell. Mã lỗi: RT-FILE-06. PIC: HuyNV99. Nhánh: `fix-csv-import-keeps-date-format`.

## What Changes

- `file.importCsv` giữ định dạng số mà bộ đọc CSV gán cho từng ô: ngày, ngày giờ, giờ, phần trăm.
  Kiểu được thêm vào bảng kiểu của sổ đang mở (dùng lại kiểu trùng nếu đã có), rồi gán cho ô.
- Ô văn bản và số thường vẫn mang định dạng General như hiện nay.
- Nhập vào trang có sẵn hay trang mới đều theo cùng cách. Hoàn tác vẫn là một bước.

Không **BREAKING**: giá trị ô không đổi, chỉ thêm định dạng hiển thị.

Ngoài phạm vi (lỗi riêng, không sửa ở đây):

- `import_csv` cố định `EntryConventions::VIETNAMESE` thay vì theo locale dữ liệu của sổ.
- `import_csv` bỏ các cảnh báo của bộ đọc (bảng mã đã dùng, ô kiểu không khớp, byte không giải mã
  được).
- Thông báo lỗi tiếng Anh của `file.importCsv` (RT-FILE-04).

## Agent đã chọn, PIC cần xác nhận

- Ô nhập nhận đúng kiểu mà bộ đọc gán (giống `file.open`), thay cho định dạng cũ của ô đích. Đây là
  cách hiện nay lệnh đang làm với giá trị. Cách khác: giữ định dạng cũ của ô đích (đậm, màu…) và chỉ
  thay định dạng số khi bộ đọc nhận ra ngày, giờ, phần trăm.
- Định dạng ngày dùng mã của bộ đọc (`dd/mm/yyyy` cho vi-VN), không dùng định dạng ngày ngắn của
  locale.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `io/delimited-text`: requirement "Columns are typed on import with a preview and per-column
  control" thêm scenario nhập vào sổ đang mở giữ định dạng ngày, giờ, phần trăm, và hoàn tác.

## Impact

- `crates/engine/src/cmd/collab_extra.rs::import_csv`: ánh xạ `StyleId` của tệp đọc được sang bảng
  kiểu của sổ (`book.styles.intern`).
- Không đổi `crates/io`; không đổi định dạng tệp.
