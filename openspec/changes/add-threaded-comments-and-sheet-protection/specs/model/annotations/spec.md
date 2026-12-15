## ADDED Requirements

### Requirement: Threaded comment lifecycle

Hệ thống SHALL hỗ trợ bình luận theo luồng qua `review.newComment`, `review.replyComment`, `review.resolveComment` và `review.convertToComments`, lưu tên tác giả cấu hình và thời gian theo locale tiếng Việt; mỗi lệnh hoàn tác một bước và báo lỗi tiếng Việt.

#### Scenario: Add comment and reply
- GIVEN ô B2 chưa có bình luận
- WHEN chạy `review.newComment` với nội dung `"Kiểm tra lại số liệu"` rồi `review.replyComment` với `"Đã kiểm tra"`
- THEN B2 có luồng gồm 2 phần tử đúng thứ tự, mỗi phần tử có tác giả và thời gian

#### Scenario: Empty comment is rejected
- GIVEN ô B2 được chọn
- WHEN chạy `review.newComment` với nội dung chỉ gồm khoảng trắng
- THEN lệnh bị từ chối và báo lỗi tiếng Việt `"Nội dung bình luận không được để trống."`

#### Scenario: Resolve and reopen
- GIVEN B2 có luồng bình luận chưa giải quyết
- WHEN chạy `review.resolveComment` với `resolved = true`
- THEN luồng được đánh dấu đã giải quyết, vẫn giữ nội dung và undo khôi phục trạng thái cũ

### Requirement: Delete and navigate comment threads

Hệ thống SHALL xóa luồng bình luận qua `review.deleteComment` và điều hướng qua `review.previousComment`/`review.nextComment`, từ chối thao tác trên ô không có bình luận bằng thông báo tiếng Việt.

#### Scenario: Delete comment on cell
- GIVEN B2 có luồng bình luận
- WHEN chạy `review.deleteComment` tại B2
- THEN luồng bị xóa và undo một lần khôi phục toàn bộ nội dung

#### Scenario: Delete on cell without comment
- GIVEN ô C3 không có bình luận
- WHEN chạy `review.deleteComment` trên C3
- THEN lệnh báo lỗi tiếng Việt `"Ô không có bình luận."` và không thay đổi dữ liệu

### Requirement: Notes coexist with threaded comments

Hệ thống SHALL giữ Notes cổ điển độc lập với bình luận theo luồng; thao tác trên loại này SHALL NOT làm đổi loại kia và giữ nguyên nội dung tiếng Việt có dấu.

#### Scenario: Cell has both
- GIVEN ô B2 có một Note và một luồng bình luận
- WHEN xóa bình luận theo luồng bằng `review.deleteComment`
- THEN Note của B2 vẫn còn nguyên

### Requirement: Threaded comments XLSX round trip

Hệ thống SHALL nhập và xuất bình luận theo luồng XLSX (`threadedComments`, `persons`) giữ nguyên văn bản tiếng Việt có dấu mà không làm đổi giá trị hay công thức ô.

#### Scenario: Round trip preserves Vietnamese text
- GIVEN B2 có bình luận `"Cần xác nhận số liệu quý I"` do tác giả `"Nguyễn Văn A"`
- WHEN lưu XLSX rồi mở lại
- THEN bình luận, tác giả, thời gian và trạng thái giải quyết giữ nguyên
