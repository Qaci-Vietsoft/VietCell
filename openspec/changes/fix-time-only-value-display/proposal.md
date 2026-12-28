# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy giá trị **giờ không kèm ngày** hiển thị trống
(RT-X-03, trùng CALC-23, EDIT-02; ảnh hưởng TC_FILE_04, TC_HOME_03). Gõ `12:30` vào ô thì ô trống.
Ô chứa `0,5` hay `0,999` với định dạng `hh:mm`, `hh:mm:ss`, `h:mm AM/PM` cũng trống. Giá trị từ 1
trở lên vẫn đúng (`1,5` → `12:00`), và hàm `TEXT(0,5;"hh:mm")` cũng đúng.

Nguyên nhân: `crates/model/src/display.rs::moment` tách số sê-ri thành ngày và giờ bằng
`serial::split`. Trong hệ ngày 1900, sê-ri nhỏ nhất của một ngày là 1 (01/01/1900), nên với
`0 ≤ sê-ri < 1` thì `split` báo lỗi, và mất luôn phần giờ vốn hợp lệ. Bộ định dạng không có ngày giờ
để trình bày nên trả chuỗi rỗng.

Spec `localization/number-format-codes` ("Date and time patterns format a serial") yêu cầu mẫu
giờ, phút, giây định dạng được một sê-ri. Excel hiển thị `0,5` với `hh:mm` là `12:00`. Đây là lỗi cài
đặt.

App: VietCell. Mã lỗi: RT-X-03. PIC: HuyNV99. Nhánh: `fix-time-only-value-display`.

## What Changes

- Hiển thị ô: sê-ri trong khoảng `0 ≤ sê-ri < 1` (hệ 1900) được tách thành **ngày 0** cộng phần giờ,
  như Excel. Phần giờ hiển thị đúng với mọi mẫu giờ/phút/giây và AM/PM.
- Nếu mã định dạng có cả phần ngày, ngày 0 hiển thị như Excel: `00/01/1900` (ngày 0 tháng 1 năm
  1900), thứ trong tuần là thứ Bảy.
- Hệ 1904 vẫn như cũ (sê-ri 0 là 01/01/1904 hợp lệ).
- Giá trị âm vẫn không phải ngày giờ, hiển thị như hiện nay.

Không **BREAKING**.

## Không làm

- `=DATE()`/`=NOW()` chưa tự nhận định dạng ngày (RT-CALC-25), ép kiểu ngày dạng văn bản
  (RT-CALC-10): change riêng.

## Agent đã chọn, PIC cần xác nhận

- Ngày 0 hiển thị `00/01/1900` và là thứ Bảy, đúng như Excel, thay vì để trống phần ngày.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `localization/number-format-codes`: requirement "Date and time patterns format a serial" thêm
  scenario cho giá trị giờ không kèm ngày; nội dung requirement giữ nguyên.

## Impact

- Mã: `crates/model/src/display.rs` (hàm `moment`); có thể thêm hàm tách sê-ri giờ trong
  `crates/core/src/serial.rs`.
- Mọi nơi dùng `display::value`/`moment` (lưới, CSV/PDF xuất, thanh công thức) nhận kết quả mới.
