## ADDED Requirements

### Requirement: Grid draws trace arrows and formula view

Lưới SHALL vẽ mũi tên truy vết (đạt chuẩn tương phản và nhãn tiếng Việt cho đầu đọc màn hình), xóa bằng `formulas.removeArrows`, và SHALL hiển thị chuỗi công thức theo locale đang chọn khi `formulas.showFormulas` bật.

#### Scenario: Arrows drawn and cleared
- GIVEN C1 chứa `=A1+B1` và người dùng chọn "Truy vết ô tiền lệ"
- WHEN lưới vẽ lại
- THEN có mũi tên từ A1 và B1 đến C1 và "Xóa mũi tên" (`formulas.removeArrows`) loại bỏ chúng

#### Scenario: Arrow for off-screen precedent
- GIVEN tiền lệ nằm ngoài vùng nhìn thấy
- WHEN lưới vẽ lại
- THEN mũi tên kéo đến mép vùng nhìn và không gây lỗi cuộn

#### Scenario: Arrows not persisted
- GIVEN đang có mũi tên truy vết
- WHEN lưu rồi mở lại tệp
- THEN không có mũi tên nào được lưu vào tệp
