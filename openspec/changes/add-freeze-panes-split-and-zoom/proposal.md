# Proposal

## Why

`CEL-10.2` (Freeze Panes, Split, Zoom, Gridlines, Headings) là tính năng thiết yếu khi xem bảng điểm lớn để cố định dòng tiêu đề/cột tên và phóng to/thu nhỏ không làm hỏng độ rộng lưu trong file. GridCraft đã có sẵn kiến trúc 4 góc phần tư (`panes.rs`, `grid/quadrant.rs`, `cmd/view.rs`, `dialogs/zoom.rs`) dưới giấy phép MIT có thể adapt nhanh.

App: VietCell. CEL-10.2 (WBS 2.11 View: Freeze Panes, Split, Zoom, Gridlines, Headings). PIC: HuyNV99. Nhánh đề nghị: `add-freeze-panes-split-and-zoom`.

## What Changes

- Bổ sung các lệnh đã đăng ký `view.freezePanes`, `view.freezeTopRow`, `view.freezeFirstColumn`, `view.unfreezePanes`, `view.split`, `view.gridlines`, `view.headings`, `view.zoom`, `view.zoom100` qua `Session::execute`.
- Hiển thị các vùng cố định (frozen panes) và chia khung (split) trên lưới virtualized trong `crates/ui/src/grid/`, đảm bảo cuộn và điều hướng bàn phím giữ ô đang chọn trong vùng nhìn thấy.
- Bổ sung thanh/nút điều khiển trong tab Hiển thị (View) và thanh trạng thái với nhãn tiếng Việt đầy đủ, hỗ trợ `Ctrl+Wheel` / lệnh Zoom `10%–400%` không làm đổi kích thước hàng/cột lưu trong workbook.
- Ghi nhận nguồn tham chiếu GridCraft (`crates/engine/src/cmd/view.rs`, `crates/ui-egui/src/panes.rs`, `crates/ui-egui/src/grid/quadrant.rs`, `crates/ui-egui/src/dialogs/zoom.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `ui/grid-view`: bổ sung tiêu chí lệnh đăng ký, phím/menu tiếng Việt và giới hạn Zoom `10%–400%` cho Freeze Panes, Split, Gridlines, Headings và Zoom.

## Impact

`crates/model/src/sheet/panes.rs`, `crates/engine/src/cmd/`, `crates/ui/src/grid/`, `crates/ui/src/gridcraft/ribbon.rs`, `crates/ui/src/shell.rs`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`.

## Out of scope

- Chưa bao gồm chế độ xem Page Break Preview / Page Layout (`CEL-10.1`) hoặc New Window (`view.newWindow`).
- Không thay đổi cấu trúc tính toán hay xuất PDF hiện hành.
