# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Thống kê mô tả** (`analysis.describe`) ghi đè dữ liệu có sẵn,
kể cả vùng đầu vào, mà không cảnh báo (RT-ANA-05, mức Cao; ảnh hưởng TC_DATA_07). Với A1:A3 = 5, 7, 9 và
C2 = "Quan trọng", `analysis.describe range=A1:A3 destination=C1` biến C2 thành "Số lượng" và báo
`done`. Với `destination=A3` trên A1:A8, dữ liệu gốc A3:A8 bị thay bằng bảng thống kê. `data.textToColumns`
và `pivot.create` thì đều từ chối ghi đè.

Spec `analysis/data-tools`, requirement "Every data tool is a command available headless and reports
its effect", yêu cầu báo những gì đã đổi và bỏ qua, "never a bare success". Nguyên nhân:
`cmd/whatif_solver.rs::analysis_describe` ghi thẳng bảng kết quả, không kiểm vùng đích. Delta thêm
scenario: công cụ dữ liệu không ghi đè âm thầm.

App: VietCell. Mã lỗi: RT-ANA-05. PIC: HuyNV99. Nhánh: `fix-describe-refuses-overwrite`.

## What Changes

- `analysis.describe` từ chối (không ghi gì, không tạo bước hoàn tác) khi vùng kết quả chồng lên vùng
  đầu vào, hoặc có ô không trống, với thông báo như `data.textToColumns` ("Vùng đích đã có dữ liệu.") kèm
  vùng đích.
- Vùng đích trống: ghi như cũ, kết quả nêu vùng đã ghi.

Không **BREAKING** với vùng đích trống.

## Agent đã chọn, PIC cần xác nhận

- Từ chối thay vì hỏi xác nhận hay thêm tuỳ chọn ghi đè, giống `data.textToColumns` và `pivot.create`.
- Ô chỉ có định dạng (không có giá trị, công thức) coi là trống.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `analysis/data-tools`: requirement "Every data tool is a command available headless and reports its
  effect" thêm scenario công cụ không ghi đè dữ liệu có sẵn.

## Impact

- `crates/engine/src/cmd/whatif_solver.rs::analysis_describe`; có thể thêm một chuỗi vi-VN.
