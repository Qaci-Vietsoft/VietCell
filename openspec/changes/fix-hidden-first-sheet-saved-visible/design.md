# Design

## Bối cảnh

`crates/io/src/spreadsheet.rs::write` tạo từng `Worksheet` theo thứ tự trang và gọi
`set_hidden(true)` hoặc `set_very_hidden(true)` cho trang ẩn. Hai hàm này cũng đặt
`selected = false`, `active = false`. Khi `Workbook::save_to_buffer` chạy,
`rust_xlsxwriter` 0.105 gọi `set_active_worksheets`:

```text
active_index = 0
với mỗi trang i: nếu trang.active thì active_index = i
worksheets[active_index].set_active(true)   // set_active ép visible = Default
```

Không trang nào có `active = true`, nên trang 0 được chọn và bị ép hiện. Trang ẩn ở vị trí khác
không bị đụng tới, đúng như kết quả kiểm thử.

## Cách làm

- Sau vòng tạo các trang (hoặc ngay khi tạo trang hiện đầu tiên), gọi `set_active(true)` cho trang
  hiện đầu tiên theo thứ tự (`SheetState::Visible`). `write` đã từ chối sổ không có trang hiện nào,
  nên luôn có một trang như vậy.
- Không gọi `set_active` hay `set_selected` cho trang ẩn hoặc ẩn sâu.
- Thư viện tự ghi `activeTab` bằng chỉ số trang đó và `tabSelected="1"` trong `sheetView` của nó;
  trang ẩn giữ `state="hidden"` hoặc `state="veryHidden"` trong `workbook.xml`.
- Phần đọc (`calamine`, `SheetVisible`) đã đúng, không đổi.

## Kiểm thử

- Scenario test dùng lệnh: tạo trang, chuyển về vị trí 1, ẩn (và ẩn sâu), `file.saveAs`, `file.open`,
  kiểm trạng thái từng trang và danh sách trang hiện lại; đọc `xl/workbook.xml` trong tệp lưu để
  kiểm `state` của `<sheet>` đầu tiên.
- Test đơn vị trong `crates/io` cho `write` với `FileWorkbook` có trang 0 ẩn.

## Rủi ro

- Tệp cũ đã lưu sai không tự sửa được: trang đã bị lưu thành hiện.
