# Design

## Mô hình tệp

Thêm vào `FileLayout` (`crates/io/src/lib.rs`):

```text
pub autofilter: Option<FileAutoFilter>
FileAutoFilter { range: RangeAddr, columns: Vec<FileFilterColumn> }
FileFilterColumn { column_offset: u32, criterion: FileFilterCriterion }
```

`FileFilterCriterion` gần với các phần tử con của `filterColumn` trong định dạng gói:
`Values { values, blanks }`, `Custom { and, conditions: [(operator, val)] ≤ 2 }`,
`Top10 { top, percent, val }`, `Dynamic { kind }` (aboveAverage, belowAverage, today, thisWeek…).
`crates/io` không phụ thuộc `crates/model`; chuyển đổi nằm ở `crates/engine`.

## Ghi (`spreadsheet::write` / `patch_package`)

- Ghi trong bước viết lại XML trang của `patch_package` (đã viết lại `xl/worksheets/sheetN.xml`), để
  kiểm soát đủ các loại điều kiện; không dùng `Worksheet::autofilter` của `rust_xlsxwriter` vì API này
  không có top10/dynamicFilter và tự ẩn hàng theo cách riêng.
- Vị trí theo lược đồ CT_Worksheet: sau `sheetData`, `sheetCalcPr`, `sheetProtection`,
  `protectedRanges`, `scenarios`; trước `sortState`, `dataConsolidate`, `customSheetViews`,
  `mergeCells`, `phoneticPr`, `conditionalFormatting`, `dataValidations`, `hyperlinks`… Chèn trước
  phần tử đầu tiên thuộc nhóm "sau" gặp được, hoặc trước `</worksheet>`.
- Ánh xạ điều kiện VietCell → XML:
  - `Values`/`ValueList` → `<filters blank="1"?><filter val="…"/>…</filters>`
  - `Comparison`, `Custom` (so sánh) → `<customFilters and="1"?><customFilter operator="greaterThan"
    val="…"/></customFilters>`
  - `Custom` văn bản và `Text`: bắt đầu `val="abc*"`, kết thúc `"*abc"`, chứa `"*abc*"`, không chứa
    `operator="notEqual" val="*abc*"`
  - `Blanks` → `<filters blank="1"/>`; `NonBlanks` → `<customFilters><customFilter operator="notEqual"
    val=" "/></customFilters>`
  - `TopN` → `<top10 top="0|1" percent="0|1" val="N"/>`; `AboveAverage` → `<dynamicFilter
    type="aboveAverage|belowAverage"/>`; `DatePeriod` → `<dynamicFilter type="today|…"/>`
  - `FillColor`/`FontColor` → không ghi; thêm cảnh báo lưu (trang, cột).
- Thêm tên ẩn `_xlnm._FilterDatabase` (phạm vi trang, `hidden="1"`) trỏ vùng bộ lọc như Excel ghi.

## Đọc (`layout::read`)

- `autoFilter@ref` → vùng; mỗi `filterColumn@colId` → điều kiện theo ánh xạ ngược. Phần tử không nhận
  ra (`colorFilter`, `iconFilter`) → bỏ cột đó kèm cảnh báo `Loss` nêu trang.
- `ref` sai cú pháp hoặc ngoài lưới → bỏ bộ lọc kèm cảnh báo, không làm hỏng việc mở tệp.
- Tên `_xlnm._FilterDatabase` không đưa vào danh sách tên của người dùng (kiểm `import_book`).

## Engine

- `export_book`: `sheet.autofilter` → `FileAutoFilter` (chuyển `FilterCriterion` → tệp).
- `import_book`: sau khi đặt cờ ẩn của hàng (`ByHand`), nếu có bộ lọc: với mỗi hàng trong vùng dữ
  liệu (`top_row+1..=bottom_row`) đang ẩn, nếu hàng **không** thoả mọi điều kiện (dùng
  `criterion_passes` hiện có, cần đưa ra `pub(crate)`) thì đổi thành `Hidden::ByFilter`. Không hiện
  hàng nào mà tệp ẩn.
- `cmd_clear_filter`: nếu không có `autofilter` có điều kiện và không hàng nào `Hidden::ByFilter` →
  `Outcome::failed("Trang này chưa có bộ lọc.")` trước khi sửa gì.
- `cmd_reapply`: không có `autofilter` hoặc không có điều kiện → thất bại tương tự.
- `cmd_filter_by`: khi `autofilter` là `None`, sau `resolve_target_range`, nếu vùng ít hơn hai hàng
  hoặc không có ô dữ liệu nào dưới hàng tiêu đề → thất bại, không tạo bộ lọc.
- `cmd_advanced_filter`: vùng danh sách ít hơn hai hàng hoặc không có dữ liệu → thất bại; chế độ tại
  chỗ, không có `criteria`, `unique` tắt → thất bại.
- Lệnh thất bại trả trước khi sửa sổ, nên phiên không ghi bước hoàn tác.

## Kiểm thử

- Scenario test bằng lệnh theo delta (lưu `.xlsx`, mở lại, kiểm hàng ẩn, đọc XML trang).
- Test `crates/io`: đọc một `sheet1.xml` mẫu có `autoFilter` + `filters`/`customFilters`/`top10`;
  ghi rồi đọc lại cho mỗi loại điều kiện.
