# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **trang ẩn nằm ở vị trí đầu bị lưu thành trang hiện**
(RT-EDIT-22, mức Trung bình; ảnh hưởng TC_HOME_05). Tái hiện
(`qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-22.txt`):

```
sheet.add name=Hai
sheet.move sheet=Hai position=1
sheet.visibility sheet=Hai state=hidden
file.saveAs path=shh2.xlsx
```

`xl/workbook.xml` có `<sheet name="Hai" sheetId="1">` không có `state`, nên mở lại thì trang Hai
hiện ra. Nếu trang ẩn ở vị trí 2 trở đi thì lưu đúng `state="hidden"`. Trong phiên làm việc, trạng
thái ẩn vẫn đúng.

Spec `model/workbook-structure`, requirement "Sheets have three visibility states", yêu cầu trang
có ba trạng thái hiện, ẩn, ẩn sâu; spec `io/spreadsheet-package` yêu cầu mọi thứ mô hình mang theo
được lưu và mở lại. Nguyên nhân nằm ở bộ ghi XLSX `crates/io/src/spreadsheet.rs::write`: lệnh gọi
`set_hidden(true)` / `set_very_hidden(true)` đúng cho trang ẩn, nhưng không đánh dấu trang nào là
trang đang chọn. Khi lưu, thư viện `rust_xlsxwriter` 0.105
(`Workbook::set_active_worksheets`) lấy trang có `active = true`, nếu không có thì lấy trang ở
chỉ số 0, rồi gọi `set_active(true)` cho trang đó; `set_active` ép trang về trạng thái hiện
(`visible = Visible::Default`). Vì vậy trang đầu tiên luôn bị lưu thành hiện, dù đang ẩn hay ẩn
sâu. Đây là lỗi cài đặt; delta chỉ thêm scenario lưu rồi mở lại.

App: VietCell. Mã lỗi: RT-EDIT-22. PIC: HuyNV99. Nhánh: `fix-hidden-first-sheet-saved-visible`.

## What Changes

- Lưu XLSX giữ đúng trạng thái ẩn và ẩn sâu của trang ở **mọi** vị trí, kể cả vị trí đầu.
- Trang được đánh dấu là trang đang chọn khi mở tệp là trang **hiện đầu tiên** theo thứ tự trang,
  không bao giờ là trang ẩn.
- Mở lại tệp: trang ẩn vẫn ẩn và có trong danh sách hiện lại; trang ẩn sâu vẫn ẩn sâu và không có
  trong danh sách đó; thứ tự trang không đổi.

Không **BREAKING**: tệp không có trang ẩn ở vị trí đầu được ghi như hiện nay.

Ngoài phạm vi (không sửa ở đây):

- Ghi nhớ trang đang làm việc khi lưu để mở lại đúng trang đó: mô hình tệp (`FileWorkbook`) chưa có
  chỗ chứa; change sau nếu PIC cần.
- Lưu sang ODS (bộ ghi ODS hiện chỉ ghi giá trị của một trang).

## Agent đã chọn, PIC cần xác nhận

- Trang mở ra sau khi lưu là trang hiện đầu tiên theo thứ tự trang (không phải trang người dùng đang
  đứng khi lưu). Cách này đủ để sửa lỗi mà không thêm trường mới vào mô hình tệp. Cách khác: lưu
  trang đang làm việc, cần thêm trường vào `FileWorkbook` và chuyển từ phiên sang.
- Không ghi `firstSheet` (trang đầu tiên hiển thị trên thanh tab); chỉ ghi `activeTab` theo trang
  hiện đầu tiên mà thư viện tự sinh.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/workbook-structure`: requirement "Sheets have three visibility states" thêm scenario lưu
  rồi mở lại với trang ẩn và trang ẩn sâu ở vị trí đầu; nội dung requirement giữ nguyên.

## Impact

- `crates/io/src/spreadsheet.rs::write`: đánh dấu trang hiện đầu tiên là trang đang chọn trước khi
  thư viện chọn mặc định trang 0.
- Không đổi `crates/engine`, không đổi lệnh, không đổi tệp ODS/CSV.
- Xung đột văn bản có thể có với PR #79 (`fix-xlsx-sheet-settings-round-trip`) vì cùng sửa
  `crates/io/src/spreadsheet.rs`; phạm vi không chồng nhau.
