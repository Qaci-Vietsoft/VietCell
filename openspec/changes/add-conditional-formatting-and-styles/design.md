# Design

## Context

VietCell đã có sẵn mô hình quy tắc định dạng có điều kiện trong `crates/model/src/cf.rs`, `crates/model/src/cf/kinds.rs` (hỗ trợ so sánh tiếng Việt phân biệt dấu không phân biệt hoa thường), `crates/model/src/cf/visual.rs` (`DataBar`, `ColorScale`, `IconSet`), mô hình bảng trong `crates/model/src/table.rs` (`Table`, `TableStyle`), và nút `home.conditionalFormatting` / `home.formatAsTable` trong `crates/ui/src/gridcraft/ribbon.rs`. Tuy nhiên chưa có lệnh engine, bộ phân giải kiểu bảng, `Workbook::cell_styles`, hay phần vẽ lớp phủ và thư viện mẫu trên UI. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) đã có sẵn các mô-đun tương ứng.

## Decisions

- **Định dạng có điều kiện (CF)**: Tái sử dụng `Sheet::cf_rules` (`crates/model/src/cf.rs`) với danh sách có thứ tự ưu tiên theo vị trí. Các lệnh `home.conditionalFormat`, `home.manageRules`, `home.clearRules` kiểm tra cú pháp công thức qua parser của VietCell trước khi lưu (từ chối công thức rỗng hoặc sai cú pháp, tránh sinh tệp XLSX hỏng), và tự động dịch tham chiếu tương đối khi xóa một phần vùng phủ làm đổi ô góc trên-trái.
- **Đánh giá và vẽ lớp phủ CF**: Kết quả CF được phân giải khi hiển thị/truy vấn theo thứ tự ưu tiên (`Effect::take_gaps_from`, tôn trọng `stop_if_true`) mà không ghi đè `Cell::style` trong `StyleTable`. Thanh dữ liệu, thang màu và bộ biểu tượng vẽ ở lớp phủ trên nền ô trước viền và đường chọn.
- **Cell Styles**: Thêm `pub cell_styles: Vec<(String, Style)>` vào `Workbook` cho kiểu người dùng tạo qua `home.newCellStyle`. Kiểu dựng sẵn (`Normal`, `Good`, `Bad`, `Neutral`, `Heading 1..4`, `Title`, `Total`, `Accent1..6`, `Comma`, `Currency`, `Percent`...) tra theo tên khóa chuẩn tiếng Anh; giao diện dịch tên hiển thị qua `t!(cat, ...)` nhưng luôn gửi khóa chuẩn vào `home.cellStyle`.
- **Format as Table**: Bộ công thức tạo bảng màu (`TableStyleLight1..21`, `Medium1..28`, `Dark1..11`) được chuyển sang mô-đun phân giải kiểu bảng ở `crates/engine/`, chỉ áp dụng màu nền/chữ/viền mặc định của bảng vào các thuộc tính chưa được ô tự đặt (`PatternType::None`, `Color::Auto`, `BorderLine::is_none()`).
- **Ghi nhận nguồn**: Cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng tệp tham chiếu.

## Validation

- Sau khi có G1, agent kiểm thử độc lập viết scenario tests từ delta spec và xác nhận RED trước khi cài đặt.
- Kiểm tra `openspec validate add-conditional-formatting-and-styles --strict` và `cargo xtask ci --no-skips` trước khi hoàn thành.
