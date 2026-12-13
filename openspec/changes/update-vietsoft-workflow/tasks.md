# Tasks

## 1. Thiết lập và nguồn

- [x] 1.1 Lưu KB nguyên bản và snapshot WBS riêng VietCell trong docs/quy-trinh và
  docs/process/source-snapshot.json; kiểm SHA-256 và 48 mã/đợt khớp JSON repo.
- [x] 1.2 Cập nhật AGENTS.md, config OpenSpec và README theo v1.3; xác minh có rollout M1,
  review thật trước merge và không tự archive legacy thiếu nghiệm thu.
- [x] 1.3 Pin OpenSpec 2.3.0 trong package.json/lock; npm ci và validate toàn repo đạt.

## 2. Theo dõi và kiểm tra

- [ ] 2.1 Tạo sáu bảng CSV và release.json trong docs/process, mapping WBS 2.1–2.14,
  không ghi đè Excel gốc; kiểm trạng thái CSV khớp JSON hiện hành.
- [ ] 2.2 Viết tools/process/check.py; agent độc lập kiểm các ca lỗi/từ chối release trong
  tests/scenario/process; ghi log và test-report.md với trạng thái provisional trước duyệt người.
- [ ] 2.3 Tạo docs/process/m1-readiness.md và PR template; đối chiếu mốc G2/G3/G4,
  các điều kiện còn chờ và thiếu quyền admin; human reviewer xác nhận nội dung.

## 3. CI và tích hợp

- [ ] 3.1 Thêm validate spec/spec-book/matrix, check hồ sơ và hồi quy đêm vào CI hiện có;
  actionlint pin và toàn bộ Python CI policy tests đạt, không giảm mười gate Cargo.
- [ ] 3.2 Thêm assurance macOS/full-workspace coverage ≥70%, upload log/report; chạy hosted
  trên đúng nhánh để có kết quả thật, mọi failure giữ nguyên và ghi blocker còn thiếu.
- [ ] 3.3 Chạy kiểm tích hợp, cập nhật Daily/test/release tracking, commit/push các checkpoint
  và mở PR nháp. CI kỹ thuật và QA provisional có bằng chứng đúng commit.

## Workflow follow-up

- Người được PM phân công duyệt hồ sơ/QA/PR; admin cấu hình required review/checks.
- Chỉ merge khi các cổng acceptance đã đạt; sau merge mới archive bằng commit riêng.
- G2/G3/G4, SSO/ký số, người dùng thử và nghiệm thu sản phẩm giữ pending đến khi có bằng chứng thật.
