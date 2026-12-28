# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy các đối tượng gắn với ô **không dời theo** khi chèn/xoá hàng,
cột (mức Cao; ảnh hưởng TC_INS_01, TC_INS_03, TC_INS_04, TC_INS_05, TC_DATA_07):

- **RT-ANA-01**: hình, biểu đồ, sparkline neo ở D5/F5, nguồn C5:D6, chèn 2 hàng ở trên: neo vẫn D5/F5,
  nguồn biểu đồ vẫn C5:D6, sparkline vẫn C5:D5 → E5. Biểu đồ vẽ sai ô. Xoá hết các hàng hình phủ thì hình
  vẫn còn, không báo.
- **RT-ANA-02**: PivotTable nguồn A1:B3, chèn hàng 3 rồi nhập Z=10: nguồn vẫn A1:B3, làm mới bỏ mất Y và
  để lại hàng "Tổng cộng" cũ.
- **RT-ANA-03**: kịch bản what-if trên A1:A2, chèn hàng ở trên rồi áp dụng: ghi vào A1:A2, đè lên giá
  trị đã dời; xoá các ô của kịch bản rồi áp dụng vẫn báo xong.

Các spec đã yêu cầu: `model/visual-objects` "Objects survive structural edits by their anchoring rule",
`render/sparklines` "Sparklines follow structural edits and their ranges adjust", `analysis/pivot-tables`
"Pivot tables follow structural edits and report conflicts", `analysis/what-if` scenario "A scenario
referring to deleted cells is reported". Nguyên nhân: hình, biểu đồ, sparkline, PivotTable và kịch bản
lưu dạng JSON trong tên ẩn (`_vc_objects`, `_vc_charts`, `_vc_sparklines`, `_vc_pivots`,
`_sc_scenarios`), và `cmd/row_col_ops.rs` không điều chỉnh các địa chỉ trong đó. Đây là lỗi cài đặt; delta
thêm scenario cụ thể cho biểu đồ, PivotTable (làm mới sau khi chèn) và kịch bản (chèn hàng).

App: VietCell. Mã lỗi: RT-ANA-01, RT-ANA-02, RT-ANA-03. PIC: HuyNV99. Nhánh:
`fix-anchored-items-on-row-column-edit`.

## What Changes

- Chèn/xoá hàng, cột, ô điều chỉnh, trong cùng bước hoàn tác:
  - neo của hình, ảnh, hộp văn bản, biểu đồ; hình có mọi hàng/cột phủ bị xoá thì bị xoá và được báo;
  - vùng dữ liệu, tên chuỗi, danh mục của biểu đồ; chuỗi có vùng bị xoá hết được đánh dấu hỏng và báo;
  - ô và vùng dữ liệu của sparkline; sparkline có vùng dữ liệu bị xoá hết được đánh dấu hỏng, không xoá;
  - vùng nguồn và ô đích của PivotTable; làm mới sau khi chèn dùng vùng nguồn mới và xoá hết kết quả cũ;
  - các ô thay đổi của kịch bản; kịch bản có ô bị xoá bị đánh dấu hỏng và áp dụng thì thất bại.
- Các địa chỉ trên trang khác với trang bị sửa không đổi; địa chỉ trỏ tới trang bị sửa thì được điều
  chỉnh dù đối tượng nằm ở trang khác.

Không **BREAKING**.

## Agent đã chọn, PIC cần xác nhận

- Một change cho cả ba lỗi vì cùng một cơ chế (điều chỉnh địa chỉ trong dữ liệu JSON của tên ẩn).
- Hình neo "di chuyển nhưng không đổi kích thước" (nếu có) chỉ dời, không bị xoá khi xoá hàng nó phủ.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/chart-definition`: requirement "A chart is a typed set of series bound to ranges" thêm scenario
  vùng chuỗi và neo dời theo khi chèn hàng.
- `analysis/pivot-tables`: requirement "Pivot tables follow structural edits and report conflicts" thêm
  scenario làm mới sau khi chèn hàng thay hết kết quả cũ.
- `analysis/what-if`: requirement "Scenarios save and restore named sets of input values" thêm scenario
  chèn hàng dời ô của kịch bản.

## Impact

- `crates/engine/src/cmd/row_col_ops.rs` (gọi bước điều chỉnh), `cmd/visual_objects.rs`,
  `cmd/charts.rs`, `cmd/pivot.rs`, `cmd/whatif_solver.rs` (đọc/ghi JSON và dời địa chỉ).
