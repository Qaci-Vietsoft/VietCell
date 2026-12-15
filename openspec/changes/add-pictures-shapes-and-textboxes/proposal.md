# Proposal

## Why

Người dùng cần chèn hình ảnh, hình khối và hộp văn bản lên trang tính để minh hoạ và trình bày báo cáo, hoàn thiện nhóm Insert và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft nhằm đẩy nhanh tiến độ.

App: VietCell. CEL-03.3 (WBS 2.4 Insert: Pictures, Shapes, Text box; WordArt và Icons xem Out of scope), CEL-03.8 (WBS 2.4 Insert: Header & Footer, Equation — phần Symbol đã có). PIC: HuyNV99. Nhánh đề nghị: `add-pictures-shapes-and-textboxes`.

## What Changes

- Bổ sung lệnh `object.insertImage`, `object.insertShape`, `object.insertTextBox`, `object.update`, `object.delete` qua `Session::execute`, mỗi lệnh hoàn tác một bước.
- Mọi đối tượng có văn bản thay thế (alt text); chèn ảnh/hình thiếu alt text vẫn được phép nhưng giao diện nhắc nhập và ghi nhận trạng thái.
- Bổ sung lệnh `page.setHeaderFooter` để đặt đầu trang/chân trang (trái, giữa, phải) với mã trường (số trang, tổng số trang, ngày, tên sheet) dùng cho in và xuất PDF.
- Bổ sung lệnh `insert.equation` chèn phương trình dạng văn bản tuyến tính vào hộp văn bản.
- Bổ sung giao diện chọn, kéo, đổi kích thước đối tượng với nhãn tiếng Việt và thông báo lỗi tiếng Việt.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `model/visual-objects`: bổ sung lệnh chèn ảnh/hình/hộp văn bản, đầu trang/chân trang và phương trình.
- `ui/grid-view`: bổ sung chọn, kéo và đổi kích thước đối tượng trên lưới.

## Impact

`crates/model/`, `crates/engine/src/cmd/`, `crates/io/` (XLSX, in/PDF), `crates/ui/src/grid/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`. Không thay đổi engine công thức lõi.

## Out of scope

- WordArt và Icons (CEL-03.3 phần còn lại), SmartArt, ảnh động/video, 3D model.
- Trình soạn phương trình đồ hoạ nhiều tầng (chỉ nhận chuỗi tuyến tính).
- Chỉnh sửa ảnh (lọc màu, xoá nền).
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
