# Proposal

## Why

Người dùng cần định dạng có điều kiện (Conditional Formatting) để làm nổi bật dữ liệu theo quy tắc/biểu đồ trực quan trong ô, áp dụng nhanh bộ kiểu ô có sẵn hoặc tự tạo (Cell Styles), và định dạng vùng thành bảng có sọc màu (Format as Table) từ tab Home. Dòng `CEL-02.4` trong `docs/process/wbs.csv` hiện ở trạng thái `planned`; thay đổi này hoàn thiện toàn bộ nhóm Styles trên tab Home và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft.

App: VietCell. CEL-02.4 (WBS 2.3 Conditional Formatting, Format as Table, Cell Styles). PIC: HuyNV99. Nhánh đề nghị: `add-conditional-formatting-and-styles`.

## What Changes

- Bổ sung lệnh `home.conditionalFormat`, `home.manageRules`, `home.clearRules` qua `Session::execute` dựa trên mô hình `cf` sẵn có (`crates/model/src/cf.rs`), hỗ trợ đủ quy tắc giá trị, văn bản tiếng Việt, ngày tháng, xếp hạng, trung bình, trùng lặp/duy nhất, công thức, thang màu, thanh dữ liệu và bộ biểu tượng; hoàn tác một bước và không sửa `StyleTable` của ô.
- Bổ sung `cell_styles` vào `Workbook` (`crates/model/src/workbook.rs`) và các lệnh `home.cellStyle`, `home.newCellStyle` hỗ trợ danh mục kiểu dựng sẵn và kiểu người dùng tự định nghĩa; tách biệt kiểu chỉ đổi `num_fmt` với kiểu đầy đủ.
- Bổ sung lệnh `home.formatAsTable` qua `Session::execute` và bộ bảng màu `TableStyleLight1..21`, `TableStyleMedium1..28`, `TableStyleDark1..11` dựa trên `Table` (`crates/model/src/table.rs`), tự đổi kiểu khi con trỏ nằm trong bảng hoặc tạo bảng mới trên vùng chọn.
- Cập nhật lưới vẽ hiệu ứng định dạng có điều kiện (màu chữ/nền, thanh dữ liệu, thang màu, bộ biểu tượng), sọc bảng, cùng menu và thư viện chọn mẫu bằng tiếng Việt trên ribbon Home > Styles.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft (`crates/engine/src/cmd/insert/cond_format.rs`, `crates/engine/src/cmd/insert/table.rs`, `crates/engine/src/cmd/format/cell_styles.rs`, `crates/engine/src/cmd/extra/cells.rs`, `crates/engine/src/tables.rs`, `crates/ui-egui/src/ribbon/galleries.rs`, `crates/ui-egui/src/dialogs/cond_format_rules.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `model/conditional-formatting-and-validation`: bổ sung lệnh thêm, quản lý thứ tự/sửa/xóa và dọn quy tắc định dạng có điều kiện kèm kiểm tra công thức và ngưỡng tiếng Việt.
- `model/styles-and-formatting`: bổ sung lệnh áp dụng/tạo Cell Styles và Format as Table kèm độ ưu tiên định dạng không ghi đè thuộc tính riêng của ô.
- `ui/grid-view`: bổ sung vẽ lớp phủ định dạng có điều kiện, sọc bảng và thư viện Styles trên giao diện tiếng Việt.

## Impact

`crates/model/src/workbook.rs`, `crates/model/src/cf/`, `crates/model/src/table.rs`, `crates/engine/src/cmd/`, `crates/io/src/spreadsheet.rs`, `crates/ui/src/grid.rs`, `crates/ui/src/gridcraft/ribbon.rs`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`, `docs/process/wbs.csv` (CEL-02.4). Không thay đổi cú pháp cốt lõi của `vietcell-calc`.

## Out of scope

- Không bổ sung tab ngữ cảnh Table Design đầy đủ, đổi tên/đổi kích thước bảng hay tham chiếu có cấu trúc nâng cao (thuộc `add-tables-and-design-tab`, CEL-03.2).
- Không bổ sung Slicer, Timeline hay PivotChart.
- Không sao chép nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
