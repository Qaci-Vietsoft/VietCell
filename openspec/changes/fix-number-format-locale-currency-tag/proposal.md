# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy mã định dạng tiền đồng có sẵn của Excel vi-VN
`#,##0 [$₫-42A]` bị từ chối (RT-CALC-22, mức Trung bình; ảnh hưởng TC_HOME_03). Lệnh
`home.numberFormat code="#,##0 [$₫-42A]"` trả "Nhập mã định dạng số hợp lệ, tối đa 255 ký tự". Mã
`#,##0 "₫"` thì dùng được. Tái hiện ở `qa/retest-2026-12-21/cong-thuc.md` (mục CALC-22; ca F-04).

Spec `localization/number-format-codes` ("Built-in formats include Vietnamese conventions", "Format
codes are stored unlocalized") yêu cầu định dạng tiền đồng và tương thích tệp, nhưng chưa nói về thẻ
tiền tệ/locale trong ngoặc vuông `[$…]`. Tệp XLSX do Excel vi-VN tạo thường mang các thẻ này
(`[$₫-42A]`, `[$-42A]dd/mm/yyyy`).

Nguyên nhân gốc nằm trong mã VietCell, `crates/numfmt`:

- `crates/numfmt/src/parse/select.rs::read` chỉ nhận ngoặc vuông là màu, điều kiện hoặc đơn vị thời
  gian trôi; mọi ngoặc khác trả `Error::UnknownBracket`. `Format::parse` (`format.rs`) gọi hàm này nên
  `crates/engine/src/cmd/home.rs` từ chối mã. Ô mở từ XLSX có mã này hiện số trần
  (`crates/model/src/display.rs`, nhánh `Format::parse(..)` lỗi).
- Dù có nhận mã, `crates/numfmt/src/parse/literal.rs::pieces` bỏ toàn bộ nội dung ngoặc vuông, nên ký
  hiệu `₫` vẫn mất.
- `crates/numfmt/src/parse/datetime.rs::parse` không bỏ qua ngoặc vuông: chữ trong thẻ (ví dụ `D`, `S`
  của `[$USD-409]`, hay cả chuỗi `[$-42A]` trước mã ngày) bị đọc thành trường ngày giờ hoặc in ra như
  chữ.

App: VietCell. Mã lỗi: RT-CALC-22. PIC: HuyNV99. Nhánh: `fix-number-format-locale-currency-tag`.

## What Changes

- Mã định dạng nhận thẻ `[$<ký hiệu>-<mã locale>]`, `[$<ký hiệu>]` và `[$-<mã locale>]`; mã locale là
  số thập lục phân.
- Ký hiệu trong thẻ được in đúng chỗ thẻ đứng trong mã (`#,##0 [$₫-42A]` → `1.500.000 ₫`).
- Thẻ chỉ có mã locale không in gì (`[$-42A]dd/mm/yyyy` → `17/02/2026`).
- Chữ trong thẻ không bị đọc thành trường ngày giờ hay chữ số.
- Mã được lưu nguyên văn, XLSX lưu và mở lại giữ nguyên mã.
- Thẻ sai (mã locale không phải số thập lục phân) bị từ chối như ngoặc lạ hiện nay; ô giữ định dạng cũ.

Không **BREAKING**: mã đang dùng được vẫn cho kết quả như cũ.

Ngoài phạm vi: thẻ lịch, chữ số kiểu khác (`[DBNum1]`, `[$-x-sysdate]`, `[$-F800]`); hộp thoại định dạng
số (không thêm mục mới vào danh sách có sẵn).

## Agent đã chọn, PIC cần xác nhận

- Mã locale trong thẻ chỉ được nhận và lưu lại, **không** đổi dấu phân cách hay tên tháng: số vẫn in
  theo locale dữ liệu đang dùng. `#,##0.00 [$USD-409]` ở vi-VN in `1.500.000,00 USD`. Cách khác: đổi dấu
  theo mã locale trong thẻ (giống một số phiên bản Excel với mã ngày).
- Mã locale không biết (nhưng đúng dạng thập lục phân) vẫn được nhận.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `localization/number-format-codes`: thêm requirement đọc thẻ tiền tệ và locale trong ngoặc vuông.

## Impact

- `crates/numfmt/src/parse/select.rs` (nhận thẻ `[$…]`), `parse/literal.rs` (in ký hiệu), `parse/datetime.rs`
  và các bộ đọc khác trong `parse/` (bỏ qua nội dung ngoặc vuông).
- Không đổi `crates/engine`, `crates/io`: lệnh và tệp đã dùng `Format::parse` và lưu mã nguyên văn.
- Không đụng GridCraft.
