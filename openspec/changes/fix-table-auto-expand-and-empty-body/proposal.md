# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy bảng (Table) không làm đúng spec ở bốn chỗ (ảnh hưởng
TC_INS_02). Hai lỗi Trung bình làm sai số liệu, hai lỗi Thấp cùng vùng chỉ thiếu báo cáo:

- **RT-EDIT-24** (Trung bình): gõ ngay dưới bảng không mở rộng bảng. Tái hiện
  `qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-24.txt`: bảng `BangHang` A1:B3, E1
  `=SUM(BangHang[Số lượng])`; gõ A4 `Cường`, B4 `7` → phạm vi bảng vẫn A1:B3, E1 vẫn 8 (mong đợi 15).
- **RT-EDIT-26** (Trung bình): xoá hết hàng dữ liệu làm hỏng bảng. `repro-EDIT-26.txt`:
  `row.delete at=2 count=2` → bảng thu còn A1:B1 và E1 ra `#REF!`.
- **RT-EDIT-23** (Thấp): tạo bảng có tiêu đề trùng thì nhãn tự đổi thành `Số lượng2` nhưng kết quả
  `done` trơn, không báo (`repro-EDIT-23.txt`).
- **RT-EDIT-25** (Thấp): `table.convertToRange` viết lại công thức thành `SUM($B$2:$B$3)` nhưng không
  báo số công thức đã viết lại (`repro-EDIT-25.txt`).

Spec `model/defined-names-and-tables` có requirement "A table grows when data is typed next to it"
(scenario "Typing below extends the table"), "Inserting and deleting rows inside a table adjusts it"
(scenario "Deleting the last data row keeps the table"), "A table is a named range with a header row"
(scenario "Duplicate headers are disambiguated … the result reports which labels were changed");
spec `analysis/data-tools`, requirement "Range and table conversion preserves content", yêu cầu báo số
công thức đã viết lại. Nguyên nhân:

- **RT-EDIT-24**: không có mã tự mở rộng bảng. Lệnh `cell.set`
  (`crates/engine/src/cmd/workbook.rs::set`) chỉ ghi ô; không chỗ nào đổi `Table::range` khi ô ngay
  dưới bảng được gõ.
- **RT-EDIT-26**: `row.delete` (`crates/engine/src/cmd/row_col_ops.rs`) gọi
  `row_tools::adjust_structural_ranges_for_row_delete`, hàm `shift_range_for_row_delete` thu phạm vi
  bảng còn đúng hàng tiêu đề. Khi đó `Table::body_range` (`crates/model/src/table.rs`) trả `None`, và
  bộ tính (`gridcraft`, nhận bảng qua `calculation.rs::grid_table`) không có vùng dữ liệu nào để trỏ
  `BangHang[Số lượng]` nên ra `#REF!`.
- **RT-EDIT-23**: `crates/engine/src/cmd/tables.rs::build_columns` đổi nhãn trùng
  (`format!("{base}{suffix}")`) nhưng `insert_table` trả `Outcome::Done`.
- **RT-EDIT-25**: `table_convert_to_range` viết lại công thức (`expr.map(...)`) nhưng không đếm và trả
  `Outcome::Done`.

Đây là lỗi cài đặt; delta thêm scenario cho từng trường hợp.

App: VietCell. Mã lỗi: RT-EDIT-24, RT-EDIT-26, RT-EDIT-23, RT-EDIT-25. PIC: HuyNV99. Nhánh:
`fix-table-auto-expand-and-empty-body`.

## What Changes

- **Tự mở rộng khi gõ dưới bảng**: nhập một giá trị khác rỗng (`cell.set`, gõ trong giao diện) vào ô
  thuộc các cột của bảng ở **hàng ngay dưới** bảng không có hàng tổng thì phạm vi bảng thêm hàng đó.
  Hàng mới theo kiểu dải màu của bảng (dải màu tính theo phạm vi). Cột mà mọi ô dữ liệu cùng một công
  thức tương đối thì ô mới của cột được điền công thức đó. Giá trị gõ và việc mở rộng là **một bước
  hoàn tác**.
