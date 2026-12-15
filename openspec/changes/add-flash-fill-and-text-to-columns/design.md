# Design

## Context

VietCell đã có `crates/engine/src/cmd/remove_duplicates.rs`, `crates/engine/src/cmd/row_tools.rs`, `crates/io/src/text/parse.rs` và `crates/io/src/text/typing.rs` (phân tách và nhận dạng kiểu CSV), cùng nút `"data.textToColumns"` trên ribbon `crates/ui/src/gridcraft/ribbon.rs`. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) đã cài đặt `data.textToColumns` (`crates/engine/src/cmd/data.rs`, `crates/engine/src/cmd/data/tools.rs`), `flash_fill` tổng hợp chương trình xác định (`crates/engine/src/fill.rs`, `crates/engine/src/cmd/edit.rs`) và giao diện Data (`crates/ui-egui/src/ribbon/data.rs`, `crates/ui-egui/src/dialogs/data.rs`).

## Decisions

- **Text to Columns**: hàm thuần `split_delimited` / cắt theo vị trí ký tự (không cắt theo byte UTF-8) trên một cột nguồn, kiểm tra trùng đè vùng đích trước khi ghi trừ khi có `overwrite: true`, rồi ghi vào `Sheet` trong một giao dịch để hoàn tác một bước.
- **Nhận dạng kiểu**: tái dùng bộ phân tích nhập kiểu của VietCell theo locale đang chọn (`vi-VN` hoặc `en-US`), có tùy chọn giữ nguyên văn bản để không mất số 0 đầu (số điện thoại, mã số).
- **Flash Fill**: tổng hợp chuỗi phép biến đổi xác định (`Lit`, `Tok`, `Initial`, đổi hoa/thường Unicode) từ các ô ví dụ không trống so với cột liền kề bên trái (đọc theo văn bản hiển thị), chuẩn hóa NFC để giữ nguyên dấu tiếng Việt; nếu không có ví dụ hoặc các ví dụ mâu thuẫn thì từ chối ghi và báo lỗi tiếng Việt.
- **Tách lớp & lệnh**: mọi đột biến qua `Session::execute` (`data.textToColumns`, `data.flashFill` / `edit.flashFill`); UI chỉ trả `Action` về `Shell`; CLI và MCP dùng chung lệnh.
- **Bản địa hóa & truy cập**: toàn bộ nhãn dùng `t!(cat, ...)` trong `crates/i18n/locales/vi-VN.toml`, đạt tương phản WCAG 2 và điều hướng bàn phím/AccessKit.
- **Ghi nhận nguồn**: cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng file tham chiếu.

## Risks / Trade-offs

- Dữ liệu mẫu có ít ví dụ dễ gây mơ hồ; giao diện cho xem trước trước khi xác nhận và engine từ chối thay vì đoán mò khi ví dụ mâu thuẫn.
- Tách cột ghi đè lên ô bên phải có thể làm mất công thức hoặc dữ liệu nếu không cảnh báo; luôn kiểm tra trước khi ghi và yêu cầu xác nhận rõ ràng.
