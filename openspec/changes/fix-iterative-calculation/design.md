# Design

## Mô hình

- `vietcell_model::Workbook` thêm `pub iteration: Iteration`, với
  `Iteration { enabled: bool, max_iterations: u32, max_change: f64 }`. `Default` là
  `(false, 100, 0.001)`, theo `gridcraft_model::CalcSettings::DEFAULT_*`.
- `Workbook` đã derive `PartialEq`, nên `same_content` thấy thay đổi thiết lập. Nhờ đó phiên tính lại
  sau lệnh và tạo một bước hoàn tác. Nếu `RetainedSize` cần cài cho kiểu mới thì thêm.

## Tính

- Trong `calculation::recalculate`, sau `GBook::new()`, đặt `shadow.calc.iterative = book.iteration.enabled`,
  `shadow.calc.set_max_iterations(...)`, `shadow.calc.set_max_change(...)`.
- Khi bật, `gridcraft-calc` trả `circular` rỗng, nên không có cảnh báo vòng. Khi tắt, vẫn như hiện
  nay.

## Lệnh

- `calculation_options` đọc và ghi `book.iteration`. Bỏ `CalcOptions` khỏi `DocAuditingState`.
- `ValidatedParams` điền giá trị mặc định khai báo (`maxIterations=100`, `maxChange=0.001`,
  `mode=automatic`) khi người gọi không nêu tham số. Vì vậy chỉ đổi `iterative`, `maxIterations`,
  `maxChange` và `mode` khi tham số thật sự được nêu, tức là không có trong `p.defaults()`, như
  `collab_extra.rs::supplied`. Gọi lệnh không tham số chỉ đọc lại thiết lập, không đổi gì.
- Lệnh đã khai `Undo::Undoable`. Đổi thiết lập làm `Workbook` khác nên tạo một bước hoàn tác. Gọi
  không tham số không đổi sổ nên không tạo bước nào.
- Đọc tham số: `iterative` được cung cấp mà không phải true/false/1/0/yes/no/on/off thì thất bại.
  `maxIterations` được cung cấp mà ngoài 1–32767 hoặc không nguyên thì thất bại. `maxChange` được
  cung cấp mà không hữu hạn hoặc ≤ 0 thì thất bại. Thất bại xảy ra trước khi đổi gì, và
  `session/execute.rs` khôi phục trạng thái. Thông báo qua `t!` và có bản vi-VN.
- Câu báo lại lấy từ `book.iteration` sau khi ghi.

## Tệp

- `FileWorkbook` thêm `iteration: Option<(u32, f64)>`: `Some` khi bật, có thể kèm số lần và sai số.
  Một kiểu tương đương cũng được. Mọi chỗ dựng `FileWorkbook` thêm trường này, với `None` cho CSV,
  ODS, XLS.
- Ghi XLSX: `rust_xlsxwriter` 0.105 không có API `iterate`. Trong vòng viết lại `xl/workbook.xml` đã
  có ở `spreadsheet.rs` (đoạn chặn `calcPr` để chèn defined names), khi gặp `calcPr` thì thêm
  `iterate="1" iterateCount="N" iterateDelta="D"`. `D` viết theo dạng số XML (dấu chấm).
- Đọc XLSX: trong `package.rs`, đoạn đọc `calcPr` (hiện chỉ đọc `calcMode`) đọc thêm `iterate`,
  `iterateCount`, `iterateDelta`. Nếu thiếu thì mặc định theo ECMA-376: 100 và 0.001. Giá trị sai
  thì kẹp vào khoảng hợp lệ.
- `cmd/file.rs::export_book` / `import_book` chuyển qua lại giữa `Workbook.iteration` và
  `FileWorkbook`.
- Bản tự lưu (`io/autosave/snapshot.rs`) thêm trường với `#[serde(default)]`, để đọc được bản tự lưu
  cũ.

## Rủi ro

- Vòng không hội tụ tăng sau mỗi lần tính lại (xem proposal). Giới hạn công việc của `gridcraft`
  (`MAX_ITERATION_WORK`) vẫn chặn trên.
- Có nhiều nhánh mở cùng sửa `FileWorkbook`/`spreadsheet.rs`, ví dụ `fix-xlsx-sheet-settings-round-trip`.
  Có thể xung đột khi gộp.
