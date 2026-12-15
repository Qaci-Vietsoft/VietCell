# Proposal

## Why

Người dùng cần biến một vùng dữ liệu thành Table (định dạng bảng) có tên, hàng tiêu đề, kiểu dáng và tab ngữ cảnh Thiết kế bảng để quản lý dữ liệu có cấu trúc, đồng thời tái sử dụng thiết kế/mã nguồn MIT từ GridCraft nhằm đẩy nhanh tiến độ bàn giao local.

App: VietCell. CEL-03.2 (WBS 2.4 Insert: Table). PIC: HuyNV99. Nhánh đề nghị: `add-tables-and-design-tab`.

## What Changes

- Bổ sung lệnh `insert.table`, `home.formatAsTable`, `table.rename`, `table.resize`, `table.convertToRange`, `table.headerRow`, `table.totalRow`, `table.bandedRows`, `table.bandedColumns`, `table.firstColumn`, `table.lastColumn`, `table.style` và `table.totalFunction` qua `Session::execute`, mỗi lệnh hoàn tác được trong một bước.
- Bổ sung hộp thoại "Định dạng thành bảng" với chọn kiểu, tùy chọn "Bảng có hàng tiêu đề" và kiểm tra vùng hợp lệ.
- Bổ sung tab ngữ cảnh "Thiết kế bảng" (Table Design) với tên bảng, hàng tiêu đề, hàng tổng, xen kẽ hàng/cột, nhấn mạnh cột đầu/cuối và đổi kiểu dáng.
- Bổ sung nút lọc ở hàng tiêu đề, phân giải tham chiếu có cấu trúc (`Bang1[Cột]`, `[@Cột]`, `Bang1[#Headers]`), tự mở rộng bảng khi nhập liền kề và khứ hồi XLSX `xl/tables/table*.xml`.
- Bổ sung bản dịch tiếng Việt cho toàn bộ nhãn, nút và thông báo lỗi; ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft (`crates/model/src/features.rs`, `crates/engine/src/tables.rs`, `crates/engine/src/cmd/insert/table.rs`, `crates/engine/src/cmd/extra/data.rs`, `crates/ui-egui/src/ribbon/contextual.rs`, `crates/ui-egui/src/grid/tables.rs`, `crates/xlsx/src/tables.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `model/defined-names-and-tables`: bổ sung lệnh tạo, đổi tên, đổi kích thước, chuyển về vùng, tùy chọn bảng, tham chiếu có cấu trúc và khứ hồi dữ liệu bảng.
- `ui/dialogs-and-panes`: bổ sung hộp thoại "Định dạng thành bảng" bằng tiếng Việt.
- `ui/application-shell`: bổ sung tab ngữ cảnh "Thiết kế bảng" trên ribbon khi ô chọn nằm trong bảng.

## Impact

`crates/model/src/table.rs`, `crates/model/src/sheet/mod.rs`, `crates/engine/src/cmd/`, `crates/io/`, `crates/ui/src/gridcraft/ribbon.rs`, `crates/ui/src/grid.rs`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`.

## Out of scope

- PivotTable (`CEL-03.1`, thuộc `add-pivot-tables`), Slicer (`CEL-03.6`), AutoFilter đầy đủ (`CEL-07.2`, thuộc `add-auto-filter-and-outline`), và Remove Duplicates (`CEL-07.3`, đã có).
- Bảng liên kết dữ liệu ngoài (Query Table / XML map) và Quick Analysis.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
