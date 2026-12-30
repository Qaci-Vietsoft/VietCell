# Proposal

## Why

QA độc lập của `fix-array-constant-display-separators` (29/12/2026) phát hiện **lưu XLSX làm hỏng công
thức bắt đầu bằng `{` hoặc kết thúc bằng `}`** (QA-A-01, đề nghị Cao; ảnh hưởng TC_FORM_01, TC_FILE_01).
`={1\2\3}` được ghi thành `<f t="array">1,2,3</f>`, `={1\2\3}*{4;5}` thành `1,2,3}*{4;5`; mở lại thì công
thức hỏng (`=1;2;3`). Bản không có change kia cũng bị y hệt, nên đây là lỗi có sẵn.

Spec `io/spreadsheet-package`, requirement "Everything the model carries round-trips", yêu cầu công thức
còn nguyên sau khi lưu rồi mở lại. Nguyên nhân: `crates/io/src/spreadsheet.rs` đưa công thức vào
`rust_xlsxwriter::Formula::new`, hàm này luôn bỏ một `{` ở đầu và một `}` ở cuối (quy ước viết công
thức mảng kiểu cũ `{=…}`), nên hằng mảng ở đầu/cuối công thức mất ngoặc. Delta thêm scenario cho công thức
bắt đầu/kết thúc bằng hằng mảng.

App: VietCell. Mã lỗi: QA-A-01. PIC: HuyNV99. Nhánh: `fix-xlsx-array-constant-formulas`.

## What Changes

- Khi ghi XLSX, mọi công thức được đưa vào thư viện ghi ở dạng `{=…}` để thư viện chỉ bỏ đúng phần bọc
  thêm; văn bản công thức trong tệp giống hệt công thức của mô hình.
- Áp dụng cho công thức thường và công thức mảng tràn.

Không **BREAKING**; tệp ghi ra giống hệt trước đây với công thức không bắt đầu bằng `{` hay kết thúc
bằng `}`.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `io/spreadsheet-package`: requirement "Everything the model carries round-trips" thêm scenario công
  thức bắt đầu/kết thúc bằng hằng mảng.

## Impact

- `crates/io/src/spreadsheet.rs` (chỗ tạo `Formula`).
