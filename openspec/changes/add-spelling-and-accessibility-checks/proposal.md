# Proposal

## Why

Người dùng cần kiểm tra chính tả văn bản trong ô, xem thống kê tổng hợp của trang tính/sổ làm việc và rà soát các lỗi khả năng truy cập trước khi chia sẻ hoặc xuất bản. Thay đổi này hoàn thiện nhóm tính năng Review (Proofing và Accessibility) và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft nhằm đẩy nhanh tiến độ.

App: VietCell. CEL-09.1 (WBS 2.10 Review: Spelling — Beta), CEL-09.2 (WBS 2.10 Review: Workbook Statistics, Accessibility — GA). PIC: HuyNV99. Nhánh đề nghị: `add-spelling-and-accessibility-checks`.

## What Changes

- Bổ sung lệnh `review.spelling` (phím tắt `F7`), `review.addToDictionary` và `review.changeSpelling` qua `Session::execute` để rà soát ô văn bản (bỏ qua ô công thức), gợi ý sửa lỗi, thêm từ vào từ điển người dùng và thay thế một hoặc tất cả lượt xuất hiện với hoàn tác một bước; báo lỗi tiếng Việt trung thực nếu chưa có từ điển khả dụng.
- Bổ sung lệnh `review.workbookStatistics` trả về số liệu trang tính hiện tại và toàn sổ làm việc (số sheet, ô kết thúc, số ô có dữ liệu, bảng, công thức, biểu đồ, ghi chú/bình luận, tên định nghĩa).
- Bổ sung lệnh `review.checkAccessibility` kiểm tra toàn sổ làm việc để phát hiện đối tượng thiếu văn bản thay thế (ảnh, hình khối, biểu đồ), vùng ô gộp và trang tính giữ tên mặc định, trả về danh sách có vị trí và mô tả tiếng Việt.
- Bổ sung hộp thoại Kiểm tra chính tả, Thống kê sổ làm việc và Kiểm tra khả năng truy cập trong giao diện với nhãn tiếng Việt, điều hướng bàn phím đầy đủ và đầu ra CLI/MCP đồng nhất.
- Ghi nhận nguồn tham chiếu và SHA-256 từ GridCraft (`crates/engine/src/cmd/spelling.rs`, `crates/engine/src/cmd/review.rs`, `crates/ui-egui/src/dialogs/spelling.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `localization/text-services`: bổ sung lệnh kiểm tra chính tả, từ điển người dùng, thay thế văn bản và xử lý khi thiếu từ điển.
- `model/workbook-structure`: bổ sung truy vấn thống kê cấu trúc trang tính và toàn sổ làm việc.
- `ui/accessibility`: bổ sung lệnh kiểm tra khả năng truy cập sổ làm việc và hộp thoại tiếng Việt thao tác bằng bàn phím cho kiểm tra chính tả, thống kê và truy cập.

## Impact

`crates/engine/src/cmd/`, `crates/engine/src/settings/`, `crates/ui/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`. Không thay đổi engine tính toán công thức lõi (`vietcell-calc`) và không gửi dữ liệu người dùng ra ngoài máy.

## Out of scope

- Từ điển đồng nghĩa (`review.thesaurus`), dịch thuật (`CEL-09.3`), ghi chú/bình luận có luồng (`CEL-09.4`) và bảo vệ trang tính/sổ làm việc (`CEL-09.5`, thuộc `add-threaded-comments-and-sheet-protection`).
- Kiểm tra chính tả bằng AI đám mây (yêu cầu qua Shield AI trước nếu triển khai sau).
- Kiểm tra tương phản màu tự động toàn trang tính ngoài các đối tượng/nhãn đã quy định ở `ui/accessibility`.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
