# Design

## Context

VietCell đã có `crates/model/src/table.rs` (`Table`, `TableColumn`, `TableStyle`), `Sheet.tables` trong `crates/model/src/sheet/mod.rs`, hệ thống lệnh `Session::execute`, `StyleTable` và ribbon khai báo sẵn `"insert.table"`, `"home.formatAsTable"` trong `crates/ui/src/gridcraft/ribbon.rs`. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) đã cài đặt mô hình bảng (`crates/model/src/features.rs`), bảng màu và tự mở rộng (`crates/engine/src/tables.rs`), lệnh bảng (`crates/engine/src/cmd/insert/table.rs`, `crates/engine/src/cmd/extra/data.rs`), tab ngữ cảnh (`crates/ui-egui/src/ribbon/contextual.rs`, `crates/ui-egui/src/grid/tables.rs`) và đọc/ghi XLSX (`crates/xlsx/src/tables.rs`, `crates/xlsx/src/sheet_read.rs`, `crates/xlsx/src/sheet_write.rs`).

## Decisions

- **Mô hình**: `Table` lưu ở cấp `Sheet` gồm `id`, `name`, `range`, `columns`, `header_row`, `totals_row`, `style` và cờ `banded_rows`/`banded_cols`/`first_col`/`last_col`/`filter_button`. Tên bảng duy nhất toàn workbook không phân biệt hoa thường, không trùng tên đã định nghĩa.
- **Tách lớp & lệnh**: toàn bộ đột biến nằm trong `crates/engine/src/cmd/` (`insert.table`, `home.formatAsTable`, `table.*`) qua `Session::execute`; UI chỉ trả `Action` về `Shell`. Mỗi lệnh là một bước undo.
- **Kiểu dáng**: bảng màu (`TableStyleLight1..21`, `Medium1..28`, `Dark1..11`) áp dụng lúc render theo `table_cell_style`, không ghi đè style thủ công của từng ô, trừ khi chạy `table.convertToRange`.
- **Tham chiếu có cấu trúc**: bộ phân tích công thức phân giải `Bang1[Cột]`, `[@Cột]`, `Bang1[#Headers]`, kể cả tên cột tiếng Việt có dấu và khoảng trắng; tự đồng bộ khi đổi tên bảng/cột.
- **Bản địa hóa & truy cập**: mọi nhãn tab, hộp thoại và lỗi dùng `t!(cat, ...)` trong `crates/i18n/locales/vi-VN.toml`, đạt tương phản WCAG 2 và thao tác bằng bàn phím với AccessKit.
- **XLSX**: đọc/ghi `xl/tables/table*.xml` khứ hồi không đổi giá trị hay công thức.
- **Ghi nhận nguồn**: cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng file tham chiếu.

## Risks / Trade-offs

- Bảng chồng lấn ô gộp, công thức mảng nhiều ô hoặc bảng khác bị từ chối bằng tiếng Việt thay vì tự tách/xóa dữ liệu ngoài bảng.
- Tự mở rộng bảng khi nhập liền kề theo `auto_expand_tables` phải đi chung một bước undo với thao tác nhập để hoàn tác nhất quán.
