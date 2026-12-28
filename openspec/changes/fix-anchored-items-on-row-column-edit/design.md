# Design

- Sau `rewrite_formulas` trong mỗi lệnh chèn/xoá (hàng, cột, ô), gọi một hàm điều chỉnh chung
  `adjust_anchored_items(book, target_sheet, edit) -> Vec<Warning>`.
- Mỗi kho JSON (`_vc_objects`, `_vc_charts`, `_vc_sparklines`, `_vc_pivots`, `_sc_scenarios`) đọc bằng
  hàm `load_*` sẵn có, dời từng địa chỉ/vùng thuộc `target_sheet` bằng cách phân tích nó như một tham
  chiếu công thức và dùng `gridcraft_formula::adjust::adjust` (cùng quy tắc với công thức trong ô); kết
  quả `#REF!` nghĩa là bị xoá hết. Ghi lại bằng hàm `store_*` sẵn có.
- Hình bị xoá hết vùng phủ: xoá khỏi danh sách, thêm cảnh báo. Chuỗi biểu đồ, sparkline: giữ, đánh dấu
  `broken`, cảnh báo. Kịch bản: đánh dấu `broken`; `whatif.scenarioApply`/`Show` từ chối kịch bản hỏng.
- `pivot.refresh`: xoá toàn bộ vùng kết quả cũ (theo `output_rows/cols` đã lưu) trước khi ghi kết quả mới.
- Hoàn tác: tên ẩn là một phần của sổ tính đã chụp trước lệnh, nên cùng bước.
