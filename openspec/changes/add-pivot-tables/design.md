# Design

## Context

`analysis/pivot-tables` đã đặc tả bộ nhớ đệm nguồn, bốn khu vực, hàm tổng hợp, nhóm, trường tính toán và drill-down nhưng chưa có lệnh/giao diện người dùng đầy đủ. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`, MIT) có cài đặt pivot tham chiếu; đường dẫn tệp cụ thể sẽ được xác minh và ghi vào `sources.json` khi tái sử dụng.

## Decisions

- **Lệnh trước, giao diện sau**: đột biến qua `pivot.*` trong `crates/engine/src/cmd/`; UI chỉ trả `Action`.
- **Tổng hợp trên cache**: `pivot.refresh` đọc lại nguồn một lần và dựng lại kết quả; không tự cập nhật khi ô nguồn đổi.
- **Không ghi đè ô ngoài vùng pivot**: nếu vùng xuất đè lên dữ liệu khác, lệnh bị từ chối.
- **Gợi ý theo luật**: `pivot.recommend` dùng luật đơn giản (cột văn bản ít giá trị khác nhau → Rows; cột số → Values bằng Sum), có thứ tự ổn định, không dùng AI.
- **PivotChart** tái dùng `model/chart-definition` với nguồn là vùng kết quả pivot.
- **Truy cập**: ngăn Pivot Fields thao tác được hoàn toàn bằng bàn phím; mọi nhãn qua `t!(cat, ...)`.

## Risks / Trade-offs

- Nguồn lớn: áp dụng giới hạn số hàng/mục đã quy định và báo lỗi tiếng Việt khi vượt.
- Khác biệt XLSX giữa ứng dụng: chỉ cam kết round trip trong VietCell; cấu trúc không hỗ trợ bị từ chối rõ ràng.
