# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy số được chuyển thành văn bản trong công thức dùng dấu của
en-US dù locale dữ liệu là vi-VN (RT-CALC-12, mức Trung bình; ảnh hưởng TC_FORM_01):

- `="x"&1,5` ra `x1.5`; `=CONCAT("Số: ";1,5)` ra `Số: 1.5`.
- `=FIXED(1234,567;1)` ra `1,234.6`; `=DOLLAR(1234,5)` ra `$1,234.50`.
- `=TEXT(1234567,891;"#,##0.00")` ra `1,234,567.89`; `=TEXT(0,075;"0,0%")` ra `08%`;
  `=TEXT(3,14159;"0,00")` ra `003`.

Tái hiện ở `qa/retest-2026-12-21/cong-thuc.md` (mục CALC-12; ca B-153, B-154, B-156, B-157, T-30,
L-10, L-11, L-12). Spec `core/value-model` requirement "Coercion to text" nói số ép thành "general
numeric form"; `localization/number-format-codes` scenario "General uses locale separators" nói
dạng General ở vi-VN dùng dấu phẩy thập phân. Hai câu này chưa nói rõ phép ép trong công thức theo
locale, và spec chưa có requirement cho `FIXED`, `DOLLAR`, `TEXT`.

Nguyên nhân gốc nằm trong thư viện GridCraft ghim ở `0f2589b` (phụ thuộc git, không có mã trong
repo), không có đầu vào locale:

- `gridcraft@0f2589b crates/core/src/value.rs::number_to_text` luôn viết dấu chấm thập phân;
  `Value::to_text` (dùng cho `&`, `CONCAT`, `TEXTJOIN`) gọi hàm này. Bộ in công thức
  (`crates/formula/src/printer.rs`) cũng dùng hàm này để lưu công thức dạng chuẩn, nên không được
  đổi hàm này cho mọi chỗ.
- `crates/functions/src/text.rs::fixed`, `dollar` qua `format_fixed`: cố định `,` nhóm, `.` thập
  phân, ký hiệu `$`.
- `TEXT` ở `crates/calc/src/eval/call.rs` gọi `gridcraft_numfmt::text_function` (`crates/numfmt/src/lib.rs`):
  đọc mã theo kiểu en-US và in dấu en-US. Kết quả `08%`, `003` sai theo cả hai cách hiểu mã.

App: VietCell. Mã lỗi: RT-CALC-12. PIC: HuyNV99. Nhánh: `fix-number-to-text-locale`.

## What Changes

- Ép số thành văn bản trong công thức (`&`, `CONCAT`, `TEXTJOIN`, đối số văn bản của hàm) dùng dấu
  thập phân của locale dữ liệu, không nhóm hàng nghìn. Công thức lưu trong ô và tệp vẫn ở dạng chuẩn.
- `FIXED` dùng dấu nhóm và dấu thập phân của locale.
- `DOLLAR` ở vi-VN dùng định dạng tiền đồng: dấu của locale, ký hiệu `₫` sau số. en-US giữ như cũ.
- `TEXT` đọc mã định dạng theo quy ước của locale dữ liệu (như Excel cùng locale) và in kết quả bằng
  dấu của locale. Phần ngày, giờ của mã không đổi.
- en-US giữ nguyên kết quả hiện nay.

Phụ thuộc: dùng bản vá GridCraft và điểm đặt quy ước locale của `fix-text-coercion-follows-locale`
(RT-CALC-01). Change này phải cài đặt và merge **sau** change đó. Hai change nên vào cùng một bản
phát hành: hiện nay `=(""&1,5)+0` ra 1,5; nếu chỉ có một trong hai change thì ra `#VALUE!`, vì văn bản
do `&` tạo ra và cách đọc văn bản số không cùng một quy ước.

Không **BREAKING** ở en-US. Ở vi-VN, văn bản do công thức tạo ra đổi dấu, nên công thức đang so
khớp chuỗi `"1.5"` sẽ khác kết quả.

Ngoài phạm vi: `VALUETOTEXT`, `ARRAYTOTEXT`, `BAHTTEXT`, hàm kỹ thuật (`DEC2BIN`…), nhãn cột số của
hàm cơ sở dữ liệu; `NUMBERVALUE`; định dạng hiển thị ô (đã theo locale qua `vietcell-numfmt`).

## Agent đã chọn, PIC cần xác nhận

- **Kiểu mã của `TEXT`**: agent chọn đọc mã theo quy ước locale dữ liệu, như Excel vi-VN: ở vi-VN
  `"#.##0,00"` là nhóm bằng dấu chấm, hai chữ số thập phân. Lý do: tệp Excel của người dùng Việt ghi
  mã như vậy trong công thức. Cách khác: luôn đọc mã kiểu chuẩn (`"#,##0.00"`) như ô định dạng số, chỉ
  đổi dấu khi in. Cách này giữ công thức chạy giống nhau ở mọi locale nhưng khác Excel vi-VN.
- **`DOLLAR` ở vi-VN**: agent chọn `1.234,50 ₫` (giữ 2 chữ số thập phân mặc định của hàm, ký hiệu
  `₫` sau số, cách một dấu cách; số âm là `-1.234,50 ₫`). Cách khác: theo định dạng tiền đồng có sẵn,
  không chữ số thập phân (`1.235 ₫`).
- Phần vá cần thêm `gridcraft-functions` và `gridcraft-numfmt` vào bản vá GridCraft (change RT-CALC-01
  mới vá `gridcraft-core`). Nếu PIC chọn gửi bản sửa lên GridCraft thì không cần chép hai crate này.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `core/value-model`: requirement "Coercion to text" nói rõ dạng chung dùng dấu thập phân của locale;
  thêm scenario vi-VN, en-US, và ép ngược.
- `localization/number-format-codes`: thêm requirement `FIXED`, `DOLLAR`, `TEXT` theo locale dữ liệu.

## Impact

- Bản vá GridCraft (cùng chỗ với RT-CALC-01): `gridcraft-core` (`Value::to_text` dùng hàm in số theo
  quy ước; `number_to_text` giữ nguyên cho bộ in công thức), `gridcraft-functions` (`text.rs::fixed`,
  `dollar`), `gridcraft-numfmt` (`text_function`). Ghi nguồn gốc trong `third_party/gridcraft/sources.json`,
  `ATTRIBUTION.md`.
- Engine: không đổi thêm ngoài phần RT-CALC-01 (quy ước đặt trong luồng tính đã có thêm ký hiệu tiền).
