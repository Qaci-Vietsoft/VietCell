# Design

## Context

VietCell đã có đặc tả `model/chart-definition`, `render/chart-layout`, `render/sparklines` và lớp lệnh `Session::execute`. Chưa có lệnh người dùng để tạo biểu đồ/sparkline từ vùng đang chọn. GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`, MIT) có phần mô hình và dựng biểu đồ/sparkline có thể tham chiếu; đường dẫn tệp cụ thể sẽ được xác minh và ghi vào `sources.json` khi tái sử dụng.

## Decisions

- **Lệnh trước, giao diện sau**: mọi đột biến đi qua `chart.*` và `sparkline.*` trong `crates/engine/src/cmd/`; UI chỉ trả `Action` về `Shell`.
- **Suy luận chuỗi dữ liệu**: hàng/cột đầu chứa chữ được coi là nhãn; còn lại là chuỗi số. Có thể ghi đè bằng tham số rõ ràng.
- **Biểu đồ tham chiếu vùng, không sao chép giá trị**: biểu đồ cập nhật khi ô nguồn đổi (theo `dependency-recalculation`).
- **Sparkline nằm trong ô, không chiếm ô**: giữ nguyên quy tắc của `render/sparklines`.
- **Bản địa hoá và truy cập**: mọi nhãn qua `t!(cat, ...)`; biểu đồ có văn bản thay thế (alt text) và không dựa vào màu duy nhất.
- **Ghi nhận nguồn**: cập nhật `third_party/gridcraft/sources.json` và `ATTRIBUTION.md` kèm revision và SHA-256 từng tệp.

## Risks / Trade-offs

- Số điểm dữ liệu lớn làm chậm dựng biểu đồ: áp dụng giới hạn số chuỗi/điểm đã quy định và báo lỗi tiếng Việt khi vượt.
- Khác biệt XLSX giữa các ứng dụng: chỉ cam kết round trip của VietCell; kiểu không hỗ trợ bị từ chối rõ ràng.
