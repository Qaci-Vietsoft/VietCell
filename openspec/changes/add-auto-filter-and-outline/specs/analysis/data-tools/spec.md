## ADDED Requirements

### Requirement: AutoFilter toggles on a region and filters rows while preserving hand-hidden lines

`data.filter`, `data.filterBy`, `data.clearFilter` và `data.reapply` SHALL bật/tắt AutoFilter, áp dụng tiêu chí (danh sách giá trị, trống, so sánh/chuỗi đại diện, Top N/%, trên/dưới trung bình, màu sắc, ngày tháng), xóa hoặc chạy lại bộ lọc. Lọc chỉ ẩn bằng `Hidden::ByFilter`, không sửa giá trị ô, giữ nguyên hàng tự ẩn (`Hidden::ByHand`) và hoàn tác một bước.

#### Scenario: Filter Vietnamese values and preserve hand-hidden rows
- GIVEN bảng A1:B5 có tiêu đề ở hàng 1, hàng 2 chứa `"Hà Nội"`, hàng 3 chứa `"Huế"` đang tự ẩn bằng `Hidden::ByHand`, hàng 4 chứa `"Hà Nam"`, hàng 5 chứa `"Đà Nẵng"`
- WHEN người dùng bật `data.filter` trên A1:B5, lọc cột A chỉ giữ `"Hà Nội"` và `"Hà Nam"`, rồi chạy `data.clearFilter`
- THEN sau khi lọc chỉ hàng 2 và 4 hiện; sau `data.clearFilter` hàng 5 hiện lại còn hàng 3 vẫn giữ ẩn do tay ẩn

#### Scenario: Diacritic-sensitive Vietnamese filtering distinguishes tones
- GIVEN cột A có `"ma"` và `"má"` dưới tiêu đề `"Từ"`
- WHEN người dùng lọc theo `"má"`
- THEN chỉ hàng chứa `"má"` hiển thị và hàng chứa `"ma"` bị ẩn

#### Scenario: Filter overlapping part of a table is rejected in Vietnamese
- GIVEN vùng A1:C5 đã là một bảng
- WHEN người dùng chạy `data.filter` trên B2:D5 cắt ngang một phần bảng
- THEN lệnh bị từ chối với lỗi tiếng Việt `"Vùng lọc không thể cắt ngang một phần bảng; hãy lọc trong bảng."`

### Requirement: Advanced Filter filters in place or copies matching rows by criteria range

`data.advancedFilter` SHALL lọc vùng danh sách dựa trên vùng điều kiện (`criteria`) theo chế độ tại chỗ (`inPlace`) hoặc sao chép sang vùng đích (`copyTo`), có tùy chọn `unique` loại bỏ dòng trùng lặp. Dữ liệu nguồn không hợp lệ hoặc vùng đích đè lên vùng nguồn MUST bị từ chối bằng tiếng Việt, và thao tác hoàn tác một bước.

#### Scenario: Advanced Filter copies unique matching rows to destination
- GIVEN danh sách A1:B5 và vùng điều kiện D1:D2 yêu cầu giá trị cột B lớn hơn 100
- WHEN chạy `data.advancedFilter` ở chế độ sao chép tới F1 với `unique = true`
- THEN vùng từ F1 nhận tiêu đề và các dòng duy nhất thỏa điều kiện, không lặp dòng trùng và hoàn tác được một bước

#### Scenario: Advanced Filter with invalid destination overlap is rejected in Vietnamese
- GIVEN vùng danh sách A1:C5
- WHEN chạy `data.advancedFilter` sao chép kết quả đè vào B2
- THEN lệnh bị từ chối với lỗi tiếng Việt nêu vùng đích không được chồng lên vùng nguồn

### Requirement: Subtotal inserts aggregate rows and nested outline groups in one undo step

`data.subtotal` SHALL chèn dòng tổng phụ dùng `=SUBTOTAL(...)` tại mỗi điểm đổi giá trị của cột `groupBy` kèm dòng tổng cộng ở cuối, dùng nhãn tiếng Việt và tạo các nhóm outline lồng nhau trong một bước hoàn tác. Dữ liệu chưa sắp xếp theo cột nhóm MUST phát cảnh báo tiếng Việt.

#### Scenario: Subtotal creates Vietnamese aggregate rows and outline levels
- GIVEN A1:B5 đã sắp xếp theo cột A (`"Bắc"`, `"Bắc"`, `"Nam"`, `"Nam"`) với cột B chứa số
- WHEN chạy `data.subtotal` theo cột A tính tổng cột B
- THEN mỗi nhóm có dòng tổng phụ `"Bắc Tổng"`/`"Nam Tổng"` dùng `=SUBTOTAL(9,...)`, cuối bảng có `"Tổng cộng"`, outline có 2 tầng nhóm và Ctrl+Z khôi phục toàn bộ một lần

#### Scenario: Subtotal warns when grouping column is unsorted
- GIVEN cột A có thứ tự `"Bắc"`, `"Nam"`, `"Bắc"` chưa sắp xếp
- WHEN chạy `data.subtotal` theo cột A
- THEN lệnh hoàn tất kèm cảnh báo tiếng Việt cho biết các nhóm bị lặp do dữ liệu chưa sắp xếp
