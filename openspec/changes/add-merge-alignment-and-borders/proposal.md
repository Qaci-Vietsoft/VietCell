# Proposal

## Why

Người dùng cần gộp/bỏ gộp ô, căn giữa tiêu đề, căn dọc, thụt lề, thu nhỏ vừa ô, xoay chữ, gạch chân đôi/gạch ngang và chọn đầy đủ mẫu viền để trình bày báo cáo tiếng Việt đúng chuẩn. Dòng `CEL-02.2` trong `docs/process/wbs.csv` hiện ở trạng thái `partial` vì "Merge, rotation UI and complete border choices remain pending"; thay đổi này hoàn thiện phần còn thiếu và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft.

App: VietCell. CEL-02.2 (WBS 2.3 Font, Alignment (wrap, merge, xoay chữ), Borders). PIC: HuyNV99. Nhánh đề nghị: `add-merge-alignment-and-borders`.

## What Changes

- Gắn `Merges` (`crates/model/src/merge.rs`) vào `Sheet` và bổ sung các lệnh `home.mergeCells`, `home.mergeAcross`, `home.unmergeCells`, `home.mergeCenter` qua `Session::execute`, chỉ giữ giá trị ở ô góc trên-trái, hấp thụ vùng nằm gọn bên trong hoặc từ chối cắt ngang một phần bằng tiếng Việt, hoàn tác một bước.
- Bổ sung các lệnh căn lề nâng cao `home.alignTop`, `home.alignMiddle`, `home.alignBottom`, `home.increaseIndent`, `home.decreaseIndent`, `home.shrinkToFit`, `home.orientation` (xoay chữ `-90..=90` hoặc xếp dọc), cùng `home.doubleUnderline` và `home.strikethrough` dựa trên `StyleTable` (`crates/core/src/style.rs`).
- Mở rộng `home.borders` với đầy đủ mẫu viền (`all`, `outside`, `inside`, `insideHorizontal`, `insideVertical`, `top`, `bottom`, `left`, `right`, `thickOutside`, `thickBottom`, `doubleBottom`, `topBottom`, `topThickBottom`, `topDoubleBottom`, `diagonalDown`, `diagonalUp`, `none`), kiểu nét và màu viền.
- Cập nhật lưới và ribbon Home để vẽ vùng gộp, chữ xoay, thụt lề, thu nhỏ vừa ô, viền đầy đủ (kể cả viền chéo/nét đôi), điều hướng qua vùng gộp và hiển thị nhãn tiếng Việt.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft (`crates/engine/src/cmd/format.rs`, `crates/model/src/style.rs`, `crates/ui-egui/src/ribbon/home.rs`, `crates/ui-egui/src/grid/`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `model/styles-and-formatting`: bổ sung lệnh gộp/bỏ gộp ô, căn dọc, thụt lề, thu nhỏ vừa ô, xoay chữ, gạch chân đôi/gạch ngang và bộ mẫu viền đầy đủ.
- `ui/grid-view`: bổ sung vẽ vùng gộp, điều hướng bàn phím qua ô gộp, hiển thị chữ xoay/thụt lề/thu nhỏ vừa ô, viền đầy đủ và điều khiển trên ribbon Home.

## Impact

`crates/model/src/sheet/mod.rs`, `crates/engine/src/cmd/home.rs`, `crates/ui/src/grid.rs`, `crates/ui/src/gridcraft/ribbon.rs`, `crates/io/src/spreadsheet.rs`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`, `docs/process/wbs.csv` (CEL-02.2). Không thay đổi engine tính toán công thức lõi (`vietcell-calc`).

## Out of scope

- Không bổ sung Conditional Formatting, Format as Table hay Cell Styles (thuộc `add-conditional-formatting-and-styles`, CEL-02.4).
- Không sao chép nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
