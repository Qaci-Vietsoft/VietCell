## ADDED Requirements

### Requirement: Grid selects, moves and resizes floating objects with keyboard and mouse

Lưới tính SHALL cho phép chọn đối tượng nổi bằng click hoặc `Tab`, di chuyển bằng kéo chuột hoặc phím mũi tên và đổi kích thước bằng tay nắm hoặc `Shift+mũi tên`; mỗi thao tác SHALL ghi qua `object.update`.

#### Scenario: Dragging an image updates its anchor
- GIVEN ảnh `img1` neo tại B2 hiển thị trên lưới
- WHEN người dùng kéo ảnh sang vùng ô E5 và thả chuột
- THEN ảnh neo tại E5 qua `object.update` và undo đưa ảnh về B2 trong một bước

#### Scenario: Keyboard nudge moves the selected object
- GIVEN ảnh `img1` đang được chọn bằng `Tab`
- WHEN người dùng nhấn phím mũi tên phải
- THEN ảnh dịch sang phải một bước nhỏ cố định và không đổi ô đang chọn

#### Scenario: Selected object announces its alt text
- GIVEN hình `shape1` có alt text `"Mũi tên chỉ doanh thu"`
- WHEN hình được chọn
- THEN công nghệ hỗ trợ đọc `"Mũi tên chỉ doanh thu"` kèm vai trò đối tượng bằng tiếng Việt

### Requirement: Grid prompts for missing alternative text

Khi chèn đối tượng không có alt text, giao diện SHALL nhắc nhập alt text bằng tiếng Việt và cho phép bỏ qua, đồng thời đánh dấu đối tượng là thiếu alt text.

#### Scenario: Skip alt text
- GIVEN người dùng vừa chèn một ảnh
- WHEN hộp nhắc alt text xuất hiện và người dùng bấm `"Bỏ qua"`
- THEN ảnh vẫn được chèn và được đánh dấu thiếu alt text để kiểm tra trợ năng nhận diện sau này

#### Scenario: Provide alt text
- GIVEN hộp nhắc alt text đang mở
- WHEN người dùng nhập `"Logo công ty"` và xác nhận
- THEN đối tượng lưu alt text `"Logo công ty"` và không còn bị đánh dấu thiếu
