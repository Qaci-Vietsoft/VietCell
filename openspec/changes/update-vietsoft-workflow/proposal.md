# Proposal

## Why

VietCell đã có test và CI nhưng chưa có đủ bằng chứng duyệt G1, QA độc lập, archive và
nghiệm thu phát hành theo ECO-QT-01 v1.3. Người dùng yêu cầu đưa quy trình vào repo và
tự động hóa các phần kiểm được; lịch sử chưa có bằng chứng phải giữ trạng thái chờ.

App: VietCell. VS-FEAT-01/CEL: không thêm tính năng sản phẩm; áp dụng quy trình cho các
dòng MVP hiện có. Nhóm WBS nội bộ: PROC-01 (chờ PM ánh xạ WBS chung). PIC: HuyNV99 /
vuhuyng04. Người duyệt G1 và duyệt chéo: chưa được chỉ định.

## What Changes

- Lưu nguyên gói KB được cung cấp, kèm manifest SHA-256 nguồn.
- Cập nhật hướng dẫn agent/config; pin OpenSpec 2.3.0 đã kiểm trên máy.
- Thêm sổ WBS, Daily, Tracking change/release, Kiểm thử, Lỗi và Tổng quan có thể tái tạo.
- Kiểm tra cấu trúc hồ sơ, nguồn KB và trạng thái; yêu cầu người duyệt GitHub trước merge.
- CI kiểm spec, bản spec tổng hợp, hồi quy đêm, macOS và coverage thực đo; không biến
  số test pass thành bằng chứng coverage hay nghiệm thu.
- Chuẩn bị hồ sơ nghiệm thu cho hai change đã xong checklist; giữ nguyên trạng thái chờ
  cho đến khi kiểm độc lập và người được phân công duyệt.

## Capabilities

### New Capabilities

Không có. Đây là tooling/tài liệu/quản trị repo, không đổi hành vi bảng tính.

### Modified Capabilities

Không có; `.openspec.yaml` khai `skip_specs: true` đúng trường hợp tooling/docs.

## Impact

Ảnh hưởng `AGENTS.md`, `openspec/config.yaml`, `docs/process/`, `docs/quy-trinh/`,
`tools/process/`, `.github/` và các test công cụ. Không sửa code sản phẩm hoặc test
scenario của tính năng hiện có. Lệ thuộc người duyệt/PM/admin và chủ nền tảng để hoàn tất
  G1, bảo vệ nhánh, ký số, SSO, 3 người dùng thử và G2/G3/G4.

## Out of scope

Không tự ghi người duyệt, không duyệt thay người khác; không archive khi thiếu nghiệm thu.
Không tự phát hành lên market, ký số bằng danh tính không được cấp, hay giả lập macOS.
Không dịch hàng loạt spec cũ hoặc gộp các tính năng MVP chưa hoàn tất.

## Điều chỉnh theo gói OneDrive và deadline

Nguồn mới có WBS v3.0 và tài liệu quy trình đầy đủ. VietCell được gợi ý vào M1 18/12,
chờ PM chốt. Mục 15 của v1.3 cho app M1 chỉ làm bước 0 và dùng quy trình cho việc mới;
không chuyển cả backlog cũ qua thủ tục mới trước M1. Nhóm WBS thật là 2.1–2.14.
Không xây một hệ thống quản lý dự án mới trong đợt này: bộ theo dõi dùng CSV/JSON trong
repo, PR template và kiểm tra tính nhất quán. Cổng duyệt người dùng GitHub review và
bảo vệ nhánh do admin cấu hình; thiếu quyền admin được ghi là phụ thuộc đang chờ.

## Tiêu chí kiểm tooling độc lập

Các phép kiểm trước G1 là kiểm công cụ tạm thời, không phải nghiệm thu change sản phẩm.
Agent kiểm thử chỉ đọc proposal này và các spec; không đọc design/tasks/lịch sử triển khai.
Input quan sát được: `docs/reference/cel-demo-scope.json` (`features`: id/release/status),
`docs/quy-trinh/SOURCE.json` (`files`: path tương đối KB/sha256), `docs/process/` gồm sáu
CSV, `source-snapshot.json`, `release.json` và `m1-readiness.md`. Fixture tối thiểu không
cần design/tasks. `features` output gồm total, phases (MVP/Beta/GA), mvp (done/partial/planned).

1. `python tools/process/check.py --root PATH --json` xuất JSON gồm `ok`, `errors`,
   `pending`, `release_ready`, `features`. Trả 0 nếu cấu trúc hồ sơ đúng, kể cả còn chờ
   nghiệm thu. Trả khác 0 nếu thiếu bảng theo dõi, nguồn KB sai hash, mã CEL/đợt lệch
   snapshot, hoặc feature CSV lỗi thời so với JSON WBS trong repo.
2. `python tools/process/check.py --root PATH --release --json` phải trả khác 0 khi
   bất kỳ DoD/G1/G2/G3/G4 nào chưa đạt; không biến `pending` thành thành công. Một gate
   `accepted` phải có reviewer, thời điểm và evidence là file tồn tại trong repo hoặc
   URL HTTPS. Trạng thái chưa biết vẫn là pending; công cụ chỉ kiểm hồ sơ, người duyệt
   và admin xác thực phê duyệt thật trước khi merge/phát hành.
3. Đường dẫn bằng chứng hoặc manifest thoát thư mục repo, thiếu file, sai hash hoặc
   JSON/CSV hỏng đều bị từ chối; công cụ không ghi vào file nguồn ở Downloads.
4. CSV WBS có 48 dòng CEL, giữ 37 MVP/8 Beta/3 GA và trạng thái đúng JSON hiện hành.
   Sáu bảng WBS/Daily/Tracking change/Tracking release/Kiểm thử/Lỗi có tiêu đề tiếng Việt;
   trường duyệt chưa có để trống. Hai change hoàn tất checklist vẫn `pending-acceptance`.
5. Readiness phải ghi ba ngày riêng G2 16/12, G3 17/12, G4 18/12; mốc VietCell còn chờ
   PM. WBS xếp test 17/12 và đóng gói 18/12 là xung đột cần chỉnh trước G2; không tự sửa
   Excel gốc hay giảm 37 dòng MVP. Báo cáo độc lập ghi commit, OS, lệnh/mã thoát và log.
