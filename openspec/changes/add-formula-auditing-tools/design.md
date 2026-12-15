# Design

## Context

VietCell đã có bộ tính toán và đồ thị phụ thuộc (`crates/engine/src/calculation.rs`), lệnh công thức (`crates/engine/src/cmd/formula.rs`), lưới virtualized (`crates/ui/src/grid.rs`) và nút `"formulas.tracePrecedents"` trên ribbon `crates/ui/src/gridcraft/ribbon.rs`. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) đã cài đặt đầy đủ các lệnh kiểm tra công thức (`crates/engine/src/cmd/formulas.rs`), Watch Window (`crates/engine/src/cmd/extra/window.rs`), nhóm Auditing trên ribbon (`crates/ui-egui/src/ribbon/formulas.rs`), ngăn Watch Window (`crates/ui-egui/src/panes.rs`) và vẽ mũi tên trên lưới (`crates/ui-egui/src/grid/show.rs`).

## Decisions

- **Truy vết chỉ đọc**: `formulas.tracePrecedents`, `formulas.traceDependents`, `formulas.traceError` truy vấn đồ thị phụ thuộc của `Calc`, trả danh sách `{sheet, range/cell}` trực tiếp (hoặc chuỗi lỗi có giới hạn bước để không lặp vô hạn), không đổi dữ liệu và không tạo bước undo.
- **Trạng thái mũi tên**: lưu trong `GridState` của UI theo trang tính, tự xóa khi chạy `formulas.removeArrows`, không lưu vào tệp `.xlsx`.
- **Show Formulas**: cờ `show_formulas` lưu theo trang tính; khi bật, lưới hiển thị chuỗi công thức theo locale đang chọn (dấu `;` và `,` thập phân cho `vi-VN`) bằng `display_formula`, giá trị tính toán giữ nguyên.
- **Error Checking & Evaluate Formula**: `formulas.errorChecking` duyệt ô lỗi theo thứ tự hàng rồi cột và liệt kê tham chiếu vòng, mỗi mã lỗi có giải thích tiếng Việt trong `vi-VN.toml`. `formulas.evaluateFormula` đánh giá từng nút biểu thức con bằng bộ đánh giá lõi không tác dụng phụ.
- **Watch Window**: `formulas.watchWindow` quản lý danh sách ô theo dõi (thêm, xóa, liệt kê `{sheet, cell, value, formula}`), không tạo bước undo và tự cập nhật khi workbook tính lại.
- **Bản địa hóa & truy cập**: toàn bộ nhãn dùng `t!(cat, ...)` trong `crates/i18n/locales/vi-VN.toml`, đạt tương phản WCAG 2 và điều hướng bàn phím/AccessKit.
- **Ghi nhận nguồn**: cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng file tham chiếu.

## Risks / Trade-offs

- Truy vết trên công thức động như `INDIRECT`/`OFFSET` hoặc danh sách rất lớn cần giới hạn số liên kết/mũi tên để giữ mượt khung hình.
- Tách bạch trạng thái hiển thị mũi tên (UI) và truy vấn đồ thị (engine) để CLI và MCP kiểm tra được đầy đủ mà không phụ thuộc GUI.
