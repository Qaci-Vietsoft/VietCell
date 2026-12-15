# Proposal

## Why

Người dùng cần bộ công cụ kiểm tra công thức (Formula Auditing) để lần theo ô tiền lệ/phụ thuộc, xem công thức trực tiếp trên lưới, kiểm tra lỗi, đánh giá từng bước và theo dõi giá trị ô trên bảng tính nhiều trang tính. Cần tái sử dụng thiết kế/mã nguồn MIT từ GridCraft để đẩy nhanh tiến độ bàn giao local.

App: VietCell. CEL-06.4 (WBS 2.7 Formulas: Trace Precedents/Dependents, Show Formulas, Error Checking, Evaluate Formula, Watch Window). Đợt: Beta. PIC: HuyNV99. Nhánh đề nghị: `add-formula-auditing-tools`.

## What Changes

- Bổ sung lệnh truy vết `formulas.tracePrecedents`, `formulas.traceDependents`, `formulas.traceError`, `formulas.selectPrecedents`, `formulas.selectDependents` và `formulas.removeArrows` dựa trên đồ thị phụ thuộc, kèm vẽ mũi tên trên lưới.
- Bổ sung lệnh `formulas.showFormulas` (`Ctrl+\``) hiển thị công thức theo cú pháp locale (`;`/`=`/`vi-VN`) trên lưới mà không làm đổi giá trị tính toán.
- Bổ sung `formulas.errorChecking` duyệt ô lỗi (`#DIV/0!`, `#REF!`, `#NAME?`, `#VALUE!`, `#N/A`, `#NUM!`, `#NULL!`) và tham chiếu vòng kèm giải thích tiếng Việt.
- Bổ sung `formulas.evaluateFormula` đánh giá từng bước biểu thức con không tác dụng phụ và `formulas.watchWindow` quản lý danh sách ô theo dõi.
- Bổ sung bản dịch tiếng Việt cho toàn bộ hộp thoại, ngăn Watch Window và thông báo; ghi nguồn tham chiếu và SHA-256 từ GridCraft (`crates/engine/src/cmd/formulas.rs`, `crates/engine/src/cmd/extra/window.rs`, `crates/ui-egui/src/ribbon/formulas.rs`, `crates/ui-egui/src/panes.rs`, `crates/ui-egui/src/grid/show.rs`) vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `calc/dependency-recalculation`: bổ sung truy vấn tiền lệ/phụ thuộc/lỗi, chế độ Show Formulas, Error Checking, Evaluate Formula từng bước và Watch Window.
- `ui/grid-view`: bổ sung vẽ mũi tên truy vết trên lưới và chế độ hiển thị công thức.
- `ui/dialogs-and-panes`: bổ sung hộp thoại Kiểm tra lỗi, Đánh giá công thức và ngăn Cửa sổ theo dõi bằng tiếng Việt.

## Impact

`crates/engine/src/calculation.rs`, `crates/engine/src/cmd/formula.rs`, `crates/ui/src/grid.rs`, `crates/ui/src/gridcraft/ribbon.rs`, `crates/ui/src/shell.rs`, `apps/vietcell-cli/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`. Không thay đổi kết quả tính toán công thức lõi.

## Out of scope

- Tính năng Function Library / LAMBDA / LET (`CEL-06.1`), Hàm Việt Nam (`CEL-06.2`), Name Manager (`CEL-06.3`), Calculation Options (`CEL-06.5`).
- Truy vết liên kết qua tệp workbook ngoài, so sánh sổ làm việc và tự động sửa công thức lỗi.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
