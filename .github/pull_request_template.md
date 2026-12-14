## Spec và phạm vi

- Change / proposal / delta:
- App, mã CEL và mã nhóm WBS:
- G1: người duyệt, revision và link approval (tooling không đổi hành vi: nêu rõ lý do):
- Phạm vi làm / không làm / giới hạn còn lại:

## Kiểm chứng

- Commit/build đã kiểm, OS và lệnh:
- Báo cáo agent kiểm thử độc lập và bằng chứng từng scenario:
- Người duyệt chéo báo cáo, kết quả kiểm lại:
- Coverage / hồi quy / lỗi Chặn-Cao còn mở:
- CI đúng head:

## Điều kiện merge

- [ ] G1 hợp lệ, tasks hoàn tất, verify hết CRITICAL
- [ ] QA độc lập có bằng chứng và đã được người duyệt chéo chấp nhận
- [ ] Không còn lỗi Chặn/Cao; PR được người khác tác giả duyệt trên revision hiện tại
- [ ] Mọi CI bắt buộc đạt; Daily/Tracking/Kiểm thử/Lỗi đã cập nhật

Sau merge archive bằng commit riêng. Thiếu bằng chứng thì giữ nháp; không đánh dấu
checkbox bằng suy đoán. Gói preview/CI xanh không phải xác nhận phát hành G2/G3/G4.
