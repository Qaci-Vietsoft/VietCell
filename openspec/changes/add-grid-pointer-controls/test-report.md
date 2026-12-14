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

## RED bổ sung tại giới hạn thật

- Bổ sung hai scenario sau checkpoint `9276081`, chưa có thay đổi code sản phẩm ở worktree QA.
- Lệnh trên chạy lại cả 9 tests: **1 passed, 8 failed**, exit 101. Evidence nguyên văn:
  [qa-pointer-bounds-red.txt](evidence/qa-pointer-bounds-red.txt).
- `fill_pointer_stops_at_the_last_sheet_row_and_can_undo_the_final_row`: dùng giới hạn công khai
  `MAX_ROW=1_048_576`; điều hướng bàn phím thật để lộ nguồn B1048575, giữ kéo vượt đáy 90 frames.
  Viewport dừng tại hàng cuối thật; RED vì B1048576 vẫn trống sau thả chuột.
- `a_pointer_fill_exceeding_the_real_engine_limit_fails_in_vietnamese_without_mutation`:
  nguồn A2:XFD2, đích tới hàng 30. Cuộn ngang bằng `Event::MouseWheel` thật để lộ góc XFD2.
  Trước khi thử UI, cùng Session/registry công khai xác nhận engine thật từ chối A2:XFD30
  bằng thông báo “Không thực hiện được: Hãy chọn tối đa 100000 ô cho thao tác này”. Không đổi
  giới hạn hoặc dùng nguồn giả. RED của thao tác pointer: chưa có outcome được báo.
  Sau triển khai, test yêu cầu outcome thất bại bằng tiếng Việt, content snapshot và undo giữ nguyên.

## Phạm vi còn mở và trạng thái chấp nhận

- Chưa chạy xác minh bản triển khai; chưa có GREEN hoặc G2/G3/G4.
- Hai scenario giới hạn đã có RED; còn chờ chạy lại với build triển khai để xác minh UI từ chối
  yêu cầu vượt giới hạn và điền được tại hàng cuối.
- Spec chưa chỉ rõ ưu tiên cột trái/phải khi nhấp đúp có hai cột liền kề khác độ dài;
  scenario hiện kiểm đúng ví dụ được duyệt: A2:A20 liên tục, A21 trống, B21 giữ nguyên.
- Kiểm tra hiển thị đường preview và hình vuông handle cần bằng chứng trực quan bổ sung.
- Human review của evidence, human PR approval và CI head hiện tại còn pending. RED là
  bằng chứng thiếu hành vi trước triển khai, không phải nghiệm thu sản phẩm.

## Hiệu chỉnh đầu vào kiểm thử

- Lượt baseline [qa-pointer-input-red.txt](evidence/qa-pointer-input-red.txt) phát hiện hai vấn đề
  ở đầu vào QA, không được quy thành lỗi sản phẩm: `Modifiers::CTRL` không đặt cờ logical
  `command` của Windows, và mặc định egui_kittest là 4 fps nên hai lần release cách nhau 500 ms,
  ngoài ngưỡng nhấp đúp mặc định 300 ms của egui.
- Helper Ctrl+Z đã đổi sang `{ ctrl: true, command: true, ..default() }`, đúng input Windows.
- Scenario nhấp đúp nay đặt timestamp công khai cho từng down/up cách nhau 40 ms, hai lần release
  cách nhau 80 ms; có assertion `pointer.button_double_clicked(Primary)` trước kiểm tra workbook.
- Baseline ở log trên vẫn **1 passed, 8 failed**, nhưng failure nhấp đúp là assertion nhận diện input.
  Checkpoint hiệu chỉnh timestamp chưa chạy lại để nhường shared target cho build triển khai;
  cần xác minh assertion nhận diện input cùng toàn bộ scenario khi nhận build SHA.
- Những RED đầu tiên của nhấp đúp và kết quả undo với modifier cũ chưa đủ để kết luận lỗi sản phẩm;
  các kỳ vọng workbook/undo trong test được giữ nguyên.
