# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy sổ tính chỉ cần có hai ô ở xa nhau (ví dụ A1 và
XFD1048576, hoặc A1 và Z100000) là **không lưu được XLSX**. Lỗi báo
"2000000 cells in dense import rectangle" và không ghi tệp (RT-X-01, trùng FILE-01, EDIT-01,
CALC OUT-01; ảnh hưởng TC_FILE_01). Người dùng nhập được dữ liệu như vậy nhưng không lưu được,
và tệp như vậy do ứng dụng khác ghi cũng không mở được.

Nguyên nhân:

- Khi lưu, VietCell đọc lại tệp vừa ghi để kiểm tra trước khi thay tệp trên đĩa. Bộ đọc XLSX
  (`crates/io/src/spreadsheet.rs`) nạp từng trang thành **lưới đặc** phủ hình chữ nhật bao quanh
  mọi ô (`worksheet_range`, `worksheet_formula`, `worksheet_style`).
- Để không cấp phát vô hạn, bộ đọc từ chối mọi trang có hình chữ nhật bao quanh vượt 2.000.000 ô
  (`array_metadata.rs`, `package/text_budget.rs`, và giới hạn "2000000 cells per sheet").
- Hai ô ở hai góc lưới tạo hình chữ nhật hơn 17 tỉ ô, nên bị từ chối dù chỉ có 2 ô dữ liệu.

Spec `model/cell-storage` yêu cầu lưới gần như trống thì gần như không tốn gì. Spec
`io/spreadsheet-package` yêu cầu giới hạn đọc để chống tệp độc, không phải để từ chối một sổ hợp
lệ do chính VietCell ghi. Giới hạn đúng là số ô **có lưu**, và giới hạn này đã có (2.000.000 ô mỗi
sổ khi nhập).

App: VietCell. Mã lỗi: RT-X-01. PIC: HuyNV99. Nhánh: `fix-xlsx-far-apart-cells`.

## What Changes

- Bộ đọc XLSX đọc ô theo luồng (từng ô có trong tệp: giá trị, công thức, kiểu), không dựng lưới
  đặc theo hình chữ nhật bao quanh. Bộ nhớ dùng tỉ lệ với số ô có trong tệp.
- Bỏ giới hạn "hình chữ nhật đặc 2.000.000 ô mỗi trang". Thay bằng giới hạn số ô có lưu (giữ mức
  2.000.000 ô mỗi sổ đã công bố) và các giới hạn chống tệp độc đã có (kích thước giải nén, tỉ lệ
  nén, độ sâu XML, số phần tử).
- Mảng động/công thức mảng vẫn giữ giới hạn vùng tràn 2.000.000 ô như hiện nay.
- Sổ có ô ở xa nhau lưu được, mở lại đủ ô, giá trị, công thức và định dạng.
- Cập nhật bảng giới hạn trong `docs/file-formats.md`.

Không **BREAKING**. Tệp đang mở được vẫn mở như trước, cho cùng nội dung.

## Không làm

- Không đổi giới hạn của .xls, .xlsb, .ods, .csv.
- Không đổi bộ ghi XLSX.
- Không tối ưu tốc độ mở tệp lớn ngoài phạm vi cần cho bản sửa (đo lại theo requirement
  "Large sheets have stated, measured limits").

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `io/spreadsheet-package`: requirement "Reading is bounded, hostile-input safe and never panics"
  thêm scenario: giới hạn tính theo ô có lưu, sổ có ô ở xa nhau mở và lưu được; nội dung
  requirement giữ nguyên.

## Impact

- Mã: `crates/io/src/spreadsheet.rs` (vòng đọc trang), `crates/io/src/array_metadata.rs`,
  `crates/io/src/package/text_budget.rs`.
- Test: scenario test của agent kiểm thử độc lập; test giới hạn đọc hiện có
  (`crates/io/tests/package_limits.rs`) cần đổi theo giới hạn mới. Đó là test do agent cài đặt
  viết, kiểm một giới hạn mà change này bỏ có chủ đích, nên phải ghi rõ lý do trong evidence.
- Tài liệu: `docs/file-formats.md`.
