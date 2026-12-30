# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **tên đã định nghĩa không được điều chỉnh** khi chèn/xoá hàng,
cột (RT-CALC-04, ảnh hưởng TC_HOME_04, TC_FORM_03). Tên `Qual` trên `A1:A3`, chèn hàng 2 rồi gõ 5 vào
A2: `Qual` vẫn là `$A$1:$A$3`, `=SUM(Qual)` ra **35** thay vì 65, không báo gì. Tên `CotB = $B$1`, xoá
cột B: tên vẫn là `$B$1`, giờ trỏ vào dữ liệu của cột C cũ. Tham chiếu ô trong công thức thì được điều
chỉnh đúng. Kết quả sai âm thầm trong bảng điểm, bảng lương dùng tên vùng.

Nguyên nhân: `crates/engine/src/cmd/row_col_ops.rs::rewrite_formulas` chỉ điều chỉnh công thức trong
ô, không đụng `Workbook::names`.

Spec `calc/reference-adjustment` ("Names, structured references and whole-range references adjust by
rule") đã yêu cầu tên được điều chỉnh như công thức. Đây là lỗi cài đặt; delta thêm scenario cụ thể
cho lệnh hàng/cột.

App: VietCell. Mã lỗi: RT-CALC-04. PIC: HuyNV99. Nhánh: `fix-defined-names-on-row-column-edit`.

## What Changes

- Chèn/xoá hàng, cột (`row.insert`, `row.delete`, `column.insert`, `column.delete`) điều chỉnh định
  nghĩa của mọi tên (phạm vi sổ tính hoặc trang) bằng cùng quy tắc với công thức trong ô.
- Tên có vùng bị xoá hết giữ lại với lỗi tham chiếu (không bị xoá); danh sách tên báo "hỏng".
- Cùng một bước hoàn tác với lệnh hàng/cột.

Không **BREAKING**.

## Không làm

- Công thức trong ràng buộc dữ liệu và định dạng có điều kiện khi chèn/xoá (RT-ANA-01/02/03…): change
  riêng của nhóm "neo vùng".
- Chèn/xoá ô dịch chuyển (shift cells): change riêng nếu cũng sai.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `calc/reference-adjustment`: requirement "Names, structured references and whole-range references
  adjust by rule" thêm hai scenario cho lệnh hàng/cột.

## Impact

- `crates/engine/src/cmd/row_col_ops.rs::rewrite_formulas`.
