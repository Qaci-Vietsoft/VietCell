## ADDED Requirements

### Requirement: Grid renders AutoFilter header buttons and Vietnamese filter popup

Lưới SHALL vẽ nút mũi tên lọc trên từng ô hàng tiêu đề của vùng AutoFilter (đổi biểu tượng khi cột đang có tiêu chí lọc) và mở hộp thoại/popup chọn lọc bằng tiếng Việt liệt kê các giá trị duy nhất theo thứ tự chữ cái tiếng Việt, mục `(Trống)`, tìm kiếm tức thì và lọc tùy chỉnh.

#### Scenario: Clicking filter arrow opens Vietnamese checklist and applies filter
- GIVEN vùng A1:B4 đã bật `data.filter` với cột A chứa `"An"`, `"Ánh"`, và một ô trống
- WHEN người dùng nhấn nút mũi tên tại ô A1, bỏ chọn `"An"` và nhấn Áp dụng
- THEN popup hiển thị `(Trống)` và danh sách giá trị theo chuẩn tiếng Việt, gọi `data.filterBy` và hàng chứa `"An"` bị ẩn trên lưới

### Requirement: Grid renders outline margin bars, level buttons and Data ribbon controls in Vietnamese

Lưới SHALL vẽ thanh lề phân cấp (gutter) cho hàng và cột có nhóm outline, hiển thị nút tầng `1..8` và nút `-`/`+` ở dòng/cột tóm tắt để gọi `data.showLevels`, `data.hideDetail`, `data.showDetail`. Ribbon Data SHALL cung cấp các nút Lọc, Xóa lọc, Lọc lại, Lọc nâng cao, Nhóm, Hủy nhóm, Tổng phụ và Cài đặt phân cấp bằng tiếng Việt.

#### Scenario: Clicking collapse button in outline gutter hides detail rows
- GIVEN hàng 2:4 được nhóm và hàng 5 là dòng tổng phụ có nút `-` trên thanh lề
- WHEN người dùng click nút `-` tại hàng 5
- THEN lưới gọi `data.hideDetail`, hàng 2:4 ẩn đi và nút chuyển thành `+` với nhãn AccessKit tiếng Việt

#### Scenario: Outline level button switches visible hierarchy depth
- GIVEN thanh lề outline đang hiển thị các nút cấp `1` và `2`
- WHEN người dùng click nút cấp `1`
- THEN lưới gọi `data.showLevels` với `rows = 1` và chỉ giữ hiển thị các dòng tóm tắt cấp cao nhất
