# Proposal

## Why

`docs/feature-matrix.md` ghi nhận bốn khoảng trống nhỏ, mỗi khoảng chỉ cần thêm 1-2 Requirement
vào một capability đã có, không cần capability mới: tên định dạng đọc được (xls/xlsb/ods) chưa
xuất hiện trong requirement của `io/foreign-format-import`; múi giờ workbook (CEL-01.4) chưa được
đặc tả ở đâu; AutoSum (CEL-02.6) có hàm SUM nhưng chưa có affordance một-cú-bấm riêng của nó; và
named function kiểu Google Sheets (CEL-06.3) — gọi một LAMBDA đã đặt tên bằng cú pháp hàm — chưa
có requirement dù LAMBDA và Define Name đều đã có. Gộp bốn mục này vào một change vì mỗi mục quá
nhỏ để đứng riêng, và đều thuộc nhóm "Cộng thêm được ngay" mà feature-matrix.md đã liệt kê.

App: VietCell. CEL-01.1 (WBS 2.2 File — nêu tên định dạng đọc được), CEL-01.4 (WBS 2.2 File —
múi giờ), CEL-02.6 (WBS 2.3 Home — AutoSum), CEL-06.3 (WBS 2.7 Formulas — named function kiểu
Google). PIC: HuyNV99. Nhánh đề nghị: `small-fr-table-corrections`.

## Out of scope

- Không đổi cú pháp operand tên hiện có trong `calc/formula-syntax`; chỉ thêm biến thể gọi tên
  như hàm khi tên đó resolve ra LAMBDA.
- Không làm Slicer/Timeline thật (CEL-03.6), Forecast Sheet (CEL-07.7), Data Analysis ToolPak
  (CEL-07.6 phần Data Analysis), Smart chips (CEL-04.2), Analyze Data heuristic (CEL-02.7), hay
  calculated field + giải thích của PivotTable (CEL-03.1) — mỗi mục này đủ lớn để là change riêng,
  và đã được liệt kê trong các câu hỏi quyết định thiết kế trước đó.
- Không làm lại Version history hay Calculation Options (CEL-01.4, CEL-06.5 phần khác) — chỉ thêm
  múi giờ vào đúng requirement đã có của `localization/locale-data`.

## What Changes

- `io/foreign-format-import`: requirement mới nêu đích danh ba định dạng đọc được (xls, xlsb,
  ods) thay vì chỉ mô tả chung chung "binary package format, open document format, older binary
  format", và nêu rõ xlsb là chỉ đọc (không ghi).
- `localization/locale-data`: requirement mới cho múi giờ của workbook — mặc định theo múi giờ
  hệ điều hành, vi-VN mặc định Asia/Ho_Chi_Minh, đọc/ghi qua cùng lệnh với locale và chế độ tính
  toán (Spreadsheet settings), không ảnh hưởng đến giá trị hay công thức đã lưu.
- `engine/editing-operations`: requirement mới cho AutoSum — một lệnh riêng chèn `=SUM(...)` (hoặc
  hàm tổng hợp khác khi phù hợp) trên vùng số liền kề được dò tự động, phân biệt với việc gõ tay
  hàm SUM.
- `model/defined-names-and-tables`: requirement mới cho phép một tên được định nghĩa bằng LAMBDA
  được gọi bằng chính cú pháp hàm (`=TenHam(đối_số)`) thay vì phải viết lại toàn bộ LAMBDA mỗi
  lần dùng — đây là thứ Google Sheets gọi là "named function".

Không có **BREAKING** change nào; cả bốn đều là bổ sung requirement, không thu hẹp hành vi đã có.

## Capabilities

### New Capabilities

(không có)

### Modified Capabilities

- `io/foreign-format-import`: thêm requirement nêu đích danh xls/xlsb/ods trong phạm vi đọc được.
- `localization/locale-data`: thêm requirement về múi giờ workbook.
- `engine/editing-operations`: thêm requirement AutoSum như một affordance riêng.
- `model/defined-names-and-tables`: thêm requirement cho phép gọi tên LAMBDA bằng cú pháp hàm.

## Impact

- `crates/io/src/sniff.rs` hoặc tương đương (danh sách định dạng đọc được) — chỉ cần đối chiếu
  tài liệu, không đổi hành vi đọc đã có.
- `crates/model/src/workbook.rs` (hoặc tương đương) — thêm trường múi giờ vào workbook.
- `crates/engine/src/cmd/` — lệnh `home.numberFormat`/settings hiện có để đọc/ghi múi giờ; thêm
  một lệnh mới `home.autoSum` (tên tạm) gọi lại logic dò vùng + SUM đã có.
- `crates/engine/src/cmd/` liên quan Name Manager/LAMBDA — cho phép cú pháp gọi tên như hàm trong
  bộ phân tích công thức (`calc/formula-syntax` đã đặc tả tên như một operand; requirement mới chỉ
  thêm biến thể gọi-như-hàm khi tên đó resolve ra LAMBDA, không đổi cú pháp operand hiện có).
- `docs/feature-matrix.md`: cập nhật cột TT cho bốn dòng tương ứng sau khi implement.
