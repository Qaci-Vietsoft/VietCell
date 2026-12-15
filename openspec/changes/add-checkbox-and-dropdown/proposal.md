# Proposal

## Why

Người dùng cần chèn và thao tác trực tiếp Checkbox và Dropdown danh sách trong bảng tính để hoàn thiện nhóm tính năng Insert (Google) và Data Validation, đồng thời tái sử dụng thiết kế/mã nguồn MIT từ GridCraft nhằm đẩy nhanh tiến độ bàn giao local.

App: VietCell. CEL-04.1 (WBS 2.5 Insert Google: Checkbox, Dropdown), CEL-07.4 (WBS 2.8 Data: Data Validation — phạm vi danh sách chọn). PIC: HuyNV99. Nhánh đề nghị: `add-checkbox-and-dropdown`.

## What Changes

- Bổ sung lệnh `insert.checkbox` và `cell.toggleCheckbox` (hỗ trợ phím `Space` và click chuột trên ô checkbox) qua `Session::execute`, mặc định giá trị `FALSE` cho ô trống, giữ nguyên công thức nếu có, hoàn tác một bước.
- Bổ sung lệnh thiết lập và kiểm tra quy tắc danh sách (`data.validation`) với danh sách giá trị trực tiếp hoặc vùng tham chiếu, hiển thị nút mũi tên dropdown ở ô đang chọn có validation dạng danh sách và cho phép chọn giá trị tiếng Việt bằng chuột/bàn phím.
- Bổ sung bản dịch tiếng Việt cho toàn bộ nhãn, nút điều khiển và thông báo lỗi validation.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft (`crates/engine/src/cmd/extra/cells.rs`, `crates/engine/src/cmd/data/validation.rs`, `crates/ui-egui/src/grid/`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `model/conditional-formatting-and-validation`: bổ sung tiêu chí ô checkbox và mở rộng quy tắc danh sách/dropdown kèm thông báo tiếng Việt.
- `ui/grid-view`: bổ sung hiển thị và tương tác checkbox, nút dropdown và danh sách chọn trên lưới.

## Impact

`crates/model/`, `crates/engine/src/cmd/`, `crates/ui/src/grid/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`. Không thay đổi engine tính toán công thức lõi (`vietcell-calc`).

## Out of scope

- Chưa bao gồm Smart chips (GA, `CEL-04.2`), Slider/SpinButton/Button form controls (chưa có trong WBS), hay toàn bộ các loại validation số/ngày/công thức phức tạp ngoài quy tắc danh sách và kiểm tra giá trị cơ bản.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
