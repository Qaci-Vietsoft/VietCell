# Proposal

## Why

`docs/feature-matrix.md` liệt kê năm khoảng trống còn lại trong nhóm "Cộng thêm được ngay": mỗi
mục chỉ cần 1-2 Requirement vào một capability đã có, không cần capability mới, và quan trọng
hơn — cả năm đều **đã có code chạy được và lệnh đã đăng ký**, chỉ thiếu Requirement/Scenario mô
tả chúng trong `openspec/`. Advanced Filter (`data.advancedFilter`), Column stats
(`data.columnStats`), PivotChart (gắn với PivotTable qua `insert.insertPivotChart`), mẫu/template
dựng sẵn (`file.fromTemplate`), và mức cảnh báo thứ ba cùng các kiểu ràng buộc theo khoảng của
Data Validation đều hoạt động và có lệnh headless, nhưng đặc tả chưa theo kịp mã nguồn. Gộp năm
mục này vào một change vì mỗi mục quá nhỏ để đứng riêng.

App: VietCell. CEL-07.2 (WBS 2.8 Data — Advanced Filter), CEL-08.1 (WBS 2.9 Data cleanup — Column
stats), CEL-03.4 (WBS 2.4 Insert — PivotChart), CEL-01.1 (WBS 2.2 File — mẫu/template),
CEL-07.4 (WBS 2.8 Data — mức cảnh báo thứ ba và kiểu ràng buộc theo khoảng của Data Validation).
PIC: HuyNV99. Nhánh đề nghị: `close-feature-matrix-quick-wins`.

## Out of scope

- Không làm Recommended PivotTables/Analyze Data (CEL-02.7, CEL-03.1 phần "Recommended") — cần
  quyết định thiết kế heuristic-hay-AI trước, đã nêu trong feature-matrix.md.
- Không làm Forecast Sheet (CEL-07.7) hay Data Analysis ToolPak (CEL-07.6) — mỗi mục đủ lớn để
  là change riêng.
- Không đổi hành vi Advanced Filter, Column stats, PivotChart, Template hay Data Validation đã
  có; chỉ viết Requirement/Scenario mô tả đúng hành vi hiện tại, và chỉ thêm test ở nơi thật sự
  còn thiếu (ví dụ: chưa có test riêng cho mức cảnh báo thông tin, hay cho các kiểu ràng buộc số
  nguyên/thập phân/ngày/giờ/độ dài mới thêm trong phiên làm việc này).
- Không cập nhật `docs/process/wbs.csv` hay `docs/process/changes.csv` trong change này — việc
  đó là bước theo dõi sau khi review, như `small-fr-table-corrections` đã làm.

## What Changes

- `analysis/data-tools`: Requirement mới cho Advanced Filter — lọc theo vùng tiêu chí riêng biệt
  với dữ liệu (AND trong một hàng tiêu chí, OR giữa các hàng), khác AutoFilter đơn giản.
- `analysis/data-tools`: Requirement mới cho Column stats — báo cáo đếm, số giá trị khác nhau, số
  ô trống, và min/max/trung bình cho cột số, theo lệnh headless.
- `analysis/pivot-tables`: Requirement mới cho PivotChart — biểu đồ gắn với vùng kết quả của một
  PivotTable, vẽ lại theo hình dạng mới (không chỉ giá trị) khi PivotTable đổi bố cục hoặc refresh.
- `io/spreadsheet-package`: Requirement mới cho khởi tạo từ mẫu dựng sẵn (`file.fromTemplate`) —
  nêu các mẫu đã có (bảng điểm, danh sách lớp) và việc chúng cho ra một workbook có sẵn cấu trúc,
  sẵn sàng dùng ngay.
- `model/conditional-formatting-and-validation`: Mở rộng Requirement "Validation rules restrict
  what a cell accepts" để nêu rõ ràng buộc số nguyên tách biệt với số thập phân, và mức cảnh báo
  thứ ba (chỉ thông tin, không bao giờ chặn, không cần xác nhận) bên cạnh chặn và cảnh báo.

Không có **BREAKING** change nào; cả năm đều là bổ sung requirement/scenario, không thu hẹp hành
vi đã có.

## Capabilities

### New Capabilities

(không có)

### Modified Capabilities

- `analysis/data-tools`: thêm requirement Advanced Filter và Column stats.
- `analysis/pivot-tables`: thêm requirement PivotChart.
- `io/spreadsheet-package`: thêm requirement khởi tạo từ mẫu dựng sẵn.
- `model/conditional-formatting-and-validation`: mở rộng requirement ràng buộc giá trị ô với kiểu
  số nguyên/thập phân riêng biệt và mức cảnh báo thứ ba.

## Impact

- `crates/engine/src/cmd/filter_outline.rs` (`data.advancedFilter`) — không đổi hành vi, chỉ xác
  nhận qua test nếu thiếu.
- `crates/engine/src/cmd/data_cleanup.rs` (`data.columnStats`) — không đổi hành vi, chỉ xác nhận
  qua test nếu thiếu.
- `crates/engine/src/cmd/pivot.rs` (PivotChart) — xác nhận hành vi vẽ-lại-theo-refresh qua test;
  có thể cần một test mới nếu hành vi tái tạo hình dạng khi pivot đổi bố cục chưa được kiểm.
- `crates/engine/src/cmd/templates.rs` (`file.fromTemplate`) — không đổi hành vi, chỉ xác nhận
  qua test nếu thiếu.
- `crates/engine/src/cmd/controls.rs`, `crates/model/src/validation.rs` — không đổi hành vi (kiểu
  Integer/Decimal/Date/Time/Length/Custom và `ErrorStyle::Information` đã có từ phiên làm việc
  trước); chỉ cần test headless xác nhận đúng những gì requirement mới mô tả.
- `docs/feature-matrix.md`: cập nhật cột TT cho năm dòng tương ứng sau khi implement.
