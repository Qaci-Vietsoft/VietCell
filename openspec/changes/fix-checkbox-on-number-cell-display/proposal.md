# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Ô chọn** (checkbox) đặt lên ô đang có số làm ô hiển thị chuỗi
vô nghĩa `c0eckbox` (RT-EDIT-14, mức Trung bình; ảnh hưởng TC_INS_08). Tái hiện
(`qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-14.txt`): A1 = `10`, A2 = `Hà`; chọn A1:A3;
`insert.checkbox`; `file.exportCsv`. CSV ghi A1 là `"c0eckbox"` thay vì `10`.

Nguyên nhân: `crates/engine/src/cmd/controls.rs::insert_checkbox` đánh dấu ô chọn bằng cách đặt mã định
dạng số `num_fmt = "checkbox"` cho mọi ô trong vùng, kể cả ô đã có giá trị (ô trống thì nhận `FALSE`).
Mọi đường hiển thị giá trị ô (`crates/model/src/display.rs::value` và `value_in_column`, dùng cho xuất
CSV/văn bản, sao chép, in, tự giãn cột và lưới) đọc `"checkbox"` như một **mã định dạng số**: `c`, `e`,
`k`, `b`, `o`, `x` là ký tự thường, còn `h` là giờ, nên số 10 (ngày thứ 10, 0 giờ) thành `c0eckbox`. Giá
trị `TRUE`/`FALSE` không bị vì chúng luôn hiển thị nguyên chữ. Trên lưới
(`crates/ui/src/grid.rs`), ô có dấu hiệu ô chọn luôn được vẽ thành hộp kiểm trống, nên số 10 bị giấu
và trình đọc màn hình báo "chưa chọn", trong khi `cell.toggleCheckbox` lại từ chối ô đó vì "không phải ô
chọn".

App: VietCell. Mã lỗi: RT-EDIT-14. PIC: HuyNV99. Nhánh: `fix-checkbox-on-number-cell-display`.

## What Changes

- Dấu hiệu ô chọn `"checkbox"` không còn được đọc như mã định dạng số: ô chọn đang giữ giá trị không
  phải `TRUE`/`FALSE` (số, văn bản, ngày, lỗi) hiển thị giá trị đó như định dạng **General** ở mọi đường
  hiển thị (xuất CSV/văn bản, sao chép, in, tự giãn cột, lưới).
- Trên lưới, hộp kiểm chỉ được vẽ (và chỉ báo trạng thái chọn cho trình đọc màn hình) khi ô giữ `TRUE`,
  `FALSE` hoặc trống; ô giữ giá trị khác hiển thị giá trị như ô thường.
- Ô chọn giữ `TRUE`/`FALSE` hiển thị như hiện nay (hộp kiểm trên lưới, `[x]`/`[ ]` khi in, `TRUE`/`FALSE`
  khi xuất).

Không **BREAKING**.

## Không làm

- Lưu XLSX vẫn ghi `numFmt formatCode="checkbox"` như hiện nay (để VietCell mở lại còn ô chọn). Ô chọn
  của Excel không lưu bằng mã định dạng số, nên tương thích ô chọn với Excel cần change riêng.
- `insert.checkbox` không đổi: vẫn đặt dấu hiệu ô chọn cho mọi ô trong vùng, ô trống nhận `FALSE`, ô có
  giá trị giữ nguyên giá trị (theo change `add-checkbox-and-dropdown`).
- Mã định dạng số cũ của ô (ví dụ `#,##0`) bị dấu hiệu ô chọn thay thế từ trước; change này không khôi
  phục nó.

## Agent đã chọn, PIC cần xác nhận

- Hiển thị giá trị không phải `TRUE`/`FALSE` theo **General** và không vẽ hộp kiểm cho ô đó, thay vì
  từ chối đặt ô chọn lên ô có giá trị hay đổi giá trị đó thành `TRUE`/`FALSE`.
- Không thêm cảnh báo trong kết quả `insert.checkbox` cho các ô có giá trị không phải `TRUE`/`FALSE`
  (có thể thêm nếu PIC muốn: "Các ô sau giữ giá trị không phải TRUE/FALSE nên chưa hiện hộp kiểm: …").
- Vấn đề XLSX `numFmt="checkbox"` để change riêng (xem "Không làm").

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/conditional-formatting-and-validation`: thêm requirement ô chọn giữ giá trị không phải
  `TRUE`/`FALSE` hiển thị giá trị đó.

## Impact

- `crates/model/src/display.rs` (`value`, `value_in_column`): coi dấu hiệu `"checkbox"` như General.
- `crates/ui/src/grid.rs`: điều kiện vẽ hộp kiểm và thông tin trợ năng của ô chọn.
- Không đổi định dạng tệp, không đổi lệnh.
