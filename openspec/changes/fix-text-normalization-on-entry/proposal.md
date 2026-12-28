# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy văn bản **không được chuẩn hoá Unicode** khi nhập (RT-EDIT-03,
mức Cao; ảnh hưởng TC_HOME_06, TC_DATA_02, TC_DATA_04). "Nguyễn Thị Ánh" gõ ở dạng dựng sẵn (NFC) và
ở dạng tổ hợp (NFD, nguyên âm + dấu thanh rời, thường gặp khi dán từ macOS hoặc tệp cũ) bị lưu khác
nhau: `=EXACT(A1;A2)` ra `FALSE`, `=LEN(A2)` ra 18 thay vì 14, và XLSX lưu nguyên dạng NFD. Hệ quả:
tìm kiếm, sắp xếp, lọc, xoá trùng, VLOOKUP coi hai cách viết cùng một tên là khác nhau.

Spec `localization/text-services`, requirement "Text is normalized on entry", đã yêu cầu văn bản đi vào
sổ tính (gõ, dán, nhập tệp) được chuẩn hoá về **một** dạng chuẩn trước khi lưu. Hiện không đường nhập
nào làm việc này (chỉ kiểm tra chính tả và xuất bảng mã cũ dùng NFC nội bộ). Đây là lỗi cài đặt; delta
nêu rõ dạng chuẩn là NFC và thêm scenario cho dán và nhập tệp.

App: VietCell. Mã lỗi: RT-EDIT-03. PIC: HuyNV99. Nhánh: `fix-text-normalization-on-entry`.

## What Changes

- Mọi giá trị văn bản được ghi vào ô (gõ, dán, điền, nhập CSV/XLSX/ODS/XLS, lệnh từ CLI/MCP/kịch bản)
  được chuẩn hoá về **NFC** trước khi lưu.
- Công thức gõ vào được chuẩn hoá NFC trước khi phân tích, nên chuỗi trong công thức (`="Ánh"`) cũng
  thống nhất.
- Văn bản đã ở NFC (gần như mọi văn bản tiếng Việt gõ từ bàn phím Windows) giữ nguyên từng byte; chữ
  của hệ chữ khác không bị đổi ngoài những gì NFC quy định.

Không **BREAKING**: tệp cũ chứa NFD được chuẩn hoá khi mở; giá trị hiển thị không đổi.

## Agent đã chọn, PIC cần xác nhận

- Dạng chuẩn là NFC (khớp Windows, web, Excel khi gõ), không phải NFD/NFKC. NFKC bị loại vì nó đổi cả
  ký tự tương thích (ví dụ chữ số toàn chiều rộng), quá mức "cùng một chữ".
- Chuẩn hoá ở lớp lưu ô (mọi đường ghi đều qua đó) thay vì từng lệnh, để không sót đường nhập.
- Không chuẩn hoá kết quả công thức (giá trị tính ra) và tên trang, tên định nghĩa, ghi chú, bình luận
  trong change này; chỉ giá trị ô và công thức gõ vào.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `localization/text-services`: requirement "Text is normalized on entry" nêu dạng chuẩn NFC và thêm
  scenario cho dán và nhập tệp.

## Impact

- `crates/model` (lớp lưu ô; thêm phụ thuộc `unicode-normalization`, đã có trong `Cargo.lock` qua
  `vietcell-io`), `crates/engine/src/cmd/workbook.rs::set` (công thức gõ vào).