- **Xoá hết hàng dữ liệu**: khi `row.delete` xoá mọi hàng dữ liệu của bảng mà không xoá hàng tiêu đề,
  bảng còn lại với hàng tiêu đề, **một hàng dữ liệu trống**, và hàng tổng nếu có. Tham chiếu có cấu
  trúc trỏ vào hàng trống đó (`SUM` ra 0, không `#REF!`). Dữ liệu ngoài bảng ngay dưới không bị kéo vào
  bảng: nếu hàng ngay dưới tiêu đề sau khi xoá có dữ liệu trong các cột của bảng, các ô của các cột
  đó từ hàng ấy trở xuống dịch xuống một hàng để chừa hàng trống.
- **Báo nhãn tiêu đề đã đổi** khi tạo bảng: kết quả thành công kèm thông báo tiếng Việt liệt kê từng
  cặp nhãn cũ → nhãn mới.
- **Báo số công thức đã viết lại** khi chuyển bảng về vùng thường (kể cả 0).

Không **BREAKING**. Kịch bản đọc kết quả `insert.table`, `table.convertToRange` sẽ thấy kết quả có thông
báo thay cho `done` trơn.

Ngoài phạm vi (không sửa ở đây):

- Gõ ở **cột ngay bên phải** bảng mở rộng bảng thêm cột (cùng requirement): change riêng.
- Nút/tuỳ chọn cho người dùng **từ chối** tự mở rộng (scenario "The user can stop automatic
  extension"): change riêng, cần giao diện.
- Dán, điền (fill), `range.setValues` ngay dưới bảng: không tự mở rộng trong change này.
- Xoá cả hàng tiêu đề cùng các hàng dữ liệu (bảng bị xoá hẳn hay không): giữ cách hiện nay.
- Lưu bảng dạng `xl/tables` chuẩn (RT-X-07).

## Agent đã chọn, PIC cần xác nhận

- "Vùng dữ liệu trống" (spec) được hiểu như Excel: bảng giữ **một hàng dữ liệu trống**, không phải bảng
  chỉ có hàng tiêu đề. Lý do: bộ tính `gridcraft` không biểu diễn được vùng không hàng; Excel cũng giữ
  một hàng trống.
- Khi hàng ngay dưới tiêu đề có dữ liệu ngoài bảng (đã dịch lên do xoá), dịch các ô **trong các cột của
  bảng** xuống một hàng (giống "Chèn hàng bảng") thay vì kéo dữ liệu đó vào bảng. Dữ liệu ở các cột
  khác không đổi.
- Tự mở rộng khi gõ vào **bất kỳ cột nào của bảng** ở hàng ngay dưới (spec ghi "first cell"; Excel mở
  rộng với mọi cột). Không mở rộng khi bảng có hàng tổng, khi giá trị gõ rỗng, khi ô thuộc bảng khác
  hoặc vùng gộp.
- "Công thức cột": chỉ điền khi **mọi** ô dữ liệu của cột có công thức và các công thức là cùng một
  công thức dịch theo hàng (tham chiếu tương đối); mô hình chưa có khái niệm cột tính toán riêng.
- Chữ thông báo, ví dụ: "Đã đổi nhãn tiêu đề trùng: "Số lượng" → "Số lượng2"." và "Đã viết lại
  {n} công thức dùng tham chiếu bảng."

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/defined-names-and-tables`: requirement "A table is a named range with a header row", "A table
  grows when data is typed next to it", "Inserting and deleting rows inside a table adjusts it" thêm
  scenario; nội dung requirement giữ nguyên.
- `analysis/data-tools`: requirement "Range and table conversion preserves content" thêm scenario báo
  số công thức đã viết lại; nội dung requirement giữ nguyên.

## Impact

- `crates/engine/src/cmd/workbook.rs::set`: mở rộng bảng sau khi ghi ô.
- `crates/engine/src/cmd/row_col_ops.rs` (xoá hàng), `crates/engine/src/cmd/row_tools.rs`: giữ một hàng
  dữ liệu trống.
- `crates/engine/src/cmd/tables.rs`: `build_columns` trả danh sách nhãn đã đổi; `insert_table`,
  `table_convert_to_range` trả `Outcome::DoneWithContext`.
- Chuỗi thông báo mới trong `crates/i18n`.
- Không đổi `crates/model` ngoài hàm tiện ích nếu cần; không đổi định dạng tệp (`_vc_tables` đã lưu
  phạm vi).
