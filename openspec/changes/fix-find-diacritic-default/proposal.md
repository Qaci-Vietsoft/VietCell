# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Tìm** và **Thay thế** mặc định **bỏ qua dấu tiếng Việt**
(RT-EDIT-04, mức Cao; ảnh hưởng TC_HOME_06). Với A1 `Má`, A2 `Mà`, A3 `Ma`, lệnh
`edit.replace query=Ma replacement=Bo` đổi cả ba ô thành `Bo`: dữ liệu khác nghĩa bị sửa mà người
dùng không chủ ý. `edit.findAll` và `edit.find` cũng mặc định `ignoreAccents = true`.

Spec `localization/text-services`, requirement "Diacritic-insensitive matching is opt-in", đã yêu cầu
so khớp mặc định **phân biệt dấu**, và bỏ qua dấu phải do người dùng bật rõ ràng. Nguyên nhân: tham số
`ignoreAccents` của `edit.find`, `edit.findAll`, `edit.replace` khai báo giá trị mặc định `"true"`
(`crates/engine/src/cmd/find.rs`, `crates/engine/src/cmd/workbook.rs`). Đây là lỗi cài đặt; delta chỉ
thêm scenario cho Thay thế và cho lệnh gọi từ CLI/MCP/kịch bản, vốn dùng giá trị mặc định của lệnh.

App: VietCell. Mã lỗi: RT-EDIT-04. PIC: HuyNV99. Nhánh: `fix-find-diacritic-default`.

## What Changes

- Giá trị mặc định của `ignoreAccents` ở `edit.find`, `edit.findAll`, `edit.replace` thành `false`.
  Hộp thoại Tìm và thay thế mở ra với ô **Bỏ qua dấu tiếng Việt** không được chọn.
- Bật tuỳ chọn vẫn tìm được cả từ có và không dấu như hiện nay (tìm tiếng Việt không dấu vẫn có).
- Bỏ cảnh báo "Thay thế hiện mặc định bỏ qua dấu" trong hướng dẫn sử dụng.

Không **BREAKING** với tệp; kịch bản hay lệnh gọi muốn bỏ qua dấu phải ghi `ignoreAccents=true`.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `localization/text-services`: requirement "Diacritic-insensitive matching is opt-in" thêm scenario
  cho Thay thế mặc định và cho lệnh gọi không nêu tuỳ chọn.

## Impact

- `crates/engine/src/cmd/find.rs`, `crates/engine/src/cmd/workbook.rs`; hộp thoại tìm/thay trong
  `crates/ui` nếu nó đặt giá trị riêng; `docs/huong-dan-su-dung/README.md`, `docs/commands.md` nếu có
  ghi giá trị mặc định.
