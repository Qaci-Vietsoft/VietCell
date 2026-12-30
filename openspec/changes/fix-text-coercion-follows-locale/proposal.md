# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy chuỗi số và chuỗi ngày viết kiểu Việt trong công thức không
được ép thành số ở vi-VN:

- RT-CALC-01 (Cao): `=VALUE("8,5")`, `="8,5"+1`, `=VALUE("1.234,5")` ra `#VALUE!`. Ô A3 chứa văn
  bản `'8,5` thì `=A3+0` cũng ra `#VALUE!`. Trong khi đó `="8.5"+1` lại ra 9,5.
- RT-CALC-10 (Trung bình): `=DATEVALUE("17/02/2026")`, `=YEAR("17/02/2026")`,
  `="17/02/2026"+0` ra `#VALUE!`. Dạng ISO `"2026-02-17"` thì cho 46070.

Ảnh hưởng TC_FILE_04. Tái hiện ở `qa/retest-2026-12-21/cong-thuc.md` (mục CALC-01, CALC-10; ca B-141,
B-143, B-176, B-184, T-41, T-42, L-01, L-02, L-13).

Spec `core/value-model`, requirement "Coercion to number", và `calc/evaluation`, scenario "Text
operand coerces under the locale", đã yêu cầu văn bản ép theo locale đang dùng. Đây là lỗi cài đặt.

Nguyên nhân gốc nằm trong thư viện tính toán GridCraft, không nằm trong mã VietCell. VietCell dùng
`gridcraft-core`, `gridcraft-functions`, `gridcraft-calc` làm phụ thuộc git, ghim ở bản
`0f2589bfef85b5a6abb4feef6ec3ce2831215e40` (`crates/engine/Cargo.toml`). Repo không có bản sao mã
nguồn của chúng; `third_party/gridcraft/` chỉ giữ giấy phép và nguồn gốc.

- `gridcraft@0f2589b crates/core/src/value.rs::Value::to_number_in` gọi
  `crates/core/src/parse.rs::parse_number_text_in`. Hàm này đọc số theo quy ước en-US cố định
  (`parse_plain`: dấu chấm thập phân, dấu phẩy nhóm, `$`) và ngày theo thứ tự tháng/ngày/năm
  (`parse_date`). Vì vậy `"8,5"` không phải số, `"17/02/2026"` không phải ngày (tháng 17), còn
  `"03/04/2026"` bị đọc **âm thầm** thành ngày 4 tháng 3.
- `VALUE` (`crates/functions/src/text.rs::value`), `DATEVALUE`, `TIMEVALUE`
  (`crates/functions/src/date.rs`), các hàm ngày nhận văn bản và phép tính đều đi qua hàm này.
- `gridcraft_functions::Ctx` không có thông tin locale; `Calc` chỉ có `fixed_now` để VietCell can
  thiệp. Đầu `crates/engine/src/calc_vn.rs` cũng ghi bộ tính không có điểm mở rộng. Viết lại công
  thức trước khi tính không sửa được, vì `="8,5"+1` và `=A3+0` là ép kiểu lúc chạy.

VietCell đã có bộ ép kiểu theo locale riêng (`crates/core/src/coerce.rs`, `NumericConventions`),
nhưng bộ tính không dùng nó.

App: VietCell. Mã lỗi: RT-CALC-01, RT-CALC-10. PIC: HuyNV99. Nhánh: `fix-text-coercion-follows-locale`.

## What Changes

- Đưa locale dữ liệu đang dùng vào bộ tính GridCraft qua một bản vá nhỏ, ghi rõ nguồn gốc (xem
  design). Bản vá này là nền chung; `fix-number-to-text-locale` và
  `fix-sort-function-vietnamese-order` dùng lại nó.
- Ở vi-VN, mọi chỗ công thức ép văn bản thành số đọc theo quy ước Việt: dấu phẩy thập phân, dấu
  chấm nhóm ba chữ số, ngày theo thứ tự ngày/tháng/năm. Gồm phép tính, `VALUE`, `DATEVALUE`,
  `TIMEVALUE`, hàm ngày nhận văn bản (`YEAR`, `MONTH`, `WEEKDAY`…) và điều kiện so sánh của
  `COUNTIF`/`SUMIF`.
