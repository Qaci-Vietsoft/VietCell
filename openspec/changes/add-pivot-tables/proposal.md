# Proposal

## Why

Người dùng cần tổng hợp dữ liệu lớn theo nhiều chiều bằng PivotTable mà không viết công thức, và nhận gợi ý bố cục phù hợp. Thay đổi này hoàn thiện nhóm Insert (Tables) và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft nhằm đẩy nhanh tiến độ.

App: VietCell. CEL-03.1 (WBS 2.4 Insert: PivotTable, Recommended PivotTables). PIC: HuyNV99. Nhánh đề nghị: `add-pivot-tables`. Liên quan: CEL-03.4 phần PivotChart.

## What Changes

- Bổ sung lệnh `pivot.create`, `pivot.update`, `pivot.refresh`, `pivot.delete` qua `Session::execute` để tạo PivotTable từ vùng hoặc Table với bốn khu vực Rows, Columns, Values, Filters; mỗi lệnh hoàn tác một bước.
- Bổ sung lệnh `pivot.recommend` trả về tối đa 5 bố cục gợi ý dựa trên kiểu dữ liệu của từng cột (Recommended PivotTables).
- Bổ sung PivotChart cơ bản: lệnh `pivot.insertChart` tạo biểu đồ gắn với PivotTable và cập nhật khi pivot làm mới.
- Bổ sung ngăn Pivot Fields trên giao diện với nhãn tiếng Việt, kéo-thả hoặc bàn phím, và thông báo lỗi tiếng Việt.
- Lưu và nạp lại PivotTable qua XLSX; ghi nhận nguồn GridCraft vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `analysis/pivot-tables`: bổ sung lệnh tạo/làm mới/gợi ý PivotTable và PivotChart cơ bản.

## Impact

`crates/model/`, `crates/engine/src/cmd/`, `crates/io/` (XLSX), `crates/ui/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`. Không thay đổi engine công thức lõi.

## Out of scope

- Slicer và Timeline (CEL-03.6, GA) — ghi nhận là thay đổi riêng, thuộc `analysis/pivot-filter-surfaces`, không làm trong thay đổi này.
- Data Model / Power Pivot, OLAP, measure DAX.
- Làm mới tự động khi tệp mở; chỉ làm mới theo lệnh `pivot.refresh`.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
