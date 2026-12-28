# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy sau khi đổi locale dữ liệu sang en-US (`data.setLocale` hoặc
`workbook.settings`), **số và ngày gõ vào ô vẫn được đọc theo vi-VN** (RT-CALC-02, mức Cao; ảnh hưởng
TC_FILE_04). Gõ `8.5` thành văn bản, `8,5` thành số 8,5, `2/17/2026` thành văn bản, nên `=SUM(A1,1)`
ra 1. Riêng công thức thì đã đọc đúng theo en-US. Hướng dẫn §4 hướng dẫn người dùng "đổi sang kiểu Mỹ",
nhưng việc nhập liệu không theo.

Spec `core/value-model`, requirement "Typed entry resolves what the user meant", đã yêu cầu quyết định
loại giá trị "using the active locale". Nguyên nhân: `cmd/workbook.rs::set` (và dán văn bản trong
`cmd/clipboard.rs`, đọc số trong hộp kiểm/điều khiển, Solver) luôn dùng
`EntryConventions::VIETNAMESE`. `cmd/data_cleanup.rs` đã có hàm chọn quy ước theo locale nhưng chỉ dùng
nội bộ. Đây là lỗi cài đặt; delta thêm scenario cho en-US.

App: VietCell. Mã lỗi: RT-CALC-02. PIC: HuyNV99. Nhánh: `fix-typed-entry-follows-locale`.

## What Changes

- Nhập vào ô (gõ, `cell.set` từ CLI/MCP/kịch bản, dán văn bản thuần) đọc số, ngày, giờ theo locale dữ
  liệu đang dùng: en-US dùng dấu chấm thập phân, dấu phẩy nhóm, ngày tháng/ngày/năm; vi-VN giữ như cũ.
- Ô nhận ngày/giờ khi gõ được gán mã định dạng theo locale đang dùng (vi-VN `dd/mm/yyyy` như cũ).
- Đổi locale không đổi giá trị đã lưu (như spec yêu cầu); chỉ ảnh hưởng lần nhập sau.

Không **BREAKING** với vi-VN.

## Agent đã chọn, PIC cần xác nhận

- Mã định dạng gán khi gõ ngày dưới en-US là `m/d/yyyy` (ngày giờ `m/d/yyyy h:mm:ss`), theo ngày ngắn
  của locale, thay vì giữ `dd/mm/yyyy` của vi-VN.
- Nhập CSV giữ cơ chế chọn quy ước riêng của hộp thoại nhập (ngoài phạm vi).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `core/value-model`: requirement "Typed entry resolves what the user meant" thêm scenario en-US.

## Impact

- `crates/engine/src/cmd/workbook.rs::set`, `cmd/clipboard.rs`, `cmd/controls.rs`,
  `cmd/whatif_solver.rs`, `cmd/data_cleanup.rs` (đưa hàm chọn quy ước ra dùng chung).
