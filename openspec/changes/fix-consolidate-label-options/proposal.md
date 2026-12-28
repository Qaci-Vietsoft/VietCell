# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Hợp nhất** theo nhãn cột trái làm mất dữ liệu (RT-ANA-04, mức
Cao; ảnh hưởng TC_DATA_06). Vùng 1: Hà Nội 100, Huế 50; vùng 2: Cần Thơ 9, Huế 1;
`data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true
topRow=false` cho ra `G1 "" | 100 | 9`, `G2 Huế | 50 | 1`: "Hà Nội" và "Cần Thơ" mất, Huế không được cộng
thành 51, mà lệnh vẫn báo xong.

Spec `analysis/data-tools`, requirement "Consolidation combines several ranges by position or by
label", đã yêu cầu ghép theo nhãn hàng/cột được chọn và báo nhãn chỉ có ở một số vùng. Nguyên nhân:
`cmd/whatif_solver.rs::data_consolidate` tính `top = byLabels || topRow`, `left = byLabels ||
leftColumn`, nên `byLabels=true` luôn coi **cả** hàng đầu là nhãn, bỏ qua `topRow=false`. Đây là lỗi
cài đặt; delta thêm scenario cho trường hợp chỉ dùng nhãn cột trái.

App: VietCell. Mã lỗi: RT-ANA-04. PIC: HuyNV99. Nhánh: `fix-consolidate-label-options`.

## What Changes

- `topRow` và `leftColumn` được nêu rõ thì quyết định hàng đầu/cột trái có phải nhãn hay không, kể cả
  khi `byLabels=true`.
- `byLabels=true` mà không nêu `topRow` lẫn `leftColumn` thì dùng cả hai như hiện nay (giữ tương thích).
- Kết quả báo các nhãn chỉ có ở một số vùng nguồn.

Không **BREAKING** với cách gọi không nêu `topRow`/`leftColumn`.

- Bổ sung 29/12/2026 (sau khi agent kiểm thử chỉ ra): requirement được viết lại nguyên văn có scenario
  "Non-numeric cells are reported, not coerced", là lỗi mở RT-ANA-22. Change này sửa luôn: ô văn bản
  trong vùng giá trị không được tính và được nêu tên (ô, kèm tên trang nếu khác trang đích) trong kết quả.

## Agent đã chọn, PIC cần xác nhận

- Giữ `byLabels=true` đứng một mình nghĩa là "cả hai" để không đổi kịch bản cũ; nêu `topRow`/`leftColumn`
  thì theo đúng giá trị nêu.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `analysis/data-tools`: requirement "Consolidation combines several ranges by position or by label"
  thêm scenario hợp nhất chỉ theo nhãn cột trái.

## Impact

- `crates/engine/src/cmd/whatif_solver.rs::data_consolidate`.
