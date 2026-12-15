# Proposal

## Why

Người dùng cần bật bộ lọc tự động (AutoFilter), lọc nâng cao (Advanced Filter) theo vùng điều kiện và gom nhóm/tổng phụ phân cấp (Outline: Group, Ungroup, Subtotal) để tra cứu, tóm tắt và thu gọn bảng dữ liệu lớn bằng tiếng Việt. Dòng `CEL-07.2` trong `docs/process/wbs.csv` đang ở trạng thái `partial` ("ordinary/advanced filters remain pending") và dòng `CEL-07.8` đang ở trạng thái `planned`; thay đổi này hoàn thiện cả hai và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft.

App: VietCell. CEL-07.2 (WBS 2.8 Sort, Filter, Advanced Filter — phần Filter & Advanced Filter), CEL-07.8 (WBS 2.8 Group / Ungroup / Subtotal outline). PIC: HuyNV99. Nhánh đề nghị: `add-auto-filter-and-outline`.

## What Changes

- Bổ sung các lệnh AutoFilter `data.filter`, `data.filterBy`, `data.clearFilter`, `data.reapply` qua `Session::execute` dựa trên `AutoFilter` (`crates/model/src/filter.rs`) và `Hidden::ByFilter` (`crates/model/src/lines.rs`), hỗ trợ lọc danh sách giá trị, trống/không trống, điều kiện tùy chỉnh (ký tự đại diện), Top N/%, trên/dưới trung bình, màu chữ/nền và khoảng thời gian theo ngữ cảnh tiếng Việt (không phân biệt hoa thường, phân biệt dấu); bảo toàn hàng do người dùng tự ẩn (`Hidden::ByHand`) khi xóa lọc.
- Bổ sung lệnh `data.advancedFilter` hỗ trợ lọc tại chỗ (`inPlace`) hoặc sao chép kết quả (`copy`) sang vùng đích từ vùng điều kiện (`criteria`), kèm tùy chọn giữ dòng duy nhất (`unique`) và hoàn tác một bước.
- Bổ sung các lệnh outline `data.group`, `data.ungroup`, `data.hideDetail`, `data.showDetail`, `data.showLevels`, `data.outlineSettings` và `data.subtotal` dựa trên `Outlines` (`crates/model/src/sheet/outline.rs`), hỗ trợ tối đa 8 tầng lồng nhau, chèn dòng tổng phụ/tổng cộng bằng `=SUBTOTAL(...)` với nhãn tiếng Việt và hoàn tác một bước.
- Cập nhật lưới vẽ nút mũi tên lọc ở tiêu đề, hộp bật danh sách lọc tiếng Việt, thanh lề outline với nút tầng `1..8` và `-`/`+`, cùng các nút trên ribbon Data.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft (`crates/engine/src/cmd/data/filter.rs`, `crates/engine/src/cmd/data/grouping.rs`, `crates/engine/src/outline.rs`, `crates/ui-egui/src/outline.rs`, `crates/ui-egui/src/ribbon/data.rs`, `crates/ui-egui/src/dialogs/data.rs`, `crates/ui-egui/src/grid/tables.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `analysis/data-tools`: bổ sung lệnh AutoFilter, Advanced Filter và Outline Subtotal kèm kiểm tra vùng/điều kiện và thông báo lỗi tiếng Việt.
- `model/workbook-structure`: bổ sung lệnh `data.group`, `data.ungroup`, `data.hideDetail`, `data.showDetail`, `data.showLevels` và `data.outlineSettings` gắn `OutlineAxis` với `Hidden::ByFilter`/`Hidden::ByHand`.
- `ui/grid-view`: bổ sung nút lọc trên hàng tiêu đề, hộp lọc tiếng Việt, thanh lề outline và điều khiển trên ribbon Data.

## Impact

`crates/model/src/filter.rs`, `crates/model/src/sheet/outline.rs`, `crates/engine/src/cmd/`, `crates/io/src/spreadsheet.rs`, `crates/ui/src/grid.rs`, `crates/ui/src/gridcraft/ribbon.rs`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`, `docs/process/wbs.csv` (CEL-07.2, CEL-07.8). Không thay đổi cú pháp cốt lõi của `vietcell-calc`.

## Out of scope

- Không bổ sung sắp xếp theo màu hay danh sách tùy chỉnh (phần Sort của CEL-07.2 tách riêng hoặc đã có nền tảng `data.sort`).
- Không bổ sung Slicer, Timeline hay Filter Views dùng chung (thuộc `CEL-03.6` và `CEL-08.2`).
- Không sao chép nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
