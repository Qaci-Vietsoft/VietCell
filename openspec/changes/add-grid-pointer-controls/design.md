# Design

## Context

Engine đã có row.format/column.format và home.fillDown, có undo và điều chỉnh công thức.
Grid hiện chỉ xử lý click, chưa có hit target ở mép header hoặc góc vùng chọn.

## Decisions

Thêm trạng thái gesture riêng cho resize/fill trong grid. Grid chỉ trả action; Shell thực thi
lệnh đã đăng ký, không sửa model trực tiếp. Resize hiển thị đường preview, khi thả mới commit.
Fill nguồn là một hàng; dùng range đích và home.fillDown để ghi đè đúng và giữ định dạng.
Đích chưa commit không đổi selection/model; Escape xóa gesture. Dùng LineIndex hiện có để
hit-test có cuộn và hàng/cột ẩn. Nhấp đúp tìm vùng liền kề với giới hạn engine, không quét 1M ô.

Đọc code/test GridCraft ở revision đã pin trước cài đặt, giữ source hash/attribution cho phần dùng.
Không chép ứng dụng hay nhận diện thương hiệu GridCraft.

## Validation

Agent độc lập viết test pointer từ delta sau G1, không đọc design/tasks; ghi RED rồi kiểm build.
Kiểm resize/fill/undo/cancel và công thức thật qua UI; chạy full gate, build exe, giữ PR nháp
đến khi đủ QA/review người. Tạo gói demo có hash và giữ bản cũ để có thể quay lại.
