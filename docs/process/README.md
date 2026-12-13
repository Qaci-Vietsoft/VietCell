# Quy trình VietCell

Nguồn: [ECO-QT-01 v1.3 qua KB](../quy-trinh/README.md), được cung cấp cùng gói OneDrive.
`docs/quy-trinh/SOURCE.json` giữ SHA-256 từng file chép nguyên. WBS/biểu mẫu gốc ở Downloads
được giữ nguyên; [snapshot nguồn](source-snapshot.json) lưu đúng các dòng VietCell và hash nguồn.

## Áp dụng trước M1

[Readiness M1](m1-readiness.md) là kế hoạch bàn giao đang chờ PM xác nhận. Mục 15 của v1.3
cho app M1 làm bước 0 và dùng quy trình cho việc mới, thí điểm ở app khác trong 14–18/12;
áp dụng toàn bộ từ 21/12. Không dịch lại toàn bộ spec hoặc tạo lại lịch sử duyệt cũ trước M1.

Với việc mới: chọn dòng CEL và mã WBS 2.1–2.14; tạo change/nhánh cùng tên bắt đầu bằng động
từ; proposal/delta/design/tasks tiếng Việt. Mở PR nháp tài liệu, G1 được người được phân công
duyệt trước code sản phẩm. Agent kiểm thử độc lập viết scenario tests từ spec, agent triển khai
không sửa chúng. Trước merge: CI, QA trên build, người duyệt báo cáo và PR, hết lỗi Chặn/Cao.
Sau merge mới archive bằng commit riêng. Kết quả CLI tự kiểm hồ sơ không thay chữ ký người duyệt.

## Bộ theo dõi

CSV dùng UTF-8 có BOM để nhập Excel/Sheets. PM/PIC chuyển các bảng vào bộ theo dõi chung;
các CSV trong repo hiện là hồ sơ làm việc, chưa phải xác nhận PM đã tiếp nhận.

| Bảng | Nội dung và người cập nhật |
|---|---|
| `wbs.csv` | 48 dòng CEL, phase/status lấy từ JSON WBS repo; PIC cập nhật khi có bằng chứng |
| `daily.csv` | Tên change, bước, số task xong/tổng, vướng mắc; PIC ghi cuối ngày |
| `changes.csv` | Mapping change với WBS; ngày G1/review/merge/archive và người duyệt |
| `releases.csv` | Chín tiêu chí DoD, G1–G4 và bằng chứng; PIC/PM/security/deploy ghi |
| `tests.csv` | Requirement/scenario/test/commit/OS/kết quả/bằng chứng; QA ghi qua PIC |
| `defects.csv` | Lỗi, mức đề nghị, cách tái hiện, change sửa, người xác nhận |

`release.json` là hồ sơ gate máy đọc được; mọi phê duyệt còn thiếu giữ `pending`. Số lỗi
đã ghi bằng 0 không chứng minh không còn lỗi; chỉ người nghiệm thu có quyền xác nhận điều đó.
Hai legacy change có checklist đầy đủ vẫn `pending-acceptance` cho đến khi đủ QA/review.
Đây là migration có ghi nợ quy trình, không tự tạo G1 từ một lệnh tiếp tục của PIC.

```powershell
npm ci --ignore-scripts
npx --no-install openspec validate --all --strict
python tools/process/check.py --json
python tools/process/check.py --release --json
```

Lệnh đầu kiểm hồ sơ có nhất quán không. Lệnh `--release` chỉ trả 0 khi mọi gate đã accepted
với người duyệt, thời điểm và bằng chứng. Hash nguồn phải đúng; file evidence phải ở trong repo,
hoặc URL HTTPS. Tool không chứng nhận tính thật của phê duyệt; đối chiếu PR/CI/chữ ký thực tế.

## Merge và quyền GitHub

Credential hiện có push, không có admin. Admin cần bật required `ci-gate`, required approval
ít nhất một người khác tác giả, dismiss stale approvals và chặn bypass/force push. Chưa cấu
hình được bảo vệ nhánh thì PIC vẫn phải kiểm đủ bằng chứng trước `gh pr merge --match-head-commit`.
PR nháp thiếu G1/QA/human review giữ nháp; không tự merge vì CI kỹ thuật xanh.

Đợt tooling bootstrap này không đổi sản phẩm; check công cụ trước G1 ghi provisional.
Không áp dụng ngoại lệ bootstrap cho feature mới. Việc thêm/bỏ/chuyển phase CEL cần BA/PM/PO
duyệt và cập nhật nguồn; đổi mốc cam kết M1–M4 cần phiếu QACI-PLC theo v1.3 mục 13.

## Cổng phát hành

G2 trước hết 16/12/2026 → G3 17/12 → G4 18/12 nếu PM xác nhận VietCell ở M1. Cần build thực
Windows/macOS, coverage thực đo ≥70%, thư viện/giấy phép, 3 người dùng thử, hướng dẫn Việt và
release notes, repo build được; thêm QA/archive theo v1.3. Gói phải ký số, đăng nhập hệ sinh thái,
qua security và cài từ market. CI build hay GitHub portable preview chỉ cung cấp một phần bằng chứng.

Không tự gửi dữ liệu người dùng hoặc gọi cloud AI khi chưa qua Shield AI; không nhập khóa ký số
hay thông tin xác thực vào repo. Hợp đồng SDK/SSO/manifest và ký số thuộc chủ nền tảng cung cấp.
