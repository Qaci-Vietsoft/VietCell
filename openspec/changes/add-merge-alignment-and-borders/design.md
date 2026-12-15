# Design

## Context

VietCell đã có `StyleTable` và `Alignment` (`v`, `shrink`, `indent`, `rotation`), `Borders` (`diag_down`, `diag_up`, `BorderStyle`), `Underline::Double`, `Font.strike` trong `crates/core/src/style.rs`, mô-đun `Merges` trong `crates/model/src/merge.rs` (hấp thụ khi bao trùm toàn phần, từ chối khi cắt ngang một phần), cùng lưới virtualized trong `crates/ui/src/grid.rs`. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) đã cài đặt bộ lệnh tương ứng trong `crates/engine/src/cmd/format.rs` và menu/vẽ lưới trong `crates/ui-egui/src/ribbon/home.rs` và `crates/ui-egui/src/grid/`.

## Decisions

- **Vùng gộp trên Sheet**: Gắn `merges: crate::merge::Merges` vào `Sheet` (`crates/model/src/sheet/mod.rs`) để tái sử dụng bất biến "không chồng lấn" của `Merges`. Lệnh gộp chỉ giữ giá trị/công thức ở ô góc trên-trái, xóa nội dung các ô còn lại trong cùng một bước hoàn tác, từ chối nếu cắt ngang vùng gộp khác hoặc giao với Table.
- **Thuộc tính kiểu và viền**: Tái sử dụng `StyleTable` interning sẵn có cho `v`, `indent` (0–250, UI/lệnh kẹp hoặc kiểm tra theo chuẩn), `shrink`, `rotation` (`-90..=90` hoặc `255` cho xếp dọc), `Underline::Double`, `Font.strike` và `Borders`. `home.borders` tính cạnh theo vị trí biên của từng ô trong vùng chọn, đồng thời xóa cạnh kề ngoài vùng khi chọn `none`.
- **Tách lớp & lệnh**: Toàn bộ đột biến đi qua `crates/engine/src/cmd/home.rs` (hoặc mô-đun con của `home`) với tên lệnh ổn định (`home.mergeCells`, `home.mergeAcross`, `home.mergeCenter`, `home.unmergeCells`, `home.orientation`, `home.borders`, `home.increaseIndent`, `home.decreaseIndent`, `home.shrinkToFit`, `home.alignTop`, `home.alignMiddle`, `home.alignBottom`, `home.doubleUnderline`, `home.strikethrough`). `crates/ui/src/` chỉ phát `Action` và vẽ theo kết quả từ engine.
- **Truy cập & Bản địa hóa**: Mọi nút ribbon, menu mẫu viền/xoay chữ và thông báo lỗi dùng `t!(cat, ...)` trong `crates/i18n/locales/vi-VN.toml`, đạt tương phản WCAG 2 và thao tác được bằng bàn phím.
- **Ghi nhận nguồn**: Cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng tệp GridCraft tham chiếu.

## Validation

- Sau khi có G1, agent kiểm thử độc lập viết scenario tests từ delta spec và xác nhận RED trước khi cài đặt.
- Kiểm tra `openspec validate add-merge-alignment-and-borders --strict` và `cargo xtask ci --no-skips` trước khi hoàn thành.
