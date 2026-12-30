# Design

## Bối cảnh

Bộ tính của VietCell là GridCraft ghim ở `0f2589b`, lấy qua git. Mọi chỗ ép văn bản thành số nằm
trong `gridcraft-core/src/parse.rs`:

- `parse_number_text` / `parse_number_text_in`: phép tính (`Value::to_number_in`), `VALUE`, điều
  kiện `COUNTIF`/`SUMIF` (`gridcraft-functions/src/criteria.rs`).
- `parse_input`: `DATEVALUE`, `TIMEVALUE` (`gridcraft-functions/src/date.rs::parsed_text`).
- Bên trong: `parse_plain` cố định `.` thập phân, `,` nhóm, `$`; `parse_date` thử `yyyy-mm-dd` rồi
  `m/d/yyyy`.

`Ctx` và `Calc` không mang locale. Thay chữ ký `to_number_in(sys)` ở mọi nơi gọi trong
`gridcraft-functions` và `gridcraft-calc` thì phải vá ba crate, khó giữ đồng bộ với bản gốc.

## Quyết định

### Bản vá GridCraft (nền chung cho ba change locale)

- Chép nguyên `crates/core` của GridCraft ở bản `0f2589b` vào repo (đề xuất
  `third_party/gridcraft/crates/core`, cạnh giấy phép đã có). `Cargo.toml` gốc thêm:

  ```toml
  [patch."https://github.com/storytold/gridcraft"]
  gridcraft-core = { path = "third_party/gridcraft/crates/core" }
  ```

  Mọi crate GridCraft khác vẫn lấy từ git và tự dùng bản vá này.
- Commit đầu tiên chỉ chép nguyên mã (kiểm SHA-256 với bản gốc, ghi vào `sources.json`). Các commit
  sau mới sửa, để người duyệt thấy đúng phần vá.
- Thêm module `locale` trong bản vá: một `thread_local!` giữ quy ước đang dùng (dấu thập phân, dấu
  nhóm, thứ tự ngày) và một guard `with_conventions(conv, || ...)` đặt rồi trả lại giá trị cũ.
  Mặc định là en-US như bản gốc, nên test của GridCraft và mọi chỗ chưa đặt giữ hành vi cũ.
- Không phụ thuộc ngược vào `vietcell-core`: bản vá chỉ nhận hai ký tự và một thứ tự ngày.

Thread-local thay cho biến toàn cục vì nhiều sổ có thể tính cùng lúc với locale khác nhau. Luồng
`vietcell-calculate` được tạo mới cho mỗi lần tính, nên guard đặt ngay đầu luồng.

### Đọc số và ngày

- `parse_plain` dùng dấu thập phân và dấu nhóm của quy ước. Dấu nhóm phải ngăn nhóm đúng ba chữ số,
  như `vietcell_core::coerce` đang làm, nên `"1.2.3"` không phải số và `"1,234"` ở vi-VN là 1,234.
- Ký hiệu tiền `$` giữ như bản gốc ở en-US. Ở vi-VN không thêm `₫` (ngoài phạm vi).
- `parse_date`: giữ `yyyy-mm-dd`/`yyyy/mm/dd` ở mọi locale; dạng ba số ngắn đọc theo thứ tự của quy
  ước (vi-VN `d/m/yyyy`, en-US `m/d/yyyy`). Không thử thứ tự thứ hai khi thứ tự đầu thất bại.
- Phần giờ (`parse_time`) không đổi; giây thập phân dùng dấu thập phân của quy ước.

### Phía VietCell

- `crates/engine/src/calculation.rs`: lấy locale dữ liệu của phiên (cùng chỗ PR #91 đọc), đổi sang
  quy ước của bản vá, đặt guard trong closure của luồng `vietcell-calculate` bao cả `recalc_all` và
  `calc_vn::resolve`.
- `cmd/whatif_solver.rs` (tạo `Calc` riêng) đặt cùng guard.
- `cmd/data_locale.rs`: sau khi đổi locale, đánh dấu cần tính lại toàn bộ để công thức đọc theo
  locale mới. Không tạo bước hoàn tác mới (giữ đúng ghi chú đầu tệp).

## Rủi ro

- Ở vi-VN, công thức đang dựa vào `"8.5"` hay ngày `m/d/yyyy` dạng văn bản sẽ đổi kết quả. Ghi vào
  ghi chú phát hành.
- Hiện nay `=(""&1,5)+0` ra 1,5 vì `&` in `1.5` và phép cộng đọc kiểu Mỹ. Change này làm phép cộng
  đọc kiểu Việt nên kết quả thành `#VALUE!` cho đến khi `fix-number-to-text-locale` (RT-CALC-12) làm
  `&` in `1,5`. Hai change nên vào cùng một bản phát hành.
- Bản vá phải theo khi nâng bản ghim GridCraft. Giữ phần vá nhỏ, có test riêng trong bản vá.
- `cargo xtask assets`/`layers`/`reachability` có thể cần khai đường dẫn mới; build wasm phải đạt.
