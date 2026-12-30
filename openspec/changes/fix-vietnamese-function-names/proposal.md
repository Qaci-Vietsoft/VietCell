# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy lệnh **Công thức → Hàm Việt Nam** (`formulas.vnFunction`) liệt kê
một bộ hàm khác với tài liệu và các hàm đó không dùng được trong ô (RT-CALC-08, mức Trung bình; ảnh hưởng
TC_FORM_02). Tái hiện (`qa/retest-2026-12-21/cong-thuc.md`, mục CALC-08): `run formulas.vnFunction --json`
trả `DOCSO(số)`, `BODAU`, `TACHTEN`, `TACHHO`, `THUETNCN`; `cell.set cell=C1 text="=DOCSO(1250000)"` cho
`#NAME?`; `function=DOCSO` bị từ chối, chỉ `docso` (chữ thường) được nhận; kết quả `docso` ("… đồng") khác
`VN.WORDS`. Hướng dẫn sử dụng §7 nói chèn các hàm `VN.*` "nhanh ở Công thức → Hàm Việt Nam", nhưng lệnh
này không có cách nào chèn `VN.*`.

Nguyên nhân: lệnh và menu là mã cũ mang sang từ GridCraft, tự tính kết quả bằng các hàm riêng, không dùng
danh mục hàm của bộ tính toán:

- `crates/engine/src/cmd/auditing.rs::vn_function` cùng danh sách lựa chọn `VN_FUNCTION`
  (`list`, `docso`, `bodau`, `tachten`, `tachho`, `thuetncn`) và các hàm phụ `spell_number_vi`,
  `strip_vietnamese_diacritics`, `calc_vn_pit`.
- Menu "Hàm Việt Nam" trong `crates/ui/src/gridcraft/ribbon.rs` liệt kê DOCSO, BODAU, TACHTEN, THUETNCN
  và chạy lệnh trên mà không có đầu vào.
- Các hàm Việt Nam thật của bộ tính toán là `VN.WORDS`, `VN.NAME`, `VN.LUNAR`, `VN.SOLAR`
  (`crates/engine/src/calc_vn.rs::CATALOGUE`). `=DOCSO(…)` ra `#NAME?` là **đúng**: theo
  `docs/vietnamese-functions.md` và `crates/functions/src/spec.rs`, hàm mở rộng không có tiền tố `VN.` bị
  từ chối.

Spec `calc/function-registry`, requirement "Every function is declared in one registry": danh mục hàm là
nguồn duy nhất mà giao diện, dòng lệnh và giao diện tác tử đọc. Lệnh này vi phạm điều đó.

App: VietCell. Mã lỗi: RT-CALC-08. PIC: HuyNV99. Nhánh: `fix-vietnamese-function-names`.

## What Changes

- `formulas.vnFunction` lấy danh sách từ danh mục hàm `VN.*`: mặc định (`function=list`) trả đúng
  `VN.WORDS`, `VN.NAME`, `VN.LUNAR`, `VN.SOLAR`, mỗi hàm kèm cú pháp và mô tả tiếng Việt.
- `function=<tên>` nhận tên `VN.*` không phân biệt hoa thường và trả cú pháp, mô tả, một công thức ví
  dụ của hàm đó; không ghi gì vào sổ tính (lệnh vẫn chỉ xem). Tên ngoài danh mục (`DOCSO`, `BODAU`…) bị
  từ chối, thông báo nêu bốn hàm `VN.*`.
- Bỏ tham số `input` và các phép tính riêng DOCSO, BODAU, TACHTEN, TACHHO, THUETNCN của lệnh.
- Menu **Công thức → Hàm Việt Nam** liệt kê bốn hàm `VN.*` (tên và mô tả tiếng Việt). Chọn một hàm mở hộp
  thoại **Chèn hàm** (`formula.insertFunction`) với sẵn `VN.WORDS()`; xác nhận thì ghi công thức vào ô
  hiện hành như chèn hàm thông thường (một bước hoàn tác).
- Thêm mô tả tiếng Việt còn thiếu cho `VN.SOLAR`.
- Bỏ hai cảnh báo ⚠️ về tên cũ trong hướng dẫn sử dụng (bảng tab Công thức và §7).

**BREAKING** (nhỏ): script gọi `formulas.vnFunction function=docso|bodau|tachten|tachho|thuetncn` hoặc
truyền `input` sẽ bị từ chối. Các phép tính đó chưa từng dùng được trong ô.

## Không làm

- Không thêm `DOCSO`, `TACHTEN`… làm bí danh: trái quy tắc tiền tố `VN.`.
- Không thêm hàm mới `VN.*` cho bỏ dấu (BODAU) hay thuế thu nhập cá nhân (THUETNCN); nếu cần thì change
  riêng. Tách họ/tên (TACHHO/TACHTEN) đã có ở `VN.NAME` với tham số phần.
- Không đổi cách tính của `VN.WORDS`, `VN.NAME`, `VN.LUNAR`, `VN.SOLAR`.

## Agent đã chọn, PIC cần xác nhận

- Bỏ hẳn BODAU và THUETNCN khỏi lệnh (chưa có hàm `VN.*` tương ứng), thay vì giữ lại như máy tính riêng.
- Chọn hàm trong menu **mở hộp thoại Chèn hàm có sẵn tên hàm**, thay vì ghi thẳng `=VN.WORDS()` vào ô
  (công thức thiếu đối số sẽ ra lỗi ngay).
- `formulas.vnFunction` vẫn là lệnh chỉ xem; chèn công thức bằng dòng lệnh dùng `formula.insertFunction`
  đã có.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `calc/function-registry`: requirement "Every function is declared in one registry" thêm scenario danh
  sách Hàm Việt Nam lấy từ danh mục hàm, nhận tên không phân biệt hoa thường, chèn đúng hàm.

## Impact

- `crates/engine/src/cmd/auditing.rs` (`vn_function`, `VN_FUNCTION`, bỏ `spell_number_vi`,
  `read_three_digits_vi`, `strip_vietnamese_diacritics`, `calc_vn_pit` nếu không còn ai dùng).
- `crates/engine/src/function_help_vi.rs` (mô tả `VN.SOLAR`).
- `crates/ui/src/gridcraft/ribbon.rs` (menu Hàm Việt Nam), `crates/ui/src/shell.rs` (mở hộp thoại Chèn hàm
  có sẵn tên hàm), `crates/i18n/locales/vi-VN.toml` (bỏ chuỗi DOCSO/BODAU/TACHTEN/THUETNCN).
- Test UI cũ `crates/ui/tests/it/formulas_audit.rs::reaches_formulas_vn_function` (đang bấm mục BODAU)
  phải sửa theo menu mới.
- `docs/huong-dan-su-dung/README.md` (bỏ hai cảnh báo ⚠️).
