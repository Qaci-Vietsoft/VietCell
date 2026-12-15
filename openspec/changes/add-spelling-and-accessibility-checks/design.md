# Design

## Context

VietCell đã có lớp lệnh `Session::execute`, chuẩn hoá Unicode tiếng Việt NFC (`localization/text-services`), mô hình trang tính/đối tượng trực quan (`crates/model/`) và khung hộp thoại/AccessKit (`crates/ui/`). GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`, MIT) đã cài đặt `review.spelling` / `review.addToDictionary` / `review.changeSpelling` (`crates/engine/src/cmd/spelling.rs`), `review.workbookStatistics` / `review.checkAccessibility` (`crates/engine/src/cmd/review.rs`) và hộp thoại tương ứng (`crates/ui-egui/src/dialogs/spelling.rs`, `crates/ui-egui/src/dialogs.rs`).

## Decisions

- **Lệnh trước, giao diện sau**: mọi truy vấn và đột biến đi qua `review.spelling`, `review.addToDictionary`, `review.changeSpelling`, `review.workbookStatistics` và `review.checkAccessibility` trong `crates/engine/src/cmd/`. Giao diện chỉ dựng hộp thoại từ kết quả lệnh và gọi `Session::execute`.
- **Từ điển và hoạt động ngoại tuyến trên Windows/wasm32**: GridCraft chỉ đọc `/usr/share/dict/words` trên macOS/Linux nên thất bại trên Windows và wasm32. VietCell cung cấp danh sách từ cơ sở có giới hạn kích thước (hoặc seam tiêm từ điển kiểm thử) kết hợp từ điển người dùng ở tầng cấu hình phiên; nếu từ điển cho ngôn ngữ yêu cầu không có sẵn, `review.spelling` trả lỗi tiếng Việt rõ ràng thay vì im lặng báo không có lỗi.
- **Chuẩn hoá & giới hạn kiểm tra chính tả**: bỏ qua ô chứa công thức, từ dưới 2 ký tự hoặc viết hoa toàn bộ; chuẩn hoá NFC trước khi tra; giới hạn độ dài từ sinh gợi ý (`<= 64` ký tự) và số vấn đề mỗi lượt (`<= 500`) để không treo phiên. `review.changeSpelling` giữ nguyên phần văn bản khác trong ô và hoàn tác một bước (với `all: true`, gộp một bước undo).
- **Thống kê & kiểm tra truy cập chỉ đọc**: `review.workbookStatistics` và `review.checkAccessibility` là truy vấn không đột biến lịch sử undo; kiểm tra truy cập quét thiếu alt text ở ảnh, hình khối và biểu đồ, vùng ô gộp và tên trang tính mặc định (`Sheet*` / `Trang*`).
- **Bản địa hoá và truy cập**: toàn bộ tiêu đề, nhãn nút (`Bỏ qua một lần`, `Thêm vào từ điển`, `Thay thế`, `Thay thế tất cả`), kết quả thống kê và mô tả lỗi truy cập dùng `t!(cat, ...)` trong `crates/i18n/locales/vi-VN.toml`, thao tác được bằng bàn phím (`F7`, `Tab`, `Enter`, `Escape`) và thông báo qua AccessKit/live region.
- **Ghi nhận nguồn**: cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` với revision `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b` và SHA-256 từng tệp tham chiếu.

## Risks / Trade-offs

- Từ điển tiếng Việt đầy đủ có dung lượng lớn và hiện tượng từ ghép tách rời: phạm vi đợt này kiểm tra theo đơn vị từ chuẩn hoá NFC và cho phép bổ sung vào từ điển người dùng; từ ghép đa âm tiết chưa đánh giá ngữ cảnh.
- Danh sách vấn đề truy cập trên sổ làm việc lớn: áp dụng giới hạn số mục báo cáo hợp lý kèm cờ cắt bớt để giữ độ phản hồi UI/CLI.
