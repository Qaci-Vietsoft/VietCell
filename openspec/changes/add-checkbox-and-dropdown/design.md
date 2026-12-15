# Design

## Context

VietCell đã có bảng `StyleTable`, `NumFmt`, hệ thống lệnh `Session::execute` và lưới virtualized trong `crates/ui/src/grid.rs`. GridCraft (`4e8fe95d`) đã cài đặt sẵn `insert.checkbox` / `cell.toggleCheckbox` (`crates/engine/src/cmd/extra/cells.rs`), `data.validation` (`crates/engine/src/cmd/data/validation.rs`) và phần vẽ/tương tác trên lưới (`crates/ui-egui/src/grid/`).

## Decisions

- **Mô hình lưu trữ**: Ô checkbox dùng `num_fmt = "checkbox"` (hoặc cờ định dạng tương thích) trong `StyleTable` như GridCraft để interning không tốn bộ nhớ; quy tắc validation lưu ở cấp `Sheet` (`crates/model/src/validation.rs`) gồm `ranges`, `ValidationKind::List`, `ErrorStyle`, thông báo input/error tùy chọn.
- **Tách lớp & lệnh**: Toàn bộ đột biến nằm ở `crates/engine/src/cmd/` (`insert.checkbox`, `cell.toggleCheckbox`, `data.validation`, `data.validate`, `data.clearValidation`). Giao diện trong `crates/ui/src/grid/` chỉ trả `Action` về `Shell` để gọi `Session::execute`.
- **Truy cập & Bản địa hóa**: Mọi nút dropdown, hộp kiểm đều có nhãn `t!(cat, ...)` trong `crates/i18n/locales/vi-VN.toml`, đạt tương phản WCAG 2 và có thể thao tác bằng bàn phím (`Space`, `Alt+Down`, `Escape`).
- **Ghi nhận nguồn**: Cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng file tham chiếu.

## Validation

- Sau khi có G1, agent kiểm thử độc lập viết scenario tests từ delta spec và xác nhận RED trước khi cài đặt.
- Kiểm tra `cargo xtask ci --no-skips` và `openspec validate add-checkbox-and-dropdown --strict` trước khi đánh dấu hoàn thành.
