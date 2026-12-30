# Proposal

## Why

Tên định nghĩa gõ bằng tham chiếu không kèm tên trang (`=$A$1:$A$3`) được lưu đúng như vậy, nên
không rõ tham chiếu thuộc trang nào. Ba lỗi cùng gốc:

- RT-CALC-17 (Trung bình; ảnh hưởng TC_FORM_03): đang ở `Trang 1`, `formula.defineName name=Unq
  definition="=$A$1:$A$3"`, thêm trang `S2`, trên `S2` nhập `=SUM(Unq)` ra `#CALC!`.
  `formulas.listNames` hiện `=$A$1:$A$3`, XLSX ghi `<definedName name="Unq">$A$1:$A$3</definedName>`
  không kèm trang. Tái hiện ở `qa/retest-2026-12-21/cong-thuc.md` (mục CALC-17, ca R-15).
- QA-CALC04-01 (Trung bình): tên `Unq` như trên không dời khi chèn hàng trên `Trang 1`; `=SUM(Unq)` âm
  thầm đổi từ 60 thành 12. Tái hiện ở
  `openspec/changes/fix-defined-names-on-row-column-edit/test-report.md` (mục 5).
- QA-CP-01 (Trung bình): tên `Ten` = `=$A$1` không đi theo khi cắt A1 dán sang E5; `=SUM(Ten)` âm thầm
  đổi từ 1 thành 0. Tái hiện ở `openspec/changes/fix-cut-paste-moves-cells/test-report.md` (mục 4).

Tên có kèm tên trang thì đều đúng: tính được ở trang khác, dời khi chèn hàng, đi theo khi cắt dán.

Nguyên nhân gốc nằm trong mã VietCell: `crates/engine/src/cmd/names.rs::define`. Khi định nghĩa lấy
từ vùng chọn, hàm tự thêm tên trang (`quote_sheet(&selection.sheet)`). Khi người dùng gõ định nghĩa,
hàm chỉ đổi cú pháp (`calculation::parse_entry`) rồi lưu nguyên, không gắn trang. Spec
`model/defined-names-and-tables` chưa nói tham chiếu không kèm trang trong định nghĩa thuộc trang nào.

App: VietCell. Mã lỗi: RT-CALC-17, QA-CALC04-01, QA-CP-01. PIC: HuyNV99. Nhánh: `fix-defined-name-sheet-binding`.

## What Changes

- Khi định nghĩa hoặc thay định nghĩa một tên bằng văn bản gõ vào (`formula.defineName` có
  `definition`, cả từ hộp thoại Tên định nghĩa), mọi tham chiếu ô/vùng không kèm trang trong định nghĩa
  được gắn tên trang trước khi lưu, như cách định nghĩa từ vùng chọn đang làm.
- Tham chiếu đã có tên trang, hằng số, tên khác, tham số `LAMBDA` không đổi.
- Danh sách tên, XLSX và các lệnh chèn/xoá hàng cột, cắt dán thấy định nghĩa đã gắn trang.

Không **BREAKING** với tên định nghĩa từ vùng chọn hoặc đã kèm trang.

Ngoài phạm vi: tên không kèm trang **đã có** trong sổ (tạo trước change này hoặc mở từ tệp của phần
mềm khác) giữ nguyên hành vi hiện nay; tên có tham chiếu tương đối vẫn bị từ chối như cũ; cờ "hỏng"
trong danh sách tên (QA-CALC04-02).

## Agent đã chọn, PIC cần xác nhận

- Gắn tên trang khi định nghĩa (như Excel), thay vì từ chối định nghĩa không kèm trang hoặc chỉ ghi
  hành vi hiện tại vào spec. Đây là hướng thứ nhất QA-CALC04-01 đề xuất.
- **Trang được gắn**: tên phạm vi sổ tính gắn trang đang hoạt động; tên phạm vi một trang gắn chính
  trang đó (giữ đúng kết quả hiện nay: QA thấy tên `UnqT2` phạm vi `Trang 2` đang tính theo `Trang 2`).
  Cách khác: luôn gắn trang đang hoạt động như Excel, kể cả tên phạm vi trang khác.
- Không tự gắn trang cho tên cũ khi mở tệp, vì không biết người tạo muốn trang nào.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/defined-names-and-tables`: thêm requirement gắn tên trang cho tham chiếu không kèm trang trong
  định nghĩa gõ vào.

## Impact

- `crates/engine/src/cmd/names.rs::define`: sau `parse_entry`, phân tích bằng `gridcraft_formula::parse_name`,
  đổi `SheetSel::Current` thành tên trang, in lại (cùng cách `cmd/clipboard.rs` làm khi dán sang trang khác).
- Không đổi GridCraft, XLSX hay lệnh chèn/xoá, cắt dán.
