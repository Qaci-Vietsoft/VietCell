# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy hàm `SORT` xếp văn bản theo mã Unicode, không theo bảng chữ
cái tiếng Việt (RT-CALC-11, mức Trung bình; ảnh hưởng TC_DATA_02). Với A1 = `Ân`, A2 = `Dê`,
A3 = `Ăn`, `=SORT(A1:A3)` cho `Dê, Ân, Ăn`; đúng phải là `Ăn, Ân, Dê` (a < ă < â < b < … < d < đ).
Phép so sánh cũng sai cùng cách: `="Ân">"Ăn"` ra FALSE, `=SUMPRODUCT(--(A1:A7>"D"))` đếm `Ân`,
`Ăn` là lớn hơn `"D"`. Tái hiện ở `qa/retest-2026-12-21/cong-thuc.md` (mục CALC-11; ca T-03, T-06 đến
T-09, T-15, L-15).

Lệnh **Sắp xếp** (`data.sort`) đã đúng: `crates/engine/src/cmd/sort.rs` chọn
`vietcell_core::ord::VietnameseCollation` khi locale là tiếng Việt, và đợt kiểm thử ghi đạt (ca S59
trong `qa/retest-2026-12-21/chinh-sua.md`). Không sửa lệnh này.

Spec `core/value-model`, requirement "Comparison and ordering across kinds", và
`localization/text-services`, requirement "Collation orders the Vietnamese alphabet", đã yêu cầu thứ
tự văn bản theo collation của locale. Đây là lỗi cài đặt.

Nguyên nhân gốc nằm trong thư viện GridCraft ghim ở `0f2589b` (phụ thuộc git, không có mã trong
repo): `gridcraft@0f2589b crates/core/src/value.rs::compare_text` so chữ thường theo mã Unicode
(chỉ có xử lý riêng cho chữ Ả Rập). `sort_compare` (dùng cho `SORT`, `SORTBY` ở
`crates/functions/src/dynamic.rs`) và `compare` (dùng cho `=`, `<`, `>`… ở
`crates/calc/src/eval/array.rs`, và cho tra cứu) đều gọi hàm này. Bộ tính không nhận locale, nên
không dùng được `VietnameseCollation` mà VietCell đã có.

App: VietCell. Mã lỗi: RT-CALC-11. PIC: HuyNV99. Nhánh: `fix-sort-function-vietnamese-order`.

## What Changes

- Ở vi-VN, `SORT` và `SORTBY` xếp văn bản theo bảng chữ cái tiếng Việt, cùng thứ tự với lệnh
  Sắp xếp: chữ cái (ă, â sau a; đ sau d), rồi dấu thanh (ngang, huyền, hỏi, ngã, sắc, nặng), không
  phân biệt hoa thường.
- Phép so sánh văn bản `<`, `>`, `<=`, `>=` và tra cứu gần đúng (`MATCH`, `XLOOKUP` có sắp xếp) dùng
  cùng thứ tự đó, để một danh sách đã xếp bằng `SORT` tra cứu được đúng.
- Phép `=`, `<>` giữ như cũ: không phân biệt hoa thường, có phân biệt dấu.
- Locale khác giữ thứ tự hiện nay.

Phụ thuộc: dùng bản vá GridCraft và điểm đặt quy ước locale của `fix-text-coercion-follows-locale`
(RT-CALC-01). Cài đặt và merge sau change đó.

Không **BREAKING** ở en-US. Ở vi-VN, kết quả so sánh và sắp xếp văn bản có chữ ă, â, đ, ê, ô, ơ, ư
hoặc dấu thanh sẽ đổi (đúng theo tiếng Việt).

Ngoài phạm vi: thứ tự chữ có dấu ở en-US (vẫn theo mã Unicode như hiện nay); lệnh Sắp xếp, bộ lọc.

## Agent đã chọn, PIC cần xác nhận

- Sửa cả phép so sánh và tra cứu, không chỉ `SORT`/`SORTBY`, vì cùng một hàm gốc và spec đòi thứ tự
  thống nhất; chỉ sửa `SORT` thì `MATCH(...;1)` trên kết quả của `SORT` sẽ sai. Cách khác: chỉ sửa
  `SORT`, `SORTBY`.
- Thứ tự dùng đúng `VietnameseCollation` của lệnh Sắp xếp (kể cả cách xếp `f`, `j`, `w`, `z` và ký tự
  ngoài bảng), để hàm và lệnh luôn cho cùng thứ tự.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `core/value-model`: requirement "Comparison and ordering across kinds" thêm scenario `SORT`,
  `SORTBY`, phép so sánh, tra cứu ở vi-VN và en-US.

## Impact

- Bản vá `gridcraft-core` (cùng chỗ với RT-CALC-01): `compare_text` dùng hàm so văn bản do VietCell
  đặt cho luồng tính khi có; mặc định giữ nguyên.
- `crates/engine/src/calculation.rs`, `cmd/whatif_solver.rs`: đặt hàm so văn bản là
  `VietnameseCollation::text_order` khi locale dữ liệu là tiếng Việt.
