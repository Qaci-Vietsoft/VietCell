# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy lệnh **Tuỳ chọn tính toán** báo "Tính lặp: Bật" nhưng vòng
tham chiếu vẫn ra `#CALC!`, và XLSX không ghi thiết lập tính lặp (RT-CALC-09, mức Trung bình; ảnh
hưởng TC_FORM_05). Tái hiện (`qa/retest-2026-12-21/cong-thuc.md`, mục CALC-09, ca C-07):

```
file.new
formulas.calculationOptions iterative=true maxIterations=100 maxChange=0.001
cell.set cell=A1 text="=1+B1*0,5"
cell.set cell=B1 text="=A1"
cell.set cell=C1 text="=C1+1"
formula.recalculate
file.saveAs path=s14.xlsx
```

Lệnh trả "Tính lặp: Bật (tối đa 100 lần, sai số 0.001)" nhưng A1, B1, C1 đều là `#CALC!`. Tệp XLSX
chỉ có `<calcPr calcId="124519" fullCalcOnLoad="1"/>`.

Spec `calc/dependency-recalculation`, requirement "Iterative calculation makes deliberate cycles
usable", yêu cầu một thiết lập của sổ cho phép tính lặp. Nguyên nhân có hai phần:

- `crates/engine/src/cmd/auditing.rs::calculation_options` chỉ ghi thiết lập vào `AUDITING_STATE`
  (biến thread-local của lệnh kiểm tra công thức) rồi báo lại. Không chỗ nào đọc biến đó.
  `crates/engine/src/calculation.rs::recalculate` dựng sổ tạm `gridcraft_model::Workbook` để tính
  nhưng không đặt `calc.iterative`, `max_iterations`, `max_change`. Thư viện tính `gridcraft-calc` đã
  hỗ trợ tính lặp (`recalc.rs`, `PassHost::iterate_loops`), nên luôn chạy ở chế độ tắt.
- Thiết lập không có trong `vietcell_model::Workbook` và `vietcell_io::FileWorkbook`. Vì vậy nó không
  được lưu hay đọc XLSX (`crates/io/src/spreadsheet.rs::write`, `crates/io/src/package.rs`), không có
  trong bản tự lưu và không đi theo hoàn tác.

`docs/formulas.md` cũng ghi thiết lập tính lặp "not integrated".

App: VietCell. Mã lỗi: RT-CALC-09. PIC: HuyNV99. Nhánh: `fix-iterative-calculation`.

## What Changes

- Thiết lập tính lặp (bật/tắt, số lần tối đa, sai số tối đa) thành trường của `Workbook`, mặc định
  tắt, 100 lần, 0,001. Nó đi theo hoàn tác, bản tự lưu, lưu và mở XLSX.
- `formulas.calculationOptions` đọc và ghi thiết lập trên sổ thay vì biến thread-local. Mỗi lần tính
  lại, `recalculate` truyền thiết lập này cho `gridcraft-calc`.
- XLSX: khi bật thì ghi `iterate="1"`, `iterateCount`, `iterateDelta` vào `calcPr`; khi mở thì đọc
  lại các thuộc tính này.
- `formulas.calculationOptions` từ chối giá trị sai (`maxIterations` ngoài 1–32767, `maxChange` ≤ 0,
  `iterative` không phải true/false) thay vì bỏ qua rồi vẫn báo thiết lập.
- `formulas.calculationOptions` chỉ đổi những tham số được nêu. Gọi không tham số chỉ báo thiết lập
  hiện tại. Hiện nay giá trị mặc định khai báo (100, 0.001, `automatic`) ghi đè thiết lập cũ, kể cả
  đưa sổ đang tính thủ công về tự động.
- Sửa `docs/formulas.md` (bỏ "iterative calculation settings … not integrated").

Không **BREAKING**: sổ mới và tệp không có `iterate` vẫn tắt tính lặp như hiện nay.

Ngoài phạm vi:

- Báo giới hạn nào đã dừng vòng lặp ("result says so" trong hai scenario sẵn có của requirement).
  `gridcraft-calc` không công khai số lượt lặp hay lý do dừng: `iterate_loops` là `pub(super)`, chỉ
  in ra khi bật `GRIDCRAFT_PROFILE`. Việc này cần sửa thư viện. Đề nghị PIC ghi thành lỗi hoặc việc
  riêng.
- `maxChange=0,001` (dấu phẩy thập phân vi-VN) bị CLI từ chối. Đây là lỗi đọc số chung của CLI (ghi
  chú C-08).
- Tính lặp trong ODS và XLS.

## Agent đã chọn, PIC cần xác nhận

- Thêm requirement mới (ADDED) thay vì sửa requirement sẵn có. Lý do: hai scenario sẵn có đòi báo lý
  do dừng, mà change này chưa làm được (xem Ngoài phạm vi).
- VietCell tính lại toàn sổ sau mỗi lệnh, bắt đầu từ giá trị đã lưu. Vì vậy vòng không hội tụ (như
  `=C1+1`) tăng thêm tối đa `maxIterations` sau mỗi lần tính lại, kể cả khi sửa ô không liên quan.
  Excel chỉ tính lại vòng khi nó bị đánh dấu cần tính. Change này chấp nhận khác biệt đó.
- Số lần và sai số vẫn được giữ khi tắt tính lặp. XLSX chỉ ghi `iterate*` khi bật.
- Giá trị thiết lập sai làm lệnh thất bại, không ghi gì.
- `mode` cũng chỉ đổi khi được nêu. Đây là đổi hành vi: kịch bản gọi `calculationOptions iterative=true`
  trên sổ thủ công không còn chuyển sổ về tự động.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `calc/dependency-recalculation`: thêm requirement "Thiết lập tính lặp là thiết lập của sổ và được
  áp dụng khi tính": áp dụng khi tính, tắt lại, lưu/mở XLSX, hoàn tác, từ chối giá trị sai.

## Impact

- `crates/model/src/workbook.rs`: trường thiết lập tính lặp.
- `crates/engine/src/calculation.rs::recalculate`: đặt `shadow.calc`.
- `crates/engine/src/cmd/auditing.rs`: `calculation_options`, bỏ `CalcOptions` khỏi
  `AUDITING_STATE`.
- `crates/engine/src/cmd/file.rs` (`export_book`, `import_book`),
  `crates/engine/src/io/autosave/snapshot.rs`.
- `crates/io/src/lib.rs` (`FileWorkbook`), `spreadsheet.rs` (ghi, đọc), `package.rs` (đọc `calcPr`),
  và mọi chỗ dựng `FileWorkbook`: `text.rs`, `ods.rs`, `foreign.rs`, `crates/io/tests/exchange.rs`.
- `docs/formulas.md`.
