# Proposal

## Why

Người dùng cần tạo biểu đồ và sparkline từ vùng dữ liệu để trực quan hoá số liệu ngay trong bảng tính, hoàn thiện nhóm Insert (Illustrations/Charts) và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft nhằm đẩy nhanh tiến độ.

App: VietCell. CEL-03.4 (WBS 2.4 Insert: Charts cột, đường, tròn, kết hợp, phân tán; PivotChart), CEL-03.5 (WBS 2.4 Insert: Sparklines). PIC: HuyNV99. Nhánh đề nghị: `add-charts-and-sparklines`.

## What Changes

- Bổ sung lệnh `chart.insert`, `chart.update`, `chart.delete` qua `Session::execute` để tạo/sửa/xoá biểu đồ cột, đường, tròn, kết hợp và phân tán gắn với vùng dữ liệu; mỗi lệnh hoàn tác một bước.
- Bổ sung lệnh `sparkline.insert`, `sparkline.clear` cho nhóm sparkline dạng đường, cột và thắng/thua trong ô đích.
- Bổ sung hộp thoại và ngăn chỉnh sửa biểu đồ/sparkline trên giao diện với nhãn tiếng Việt, và thông báo lỗi tiếng Việt khi vùng dữ liệu không hợp lệ.
- Lưu và nạp lại biểu đồ/sparkline qua XLSX mà không đổi giá trị hay công thức.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` đối với phần mã được tái sử dụng.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `model/chart-definition`: bổ sung lệnh tạo/sửa biểu đồ từ vùng dữ liệu, tự nhận dải nhãn/chuỗi và lỗi tiếng Việt.
- `render/sparklines`: bổ sung lệnh chèn/xoá nhóm sparkline và kiểm tra vùng nguồn/đích.

## Impact

`crates/model/`, `crates/engine/src/cmd/`, `crates/render/`, `crates/io/` (XLSX), `crates/ui/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`. Không thay đổi engine tính toán công thức lõi.

## Out of scope

- PivotChart (thuộc `add-pivot-tables`), biểu đồ 3D, biểu đồ bản đồ, bản đồ nhiệt, biểu đồ thác nước/phễu.
- Trendline nâng cao và error bar ngoài những gì `model/chart-definition` đã quy định.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
