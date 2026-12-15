# Design

## Context

VietCell đã có sẵn `AutoFilter`, `ColumnFilter`, `FilterCriterion` (`crates/model/src/filter.rs`), trạng thái ẩn phân biệt nguyên nhân `Hidden::ByHand` / `Hidden::ByFilter` (`crates/model/src/lines.rs`) và mô hình `Outlines` / `OutlineAxis` tối đa 8 tầng (`crates/model/src/sheet/outline.rs`). Các nút `data.filter`, `data.group`, `data.subtotal` đã khai báo trên ribbon Data (`crates/ui/src/gridcraft/ribbon.rs`), nhưng chưa có lệnh engine và giao diện lọc/outline. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) cung cấp tham chiếu đầy đủ cho `data.filter*`, `data.group`/`ungroup`/`hideDetail`/`showDetail`/`showLevels`/`outlineSettings`/`subtotal`, cùng bản vẽ `outline.rs` và `grid/tables.rs`.

## Decisions

- **Tách bạch nguyên nhân ẩn hàng (`Hidden::ByHand` vs `Hidden::ByFilter`)**: Khác với GridCraft suy đoán theo phạm vi AutoFilter, VietCell giữ nguyên bất biến của `crates/model/src/lines.rs`: mọi thao tác lọc hoặc thu gọn nhóm outline chỉ ghi `Hidden::ByFilter` và chỉ mở lại các hàng có `Hidden::ByFilter`. Hàng người dùng tự ẩn (`Hidden::ByHand`) không bị xóa lọc hay bung nhóm làm lộ ra.
- **Đối chiếu và sắp xếp nhãn lọc tiếng Việt**: Danh sách giá trị duy nhất trong hộp lọc dùng `vietcell_core::ord` (`VietnameseCollation`) để sắp xếp và so khớp không phân biệt hoa thường nhưng phân biệt dấu (`"má"` khác `"ma"`), chuẩn hóa khóa Unicode trước khi so sánh và giữ mục `(Trống)` cho ô rỗng/chỉ có khoảng trắng.
- **Lọc nâng cao (`data.advancedFilter`)**: Hỗ trợ chế độ lọc tại chỗ (`inPlace`, ghi `Hidden::ByFilter` lên hàng không khớp vùng `criteria`) hoặc sao chép ra vùng đích (`copyTo`), kèm cờ `unique` loại trùng theo từng dòng hiển thị; kiểm tra giao cắt mảng nhiều ô và xung đột vùng nguồn/đích trước khi đột biến.
- **Outline và Subtotal**: Tái sử dụng `Sheet::outlines` (`MAX_DEPTH = 8`) bổ sung cờ `summary_below` và `summary_right` trên `Sheet` (hoặc `Outlines`). `data.subtotal` nhóm giao dịch thành một bước hoàn tác duy nhất: chèn dòng tổng phụ tại điểm đổi giá trị cột nhóm bằng công thức `=SUBTOTAL(...)`, thêm dòng tổng cộng cuối bảng, tạo các nhóm outline lồng nhau và cảnh báo tiếng Việt nếu dữ liệu chưa sắp xếp theo cột nhóm.
- **Ghi nhận nguồn**: Cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng tệp tham chiếu.

## Validation

- Sau khi có G1, agent kiểm thử độc lập viết scenario tests từ delta spec và xác nhận RED trước khi cài đặt.
- Kiểm tra `openspec validate add-auto-filter-and-outline --strict` và `cargo xtask ci --no-skips` trước khi hoàn thành.
