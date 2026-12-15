## ADDED Requirements

### Requirement: Workbook statistics command reports sheet and workbook counts
`review.workbookStatistics` SHALL trả về thống kê chỉ đọc cho trang tính hiện tại (tên, ô cuối vùng dùng, số ô có dữ liệu, bảng, công thức, biểu đồ, ghi chú) và toàn sổ làm việc (số trang tính, tổng ô, bảng, biểu đồ, tên định nghĩa).

#### Scenario: Statistics reflect current sheet and workbook totals
- GIVEN sổ làm việc có 2 trang tính, trang tính đang mở tên `"Doanh thu"` chứa 10 ô dữ liệu, 3 công thức và 1 bảng
- WHEN người dùng hoặc tác nhân tự động chạy `review.workbookStatistics`
- THEN kết quả trả về đúng tên `"Doanh thu"`, `cellsWithData: 10`, `formulas: 3`, `tables: 1` và `sheets: 2` mà không thêm bước undo

#### Scenario: Empty workbook reports zero counts safely
- GIVEN sổ làm việc mới chỉ có một trang tính trống
- WHEN người dùng chạy `review.workbookStatistics`
- THEN trường `endOfSheet` là rỗng, các bộ đếm dữ liệu bằng 0 và lệnh không báo lỗi
