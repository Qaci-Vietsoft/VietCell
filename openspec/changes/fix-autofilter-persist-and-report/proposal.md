# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy hai lỗi của **bộ lọc tự động** (ảnh hưởng TC_HOME_06,
TC_DATA_02):

- **RT-EDIT-29** (Trung bình): bộ lọc không được lưu. Tái hiện
  (`qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-29.txt`, rồi `repro-EDIT-29b.txt`):

  ```
  cell.set A1 Tỉnh; A2 Hà Nội; A3 Huế; A4 Hà Nội
  data.filter range=A1:A4
  data.filterBy column=A values="Hà Nội"
  file.saveAs path=f29.xlsx
  --- phiên mới
  file.open path=f29.xlsx
  data.clearFilter            -> done, nhưng hàng 3 vẫn ẩn
  ```

  XLSX không có `<autoFilter>`, chỉ có hàng 3 mang `hidden="1"`.
- **RT-EDIT-30** (Thấp): lệnh lọc trên trang chưa có bộ lọc báo `done` mà không làm gì:
  `data.filterBy column=A values=x` trên trang trống, `data.advancedFilter` không tham số,
  `data.reapply`, `data.clearFilter` (`repro-EDIT-30.txt`, `repro-EDIT-30b.txt`).

Spec `engine/editing-operations`, requirement "Filtering hides rows without changing data", yêu cầu
bộ lọc chỉ ẩn hàng, bỏ lọc thì mọi hàng hiện lại; spec `engine/command-registry` yêu cầu lệnh
"SHALL NOT silently do nothing" và lệnh không chạy được phải thất bại kèm lý do; spec
`io/spreadsheet-package` yêu cầu mọi thứ mô hình mang theo được lưu và mở lại. Nguyên nhân:

- **Không lưu**: bộ lọc nằm ở `Sheet::autofilter` (`crates/model/src/filter.rs`,
  `crates/model/src/sheet/mod.rs`) nhưng mô hình tệp (`FileSheet`/`FileLayout`, `crates/io/src/lib.rs`)
  không có chỗ chứa; `crates/engine/src/cmd/file.rs::export_book` không ghi, bộ đọc
  (`crates/io/src/layout.rs::read`) không đọc `<autoFilter>`. Chỉ cờ ẩn của hàng được ghi.
- **Mở lại vẫn ẩn**: `import_book` đặt mọi hàng ẩn trong tệp là `Hidden::ByHand`. Lệnh
  `data.clearFilter` (`crates/engine/src/cmd/filter_outline.rs::cmd_clear_filter`) chỉ hiện các hàng
  `Hidden::ByFilter`, nên không hiện hàng 3; lệnh vẫn trả `Outcome::Done` dù trang không có bộ lọc.
- **Báo done mà không làm gì**: `cmd_clear_filter` và `cmd_reapply` không kiểm trang có bộ lọc hay
  không; `cmd_filter_by` tự tạo bộ lọc trên vùng hiện tại kể cả khi vùng chỉ là một ô trống;
  `cmd_advanced_filter` không kiểm vùng danh sách có dữ liệu và có việc gì để làm.

Đây là lỗi cài đặt; delta thêm scenario lưu/mở lại và từ chối lệnh không có việc để làm.

App: VietCell. Mã lỗi: RT-EDIT-29, RT-EDIT-30. PIC: HuyNV99. Nhánh: `fix-autofilter-persist-and-report`.

## What Changes

- Lưu XLSX ghi bộ lọc tự động của từng trang dạng chuẩn `<autoFilter ref="…">` kèm điều kiện từng
  cột (`filterColumn`): danh sách giá trị và ô trống, so sánh, điều kiện văn bản (bắt đầu, kết thúc,
  chứa, không chứa), ô trống/không trống, lớn nhất/nhỏ nhất N, trên/dưới trung bình, khoảng ngày. Cờ
  ẩn của hàng vẫn ghi như hiện nay.
- Mở XLSX đọc `<autoFilter>` (cả tệp của ứng dụng khác): trang có lại bộ lọc trên đúng vùng với đúng
  điều kiện. Hàng ẩn trong tệp nằm trong vùng dữ liệu của bộ lọc và **không** thoả điều kiện được
  coi là bị bộ lọc ẩn, nên bỏ lọc thì hiện lại; hàng ẩn mà vẫn thoả điều kiện, hoặc nằm ngoài vùng
  lọc, giữ là ẩn bằng tay.
