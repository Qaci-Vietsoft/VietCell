# Design

## Context

`analysis/what-if` và `analysis/data-tools` đã đặc tả hành vi Goal Seek, Data Table, Scenario, bộ tối ưu và Consolidate nhưng chưa có lệnh/giao diện người dùng đầy đủ. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`, MIT) có cài đặt tham chiếu; đường dẫn tệp cụ thể sẽ được xác minh và ghi vào `sources.json` khi tái sử dụng.

## Decisions

- **Lệnh trước, giao diện sau**: đột biến qua `whatif.*`, `solver.run`, `analysis.describe`, `data.consolidate`, `data.relationship` trong `crates/engine/src/cmd/`.
- **Tính lại bằng engine hiện có**: Goal Seek/Solver thay đổi ô đầu vào rồi gọi tính lại; kết thúc luôn là một bước undo duy nhất, kể cả khi thất bại (khôi phục giá trị gốc).
- **Giới hạn bắt buộc**: số vòng lặp, thời gian và kích thước bảng đều bị chặn; vượt giới hạn trả lỗi tiếng Việt, không treo giao diện.
- **Báo cáo trung thực**: kết quả nêu phương pháp, số vòng và lý do dừng (hội tụ, vô nghiệm, hết giới hạn).
- **Quan hệ khoá mức cơ bản**: chỉ khoá một cột một-nhiều giữa hai Table, phục vụ tra cứu; không dựng mô hình dữ liệu.
- **Truy cập**: hộp thoại thao tác hoàn toàn bằng bàn phím; mọi nhãn qua `t!(cat, ...)`.

## Risks / Trade-offs

- Goal Seek có thể không hội tụ: trả trạng thái `không hội tụ` thay vì giá trị sai.
- Solver chậm với bài toán lớn: giới hạn thời gian và cho phép huỷ.