- Ở en-US, đọc theo quy ước Mỹ như hiện nay.
- Dạng ISO `yyyy-mm-dd` đọc được ở mọi locale.
- Đổi locale dữ liệu thì tính lại các công thức, kết quả theo locale mới.

**BREAKING** nhẹ ở vi-VN: `="8.5"+1` hiện ra 9,5 sẽ thành `#VALUE!`, và `=MONTH("03/04/2026")` đổi từ
3 thành 4. Đây là cách đọc đúng theo vi-VN, khớp với cách VietCell đọc giá trị gõ vào ô.

Ngoài phạm vi:

- Đọc giá trị **gõ vào ô** theo locale: PR nháp #91 `fix-typed-entry-follows-locale` (RT-X-02,
  RT-CALC-02). Change này chỉ xử lý văn bản bị ép kiểu **trong công thức**.
- Số chuyển thành văn bản (`&`, `FIXED`, `TEXT`): `fix-number-to-text-locale` (RT-CALC-12).
- `NUMBERVALUE` khi bỏ trống dấu phân cách vẫn dùng `.` và `,` như hiện nay.
- Cú pháp nhập công thức (dấu `;`, số `1,5` trong công thức) đã theo locale, không đổi.

## Agent đã chọn, PIC cần xác nhận

- **Cách đưa locale vào GridCraft** (quyết định chung cho cả ba change locale): agent chọn chép
  mã nguồn `gridcraft-core` ở đúng bản đang ghim vào repo, khai `[patch]` trong `Cargo.toml` gốc và
  thêm một điểm đặt quy ước locale cho luồng tính. Nguồn gốc ghi ở `third_party/gridcraft/sources.json`
  và `ATTRIBUTION.md`, giấy phép MIT như hiện nay. Cách khác: gửi bản sửa lên GridCraft rồi nâng bản
  ghim. Cách này không cần giữ bản sao, nhưng phụ thuộc thời gian bên ngoài.
- Ở vi-VN, văn bản viết kiểu Mỹ (`"8.5"`, `"1,234.5"`) không còn là số. Cách khác: thử vi-VN trước,
  không được thì thử en-US. Agent không chọn cách này vì `"1,234"` và `"03/04/2026"` đọc được theo cả
  hai kiểu, nên kết quả sẽ lẫn lộn.
- Đổi locale dữ liệu làm công thức có ép kiểu văn bản đổi kết quả, giống Excel khi đổi locale hệ
  thống. Giá trị lưu trong ô không đổi.
- Locale dùng để ép kiểu là locale dữ liệu đang dùng (`data.setLocale`), cùng nguồn PR #91 dùng.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `core/value-model`: requirement "Coercion to number" nói rõ gồm cả ngày, giờ và thêm scenario
  vi-VN, en-US, ISO, điều kiện `COUNTIF` và đổi locale.

## Impact

- Thư viện: bản vá `gridcraft-core` (`parse.rs`: `parse_plain`, `parse_date`, `parse_number_text_in`,
  `parse_input`; `DATEVALUE` đọc qua `parse_input`, điều kiện `COUNTIF` qua `parse_number_text`)
  nằm trong repo; `Cargo.toml` gốc thêm `[patch."https://github.com/storytold/gridcraft"]`;
  `Cargo.lock`; `third_party/gridcraft/sources.json`, `ATTRIBUTION.md`, có thể `licences.toml`,
  `layers.toml`, `reachability.toml` nếu `cargo xtask` đòi.
- `crates/engine/src/calculation.rs` (luồng `vietcell-calculate`), `cmd/whatif_solver.rs`,
  `calc_vn.rs`: đặt quy ước locale trước khi tính.
- `crates/engine/src/cmd/data_locale.rs`: tính lại sau khi đổi locale.
- Build wasm phải vẫn đạt.
