# Báo cáo kiểm thử độc lập

## Đầu vào và tính độc lập

- Change: `add-grid-pointer-controls`.
- Proposal/delta được chỉ định duyệt G1: commit `ae0261e`.
- Ngày thực hiện: 2026-12-14. G1 được agent điều phối chuyển tiếp từ câu trả lời người dùng
  “xong rồi, làm nhanh luôn cả Checkbox, Dropdown Smart chips, Function”. Báo cáo này chỉ kiểm
  phạm vi pointer trong proposal/delta; không suy ra G1 cho các tính năng được yêu cầu thêm.
- QA chỉ đọc proposal, delta, public test harness và chữ ký API công khai cần cho fixture,
  cùng API thư viện egui_kittest/AccessKit. Không đọc design, tasks hoặc logic grid/shell.
- Fixture khởi tạo Session thật bằng command registry; tọa độ lấy từ node `Cell` có nhãn
  tiếng Việt `Ô <địa chỉ>`. Thao tác dùng `Event::PointerMoved`, `Event::PointerButton`,
  Escape và Ctrl+Z. Không gọi API hành vi dành riêng cho test.

## RED trước triển khai

- Revision sản phẩm trước triển khai: `7f93fc5411e8d6fbe2fda1327544fba5c859d3cf`.
- Lệnh: `cargo test -p vietcell-ui --test pointer_demo -- --nocapture`.
- Môi trường: Windows; `CARGO_TARGET_DIR=C:\Users\VUHUY\Desktop\vietcell-app\target`,
  `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`,
  `CARGO_BUILD_JOBS=2`.
- Kết quả: biên dịch thành công; 7 scenario tests chạy; **1 passed, 6 failed**; exit 101.
- Evidence nguyên văn: [qa-pointer-red.txt](evidence/qa-pointer-red.txt).

| Kịch bản từ delta | Kết quả RED | Quan sát |
| --- | --- | --- |
| Kéo mép cột, preview, thả và một undo | Failed | Con trỏ `Default` thay vì `ResizeHorizontal` |
| Kéo mép hàng rồi hủy lần hai | Failed | Con trỏ `Default` thay vì `ResizeVertical` |
| Fill relative/absolute/mixed references, tính lại và undo | Failed | B3 vẫn `Blank` |
| Fill một hàng nhiều cột, format, ghi đè và undo | Failed | B3 vẫn là giá trị cũ `31` |
| Preview rồi Escape giữ workbook/history | Passed | Nội dung và số bước undo không đổi; riêng kết quả này chưa chứng minh có preview |
| Nhấp đúp tới cuối dữ liệu liên tục liền kề | Failed | B3 vẫn `Blank` |
| Giữ pointer đáy viewport để tự cuộn | Failed | Sau 90 frames vẫn chỉ thấy tới hàng 18 |

## Phạm vi còn mở và trạng thái chấp nhận

- Chưa chạy xác minh bản triển khai; chưa có GREEN hoặc G2/G3/G4.
- Chưa có bằng chứng kiểm thử UI ở giới hạn cuối bảng tính và thông báo tiếng Việt khi yêu cầu
  vượt giới hạn engine. Không giả lập hoặc giảm giới hạn để tạo kết quả đẹp.
- Spec chưa chỉ rõ ưu tiên cột trái/phải khi nhấp đúp có hai cột liền kề khác độ dài;
  scenario hiện kiểm đúng ví dụ được duyệt: A2:A20 liên tục, A21 trống, B21 giữ nguyên.
- Kiểm tra hiển thị đường preview và hình vuông handle cần bằng chứng trực quan bổ sung.
- Human review của evidence, human PR approval và CI head hiện tại còn pending. RED là
  bằng chứng thiếu hành vi trước triển khai, không phải nghiệm thu sản phẩm.