- `data.clearFilter` thất bại kèm lý do tiếng Việt khi trang không có bộ lọc có điều kiện và không có
  hàng nào bị lọc ẩn (kể cả hàng ẩn bởi lọc nâng cao tại chỗ).
- `data.reapply` thất bại kèm lý do khi trang không có bộ lọc có điều kiện.
- `data.filterBy` thất bại kèm lý do khi trang chưa có bộ lọc và vùng sẽ lọc không có ít nhất một
  hàng tiêu đề và một hàng dữ liệu; khi vùng có dữ liệu thì vẫn tự tạo bộ lọc như hiện nay.
- `data.advancedFilter` thất bại kèm lý do khi vùng danh sách không có hàng tiêu đề và ít nhất một
  hàng dữ liệu, hoặc khi lọc tại chỗ mà không có vùng điều kiện và không chọn "chỉ bản ghi không trùng"
  (không có việc gì để làm).
- Lệnh thất bại không đổi tài liệu và không tạo bước hoàn tác.
- Hướng dẫn sử dụng bỏ "bộ lọc" khỏi bảng mất dữ liệu khi lưu.

Không **BREAKING** về tệp. Về lệnh: kịch bản đang dựa vào việc các lệnh trên báo `done` khi không có
bộ lọc sẽ nhận `failed`.

Ngoài phạm vi (không sửa ở đây):

- Lọc theo màu nền/màu chữ: khi lưu, điều kiện màu không ghi được dạng chuẩn (cần bảng định dạng
  vi sai); lệnh lưu báo cảnh báo nêu trang và cột, các điều kiện khác vẫn được lưu.
- Bộ lọc của bảng (`xl/tables`), chế độ lọc (filter view), trạng thái sắp xếp (`sortState`).
- Lưu sang ODS.

## Agent đã chọn, PIC cần xác nhận

- Ghi bộ lọc dạng chuẩn của định dạng gói (Excel thấy và dùng được), không dùng tên ẩn `_vc_…`.
- Quy tắc phân loại hàng ẩn khi mở tệp (ẩn mà không thoả điều kiện → do bộ lọc; ẩn mà thoả điều kiện →
  bằng tay), để `data.clearFilter` không hiện hàng người dùng đã ẩn bằng tay.
- `data.filterBy` vẫn tự tạo bộ lọc khi trang chưa có bộ lọc và vùng hiện tại có dữ liệu (giữ hành vi
  đang được kiểm thử đạt ở S60), chỉ từ chối khi không có dữ liệu để lọc.
- `data.clearFilter` trên bộ lọc không có điều kiện nào và không có hàng bị lọc ẩn: thất bại ("không có
  gì để xoá"), giống nút Xoá bị tắt trong Excel.
- Lý do thất bại tiếng Việt, ví dụ: "Trang này chưa có bộ lọc.", "Vùng cần lọc phải có hàng tiêu đề và ít
  nhất một hàng dữ liệu.", "Hãy chọn vùng điều kiện hoặc bật chỉ lấy bản ghi không trùng."

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `engine/editing-operations`: requirement "Filtering hides rows without changing data" thêm scenario
  lưu XLSX rồi mở lại, đọc bộ lọc từ tệp của ứng dụng khác, và lệnh lọc thất bại khi không có bộ lọc
  hay dữ liệu để lọc; nội dung requirement giữ nguyên.

## Impact

- `crates/io/src/lib.rs`: kiểu bộ lọc trong mô hình tệp (vùng, điều kiện từng cột).
- `crates/io/src/layout.rs` (đọc `<autoFilter>` trong XML trang), `crates/io/src/spreadsheet.rs`
  (ghi `<autoFilter>` đúng vị trí trong trang; tên `_xlnm._FilterDatabase`).
- `crates/engine/src/cmd/file.rs::export_book`/`import_book`: chuyển bộ lọc, phân loại hàng ẩn.
- `crates/engine/src/cmd/filter_outline.rs`: kiểm điều kiện cho `cmd_clear_filter`, `cmd_reapply`,
  `cmd_filter_by`, `cmd_advanced_filter`; chuỗi lý do mới trong `crates/i18n`.
- `docs/huong-dan-su-dung/README.md`.
- Xung đột văn bản chắc chắn có với PR #79 (`fix-xlsx-sheet-settings-round-trip`): cùng thêm trường vào
  `FileLayout` và cùng viết lại XML trang trong `spreadsheet.rs`/`layout.rs`; phạm vi không chồng
  nhau. Nên cài đặt sau khi PR #79 merge.
