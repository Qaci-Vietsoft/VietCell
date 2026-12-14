# Design

## Context

Xem proposal.md. WBS v3.0 là kế hoạch nhóm việc 2.1–2.14; JSON CEL trong repo là bằng
chứng triển khai chi tiết. Hai nguồn có cùng 48 mã/đợt nhưng trạng thái nhóm đang lệch.
V1.3 mục 15 cho phép app M1 triển khai quy trình từng bước để không làm chậm bàn giao.

## Goals / Non-Goals

Chuẩn hóa nguồn, ghi trạng thái thật và tự động chạy các kiểm tra có sẵn. Không xây PM
platform, không đổi hành vi bảng tính, không tự xác nhận G1/G3/G4 hay dịch toàn bộ spec cũ.

## Decisions

- KB được chép nguyên và có SHA-256 từng file. Snapshot chỉ lấy VietCell từ gói OneDrive;
  file Excel/DOCX gốc không đổi. `source-snapshot.json` lưu locator và hash kiểm chứng.
- CSV UTF-8 dùng để trao đổi với bộ biểu mẫu chung; JSON release giữ trạng thái gate,
  người duyệt, thời điểm và bằng chứng. Cột trống nghĩa là chưa có bằng chứng.
- `check.py` dùng Python chuẩn, kiểm nhất quán và từ chối đường dẫn thoát repo. Kiểm
  cấu trúc và kiểm cho phép phát hành là hai chế độ; cấu trúc đúng không chứng minh DoD.
- PR template và AGENTS yêu cầu review thật. Credential hiện chỉ có push, không admin;
  không tạo CODEOWNERS giả hay xem nhãn là approval. PR bootstrap giữ nháp chờ người duyệt.
- CI hiện tại thêm validate OpenSpec bản pin và hồi quy đêm. Assurance chạy macOS và
  đo coverage workspace riêng; mọi lỗi giữ đỏ, không skip/continue-on-error để có bằng chứng.
  Các kết quả đó không thay kiểm cài mới, ký số hay 3 người dùng thử.
- Coverage full workspace dùng `cargo-llvm-cov` 0.9.1 với ngưỡng 70%; không loại crate để
  tăng tỷ lệ. Khi chưa chạy xong, DoD coverage giữ pending. Giới hạn phạm vi code mới/upstream
  cần Tech Lead xác nhận; phép đo full workspace là kiểm bảo thủ trong giai đoạn này.

## Risks / Trade-offs

- Mốc app chỉ là gợi ý → PM chốt phạm vi/mốc và công bố reviewer trước cam kết.
- Chưa có SDK SSO/manifest/chứng thư → ghi chủ việc và thời hạn bàn giao; không đoán API.
- macOS renderer có thể khác baseline → giữ failure/log, báo bug; không nới snapshot để xanh.
- CI trong nhánh chưa bảo vệ được chính nó → admin bật required checks và independent review.

## Migration Plan

Tạo hồ sơ legacy đang chờ nghiệm thu, không backdate. Chỉ công việc mới dùng change nhỏ
theo G1. Tách release candidate trước G2; tiếp tục MVP theo thứ tự người dùng đã chốt.
Rollback tooling bằng revert commit/PR; không thay dữ liệu hoặc binary của người dùng.
