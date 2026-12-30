# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Gộp ô** xoá dữ liệu của các ô bị gộp mà không báo gì
(RT-EDIT-17, mức Trung bình; ảnh hưởng TC_HOME_02). Tái hiện (`qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-17.txt`):
A1 = `a`, B1 = `b`, A2 = `c`; chọn A1:B2; `home.mergeCells`. Lệnh trả `done`, không có cảnh báo; `b` và
`c` mất. Người dùng chỉ biết khi nhìn lại dữ liệu.

Spec `engine/command-registry`, requirement "Results report warnings and unsupported outcomes",
scenario "Import loses data": lệnh hoàn tất nhưng không giữ được một phần đầu vào thì kết quả SHALL là
thành công kèm cảnh báo, nêu rõ phần bị ảnh hưởng.

Nguyên nhân: `crates/engine/src/cmd/format_extra.rs::clear_non_top_left_cells` xoá nội dung mọi ô
không trống ngoài ô trên cùng bên trái nhưng không trả về đã xoá ô nào. Ba lệnh `merge_cells`
(`home.mergeCells`), `merge_across` (`home.mergeAcross`) và `merge_center` (`home.mergeCenter`) gọi hàm
này rồi trả `Outcome::done_with(warnings)`; `warnings` chỉ chứa cảnh báo "Đã hấp thụ vùng ô gộp sẵn có",
không có cảnh báo mất dữ liệu.

App: VietCell. Mã lỗi: RT-EDIT-17. PIC: HuyNV99. Nhánh: `fix-merge-cells-warns-data-loss`.

## What Changes

- Ba lệnh gộp ô (`home.mergeCells`, `home.mergeAcross`, `home.mergeCenter`) vẫn chỉ giữ giá trị ô trên
  cùng bên trái như hiện nay, nhưng khi có ô khác bị xoá giá trị (hoặc công thức), kết quả là **thành
  công kèm cảnh báo** bằng tiếng Việt, nêu địa chỉ các ô đã bị xoá giá trị.
- Không có ô nào bị xoá giá trị: kết quả như cũ (thành công, không cảnh báo mất dữ liệu).
- Một lần hoàn tác vẫn trả lại mọi giá trị đã xoá (như hiện nay).

Không **BREAKING**: lệnh vẫn thành công; chỉ thêm cảnh báo.

## Không làm

- Bỏ gộp (`home.unmergeCells`) không khôi phục giá trị đã xoá khi gộp; muốn lấy lại thì hoàn tác.
- Hộp thoại xác nhận trước khi gộp trên giao diện (xem mục dưới).

## Agent đã chọn, PIC cần xác nhận

- **Báo sau** (thành công kèm cảnh báo, hoàn tác được) thay vì **hỏi trước** (hộp thoại OK/Huỷ trên giao
  diện) hay **từ chối** khi có dữ liệu trừ khi gọi với tham số xác nhận. Cách "báo sau" đúng với
  requirement của registry và giữ nguyên scenario "Merge cells keeps only the top-left value" của change
  `add-merge-alignment-and-borders`; hai cách kia đổi hành vi đã duyệt của lệnh.
- Cảnh báo liệt kê từng ô bị xoá; nếu quá nhiều ô thì nêu vài ô đầu và tổng số ô (ví dụ "B1, A2, … (120
  ô)").
- Ô chỉ có định dạng (không có giá trị, công thức) không tính là mất dữ liệu.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `engine/command-registry`: requirement "Results report warnings and unsupported outcomes" thêm
  scenario gộp ô có dữ liệu báo các ô bị xoá giá trị.

## Impact

- `crates/engine/src/cmd/format_extra.rs` (`clear_non_top_left_cells`, `merge_cells`, `merge_across`,
  `merge_center`); thêm một chuỗi vi-VN trong `crates/i18n/locales/vi-VN.toml`.
- Không đổi định dạng tệp, không đổi tham số lệnh.
