# VietCell: đường tới mốc M1

Đối chiếu source tree `3118e60` với gói OneDrive được PIC cung cấp. Đây là kế hoạch đề nghị,
không phải xác nhận PM đã chốt VietCell ở M1 hay đã giảm phạm vi MVP.

## Mốc và thẩm quyền

WBS v3.0, Tổng quan!B10:M10 ghi VietCell: 37 MVP, 8 Beta, 3 GA, mốc 18/12/2026. Nhưng
Tổng quan!A28 và Mốc & Giả định!A3, A27:D28 nói việc xếp app vào mốc là gợi ý chờ Bình chốt.
Deck slide 5 chốt M1 là **3 app** ngày 18/12, không chỉ định tên VietCell. Cần PM xác nhận
mốc và phạm vi bàn giao; không lấy mốc Demo Day 29/01 làm deadline riêng của VietCell.

V1.3 mục 15: app M1 chỉ làm bước 0 và dùng quy trình cho việc mới trong tuần thí điểm
14–18/12; toàn bộ từ 21/12. Code đang làm dở được hoàn tất và ghi spec khi change chạm tới.
DoD Windows/macOS, ký số/đăng nhập, coverage, người dùng thử và security vẫn là tiêu chí đã chốt.

## Lệch giữa lịch và bằng chứng

- WBS & Gantt!H27:H32 ghi Review Spec, File, Home, Insert, Insert (Google), Page Layout
  `Hoàn thành`. JSON chi tiết trong repo mới có 3/37 dòng MVP done, 17 partial, 17 planned.
  Cả 48 mã/đợt khớp WBS Chi tiết tính năng!A72:K119; trạng thái nhóm cần PIC/PM đối soát.
- WBS & Gantt!H33:H38 còn `Chưa bắt đầu`, dù nhiều công thức/sort/dedup/notes đã có trong repo.
  Daily report!F9:G9 là báo cáo 10–11/12; mô tả thiếu UI ở đó đã được PR #17 bổ sung sau này.
- WBS & Gantt!E39:F40 xếp kiểm thử 17/12, đóng gói 18/12. Quy trình v1.3 mục 6 yêu cầu
  kiểm thử candidate và đạt DoD **trước nộp G2 thứ Tư 16/12**. Lịch cần kéo hai việc này lên.
- 33,8 ngày công cần / 6,2 có / thiếu 27,6 trong Tổng quan!K10:M10 là ước lượng baseline
  chưa PIC xác nhận, không phải effort còn lại. Cần đánh giá lại theo code và GridCraft đã tích hợp.
- WBS theo trạng thái nhóm suy ra khoảng 48,2% trọng số (16,3/33,8 ngày công), không phải
  tỷ lệ MVP đã nghiệm thu. Không dùng con số đó để nói 48,2% chức năng đã hoàn thành.

## Lịch bàn giao đề nghị

| Hạn | Công việc và điều kiện xong | Chủ việc |
|---|---|---|
| 14/12 | Chốt app M1, 37 dòng MVP và phạm vi bản cụ thể; đối soát WBS; chỉ định reviewer; nhận SDK SSO/manifest/chứng thư, máy macOS và slot scan | PIC + PM + chủ nền tảng |
| 14–15/12 | Hoàn tất các change nhỏ đã duyệt, kiểm code GridCraft phù hợp trước khi viết; mỗi PR có test, commit sớm và review đúng head | PIC + reviewer + QA |
| 15/12 | Đóng candidate theo commit/hash; chạy hồi quy, coverage, build/chạy Windows/macOS; 3 người dùng thử; hoàn tất docs và notices | PIC + QA + 3 người dùng |
| 16/12 — G2 | Khóa phạm vi candidate đã đạt DoD; nộp repo, artifact/checksum, test-report, release notes và tracking cho PM | PIC tự kiểm, PM xác nhận |
| 17/12 — G3 | Security scan, sửa lỗi Chặn/Cao, kiểm lại; mọi thay đổi candidate sau scan phải được reviewer/security đánh giá lại | Thành + PIC |
| 18/12 — G4 | Ký số/SSO/market install, smoke sau deploy, demo và PM ghi nhận | Chủ nền tảng + Team Casan + PM/PIC |

Nếu thiếu DoD tại G2, ghi không đủ điều kiện nộp và trình PM phương án phạm vi/bản sau;
không tự giảm MVP hay dời mốc. Kịp bản demo exe chưa đồng nghĩa kịp G4 trên market.

## Thứ tự phát triển theo deadline

1. Xử lý ngay các phụ thuộc có lead time bên ngoài: mốc/phạm vi/reviewer, SSO/launcher,
   ký số, macOS, ba người dùng thử, lịch security và đầu mối deploy. Không đợi code xong.
2. Giữ luồng bảng điểm có thể demo: mở/import Việt → chỉnh sửa/định dạng → tính công thức →
   sort/lọc/xử lý dữ liệu → save/reopen → print/PDF → recovery. Kiểm độ đúng và bảo toàn dữ liệu.
3. Đóng từng dòng MVP gần hoàn tất theo acceptance, không thêm Beta/GA để tăng số tính năng.
   Xem `wbs.csv`: clipboard/format, row/column/sheet, File/Print, formulas/names/calculation,
   Home/Data và notes có code nhưng còn acceptance ở các dòng broad.
4. Các nhóm MVP còn lớn (pivot/table/chart/objects, validation/protection/view, AI, sharing)
   vẫn nằm trong phạm vi đã nhận. PIC cần ước lượng lại/reuse GridCraft và đưa số liệu cho
   PM; chưa có cơ sở cam kết tất cả sẽ đạt trước G2. Không coi “upstream có” là “VietCell done”.
5. Giới hạn migration quy trình ở thiết lập/CI/traceability cho M1; các thay đổi kiến trúc,
   dịch lại 71 capability và dựng công cụ quản lý mới không nằm trên đường bàn giao.

## Hồ sơ quyết định còn chờ

| Việc cần chốt | Đầu mối | Bằng chứng cần |
|---|---|---|
| VietCell có ở M1, phạm vi từng bản và đối soát WBS | Bình Trần Đức / PIC | Quyết định/biên bản/link review |
| Reviewer G1/PR/QA và config OpenSpec | Tech Lead/PM chỉ định | Tên + GitHub + approval đúng revision |
| SSO, launcher manifest/SDK, khóa ký và OS target | Chủ nền tảng | Contract, test account, artifact ký hợp lệ |
| macOS thực chạy/cài và 3 người dùng thử | PIC/QA/PM | Commit, OS, log/feedback có danh tính thật |
| G3 slot/scan và G4 đầu mối | Thành / Team Casan / PM | Scan kết luận, lịch deploy, market smoke |

`release.json` giữ các gate chưa có chứng cứ ở pending/partial. `--release` phải từ chối
cho đến khi đủ bằng chứng thật và được người có thẩm quyền xác nhận.
