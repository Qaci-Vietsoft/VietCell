# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy `NOW()` và `TODAY()` trả **giờ UTC** thay vì giờ của máy
(RT-CALC-07, ảnh hưởng TC_FORM_01, TC_FILE_04). Lúc 12:21 giờ máy (05:21 UTC), `=HOUR(NOW())` cho `5`
và `=TEXT(NOW();"hh:mm")` cho `05:21`. Hệ quả nặng nhất: từ 00:00 đến 07:00 giờ Việt Nam, `TODAY()` trả
**ngày hôm qua**, nên mọi bảng tính hạn nộp, tuổi, số ngày còn lại đều sai trong khoảng đó.

Nguyên nhân: bộ tính toán (`gridcraft-calc`) lấy đồng hồ qua `now_serial()`, hàm này ghi rõ "UTC; the
local offset isn't available without platform calls". VietCell tạo `gridcraft_calc::Calc` trong
`crates/engine/src/calculation.rs` mà không đặt `fixed_now`, nên dùng giờ UTC đó.

Excel lấy giờ địa phương của máy. Spec `calc/evaluation` nói hàm volatile phụ thuộc "the clock" nhưng
không nói đồng hồ nào, nên cần nói rõ.

App: VietCell. Mã lỗi: RT-CALC-07. PIC: HuyNV99. Nhánh: `fix-local-time-now-today`.

## What Changes

- Khi tính lại sổ tính, VietCell đọc giờ hiện tại theo **múi giờ của hệ điều hành** và đưa vào bộ
  tính toán qua `Calc::fixed_now`. `NOW()`, `TODAY()` và các hàm dựa trên chúng trả ngày giờ địa
  phương, giống Excel.
- Một lần tính lại dùng một thời điểm duy nhất cho mọi ô (như hiện nay).
- Nếu không đọc được múi giờ, dùng UTC như cũ, không lỗi.

Không **BREAKING**.

## Không làm

- Đường đánh giá một công thức riêng lẻ trong `gridcraft` (`evaluate_expr`, dùng cho Evaluate
  Formula và đối số của hàm tiếng Việt) vẫn lấy `now_serial()` UTC nội bộ của thư viện; sửa cần đổi
  thư viện `gridcraft`, ghi thành hạn chế đã biết và change riêng.
- Thiết lập "Múi giờ" của sổ tính (`workbook.settings`) chưa được dùng để tính giờ: cần dữ liệu múi
  giờ, change riêng nếu PIC muốn.

## Agent đã chọn, PIC cần xác nhận

- Theo múi giờ của **hệ điều hành** (như Excel), không theo thiết lập "Múi giờ" của sổ tính.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `calc/evaluation`: requirement "Evaluation is deterministic and side-effect free" nói rõ đồng hồ
  của hàm volatile là giờ địa phương; thêm hai scenario.

## Impact

- `crates/engine/src/calculation.rs` (đặt `fixed_now`), `crates/engine/Cargo.toml` (bật tính năng
  `clock` của chrono, kèm `wasmbind` như `vietcell-ui`).
- Không đổi định dạng tệp.
