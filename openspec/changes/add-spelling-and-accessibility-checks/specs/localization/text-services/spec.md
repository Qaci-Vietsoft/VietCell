## ADDED Requirements

### Requirement: Spelling check inspects text cells without mutating formulas
Lệnh `review.spelling` SHALL quét các ô văn bản trong phạm vi chọn (bỏ qua ô công thức), trả về danh sách từ sai kèm địa chỉ ô và gợi ý; nếu từ điển ngôn ngữ không khả dụng, lệnh SHALL báo lỗi tiếng Việt rõ ràng.

#### Scenario: Spelling detects misspelled words and returns suggestions
- GIVEN ô B2 chứa `"helo world"` và ô B3 chứa công thức `="helo"`
- WHEN người dùng chạy `review.spelling` trên vùng B2:B3
- THEN kết quả báo lỗi chính tả ở B2 cho từ `"helo"` kèm gợi ý hợp lệ và bỏ qua ô công thức B3

#### Scenario: Unavailable dictionary is reported honestly in Vietnamese
- GIVEN môi trường không có tệp từ điển khả dụng cho ngôn ngữ kiểm tra
- WHEN người dùng chạy `review.spelling`
- THEN lệnh trả lỗi tiếng Việt nêu rõ chưa có từ điển khả dụng và không báo sai là hoàn tất

### Requirement: User dictionary and spelling replacement operate via commands
`review.addToDictionary` SHALL thêm từ vào từ điển người dùng; `review.changeSpelling` SHALL thay thế từ trong một ô hoặc toàn trang tính bằng giá trị chọn và hoàn tác được một bước, giữ nguyên chuẩn hoá NFC.

#### Scenario: Add word to user dictionary suppresses repeat warning
- GIVEN từ `"VietCell"` bị đánh dấu sai chính tả ở ô C2
- WHEN người dùng chạy `review.addToDictionary` với `"VietCell"` rồi chạy lại `review.spelling`
- THEN `"VietCell"` không còn bị báo lỗi chính tả

#### Scenario: Change spelling updates cell text and undoes in one step
- GIVEN ô B2 chứa `"Xin chao"` và ô D2 chứa `"Xin chao"`
- WHEN người dùng chạy `review.changeSpelling` đổi `"chao"` thành `"chào"` tại B2 với `all: true`
- THEN cả B2 và D2 thành `"Xin chào"` và Ctrl+Z một lần khôi phục cả hai về `"Xin chao"`
