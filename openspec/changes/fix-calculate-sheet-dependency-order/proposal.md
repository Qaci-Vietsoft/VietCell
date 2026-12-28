# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Tính toán trang tính** (`formulas.calculateSheet`) ở chế độ
tính thủ công để lại kết quả cũ cho ô phụ thuộc bắc cầu (RT-CALC-05, ảnh hưởng TC_FORM_05). Với
`A1=1`, `B1=A1*10`, `C1=B1+1`, chuyển sang thủ công, sửa `A1=3`, tính trang tính: kết quả `3; 30; 11`
thay vì `3; 30; 31`. C1 vẫn giữ giá trị cũ, không có cảnh báo; F9 (`formula.recalculate`) thì đúng.

Nguyên nhân: `crates/engine/src/cmd/auditing.rs::calculate_sheet` đánh giá **từng công thức một cách
độc lập** (`gridcraft_calc::evaluate_expr`) trên bản sao sổ tính chứa giá trị đã lưu, không theo thứ tự
phụ thuộc. C1 đọc giá trị cũ của B1 (10) dù B1 vừa được tính lại thành 30 trong cùng lần.

Spec `calc/dependency-recalculation` yêu cầu ô phụ thuộc bắc cầu được cập nhật và chuỗi tính theo thứ
tự topo ("Transitive dependents update", "A chain evaluates in order"). Đây là lỗi cài đặt; delta
thêm scenario cho lệnh tính một trang.

App: VietCell. Mã lỗi: RT-CALC-05. PIC: HuyNV99. Nhánh: `fix-calculate-sheet-dependency-order`.

## What Changes

- Tính trang tính: mọi công thức của trang đang chọn được tính **theo thứ tự phụ thuộc** bằng bộ tính
  toán đầy đủ (`Calc::recalc_all`), như F9 nhưng chỉ cho một trang.
- Công thức ở trang khác **giữ giá trị hiện có** (như Excel Shift+F9): khi trang đang chọn đọc chúng,
  dùng giá trị đã lưu.
- `NOW()`/`TODAY()` trong lệnh này dùng cùng đồng hồ với tính lại toàn bộ.

Không **BREAKING**.

## Không làm

- Kết quả tràn của mảng động trong lệnh tính một trang vẫn như hiện nay (chỉ cập nhật ô neo); F9 xử lý
  đầy đủ. Hàm tiếng Việt mở rộng (VNWORDS…) trong lệnh này giữ hành vi hiện tại.

## Agent đã chọn, PIC cần xác nhận

- Trang khác dùng giá trị đã lưu (như Excel), không tính lại theo.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `calc/dependency-recalculation`: requirement "Calculation mode is explicit and reportable" thêm
  scenario tính một trang theo thứ tự phụ thuộc.

## Impact

- `crates/engine/src/cmd/auditing.rs::calculate_sheet` (và `build_shadow_workbook` nếu cần tùy chọn
  bỏ công thức của trang khác).
