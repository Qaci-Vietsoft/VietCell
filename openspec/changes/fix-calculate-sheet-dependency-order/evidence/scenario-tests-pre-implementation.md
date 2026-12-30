# Bằng chứng kiểm thử kịch bản trước khi cài đặt — `fix-calculate-sheet-dependency-order` (RT-CALC-05)

- Ngày: 2026-12-28 (lần chạy lại cuối cùng sau `cargo fmt` kết thúc sau nửa đêm, tức 2026-12-29 giờ máy).
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: **bằng chứng tạm thời do agent tạo (provisional)**. Đây không phải QA đã được chấp nhận;
  chưa có người duyệt. Tài liệu này không thay thế phê duyệt G1 của con người cho proposal/delta,
  không phải kết quả kiểm thử của người dùng, không phải G2/G3/G4.
- Bản mã được kiểm thử: nhánh `fix-calculate-sheet-dependency-order`, HEAD `771d82db5d9759990d310df021c6c2d2d914c125`
  (chưa có bản sửa; mã sản phẩm chưa thay đổi so với commit đề xuất).

## Đầu vào (chỉ spec)

| Tệp | sha256 |
| --- | --- |
| `openspec/changes/fix-calculate-sheet-dependency-order/proposal.md` | `4bb897cbe2a06d77473c486b8d4577300eecfecf282d363e129161d9375ae9e3` |
| `openspec/changes/fix-calculate-sheet-dependency-order/specs/calc/dependency-recalculation/spec.md` | `b122a7b76e64bce4db29cfbcf9a4d962aa0d928625b528431f37de434b2a6d30` |

## Những gì đã đọc / không đọc

Đã đọc (chỉ để biết cách điều khiển phiên):

- Hai tệp spec ở trên.
- Các test có sẵn: `crates/engine/tests/formulas.rs` (dòng 1–80, 255–290, 330–430: helper `session`/`set`/`book`/
  `value`, cách dùng `formula.calculationMode`, `formula.recalculate`, `sheet.add`, cờ
  `CellContent::Formula { dirty, .. }`), `crates/engine/tests/auditing_scenarios.rs` (dòng 1–60, 80–92,
  220–280: helper, `sheet.add`/`sheet.activate`), `crates/engine/tests/support/mod.rs` (phần đầu).
- Kết quả `grep` tên lệnh `calculateSheet`, `calculationMode`, `formula.recalculate`, `stale`, `sheet.*` trong
  `crates/engine/tests/*.rs` và trong `crates/` (chỉ dòng chứa tên lệnh).
- Siêu dữ liệu đăng ký lệnh: `crates/engine/src/cmd/auditing.rs` dòng 1640–1662 (khối đăng ký: id
  `formulas.calculateSheet`, không tham số, `needs_selection`, `Undo::Undoable`). **Không** đọc thân hàm
  `calculate_sheet`, `build_shadow_workbook` hay bộ tính toán.
- `grep` chữ ký công khai `Workbook::sheets` / `Workbook::sheet_named` trong `crates/model/src/workbook.rs`.
- Cấu hình lint: `Cargo.toml` (workspace lints), `clippy.toml`, mục `[lints]` của `crates/engine/Cargo.toml`.

Không đọc: `design.md`, `tasks.md`, lịch sử git của mã sản phẩm, phần cài đặt lệnh tính trang tính hoặc
engine tính toán.

## Tệp test

- `crates/engine/tests/calculate_sheet_scenarios.rs` — sha256 (sau `cargo fmt`, bản cuối):
  `998d21d207b1a11b78ad5b05c8b21344edabd266334ac780a9afc794d8e20535` (470 dòng).
- Trang tính mặc định là `Trang 1`; trang thứ hai do test thêm là `Trang 2`. Trạng thái "cũ" (stale) đọc qua
  trường công khai `CellContent::Formula { dirty, .. }` (engine có công khai nên không cần bỏ qua).
- Mọi test chuỗi đều nhập công thức ở chế độ tự động, chuyển sang thủ công, sửa ô đầu vào, rồi **khẳng định
  trạng thái cũ trước khi tính** (giá trị chưa đổi) để chắc kết quả sau đến từ lệnh tính trang tính.

## Ánh xạ scenario → test

| Scenario / yêu cầu | Test |
| --- | --- |
| Delta "Calculating one sheet evaluates its chains in order": A1=1, B1=A1*10, C1=B1+1, thủ công, A1:=3, tính trang → B1=30, C1=31, không còn stale | `scenario_calculate_sheet_evaluates_two_link_chain_in_order` |
| Cùng scenario, chuỗi dài 6 công thức, đặt ngược thứ tự địa chỉ (F1→E1→D1→C1→B1→A1→A2) và nhập mắt xích cuối trước | `scenario_calculate_sheet_long_chain_entered_out_of_dependency_order` |
| Cùng scenario, chuỗi zig-zag qua hàng và cột (C4→A1→B2→A3→D1), không khớp thứ tự hàng hay cột | `scenario_calculate_sheet_zigzag_chain_across_rows_and_columns` |
| Cùng scenario, tổng vùng phụ thuộc chuỗi: Bi=Ai*2, C1=SUM(B1:B5), D1=C1+1 | `scenario_calculate_sheet_range_aggregate_over_dependent_formulas` |
| "formulas on other sheets keep the values they had" + proposal "trang đang chọn đọc công thức trang khác bằng giá trị đã lưu" (tính `Trang 1`) | `scenario_calculate_sheet_leaves_other_sheets_and_reads_their_stored_values` |
| Như trên nhưng trang đang chọn là `Trang 2` (đọc `'Trang 1'!B1` bằng giá trị cũ đã lưu 10; `Trang 1` giữ nguyên) | `scenario_calculate_second_sheet_only_uses_stored_values_of_first_sheet` |
| **Suy ra** (không ghi trực tiếp trong scenario mới) từ yêu cầu gốc "in manual mode SHALL report that values are stale until a recalculation is requested": công thức trang khác chưa được tính vẫn được báo stale | `derived_other_sheet_formulas_remain_stale_after_calculating_active_sheet` |
| Đối chứng: F9 (`formula.recalculate`) cho kết quả mới hoàn toàn trên mọi trang, giữ chế độ thủ công | `control_full_recalculation_gives_fresh_results_everywhere`, `control_full_recalculation_on_single_sheet_chain` |

Ngoài phạm vi kiểm thử tự động (ghi chú):

- `NOW()`/`TODAY()` dùng cùng đồng hồ với tính lại toàn bộ (proposal): không kiểm thử được tất định qua API
  công khai của phiên; không có test.
- Mảng động tràn và hàm tiếng Việt mở rộng trong lệnh tính một trang: proposal ghi "Không làm"; không có test.

## Kết quả trên mã chưa sửa

Lệnh: `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy cargo test -p vietcell-engine --test calculate_sheet_scenarios`

Kết quả: `test result: FAILED. 3 passed; 6 failed` (chạy hai lần: trước và sau `cargo fmt`, kết quả giống nhau).
Các test chuỗi thất bại đúng như dự kiến (lỗi RT-CALC-05). Mỗi test dừng ở khẳng định đầu tiên sai; mắt xích
đầu (đọc trực tiếp ô hằng) đã đúng, mắt xích thứ hai trở đi giữ giá trị cũ.

| Test | Kết quả | Mong đợi | Quan sát (khẳng định sai đầu tiên) |
| --- | --- | --- | --- |
| `scenario_calculate_sheet_evaluates_two_link_chain_in_order` | FAILED | C1 = 31 | C1 = 11 (B1 = 30 đã đúng) — trùng mô tả lỗi `3; 30; 11` |
| `scenario_calculate_sheet_long_chain_entered_out_of_dependency_order` | FAILED | D1 = 9 | D1 = 3 (E1 = 8 đã đúng) |
| `scenario_calculate_sheet_zigzag_chain_across_rows_and_columns` | FAILED | B2 = 21 | B2 = 11 (A1 = 20 đã đúng) |
| `scenario_calculate_sheet_range_aggregate_over_dependent_formulas` | FAILED | C1 = 300 | C1 = 30 (B1..B5 = 20..100 đã đúng) |
| `scenario_calculate_sheet_leaves_other_sheets_and_reads_their_stored_values` | FAILED | `Trang 1`!D1 = 132 | D1 = 112 (B1 = 30, C1 = 102 đã đúng); phần "trang khác giữ giá trị" chưa được tới |
| `scenario_calculate_second_sheet_only_uses_stored_values_of_first_sheet` | FAILED | `Trang 2`!C1 = 17 | C1 = 13 (A1 = 6, B1 = 11 đã đúng) |
| `derived_other_sheet_formulas_remain_stale_after_calculating_active_sheet` | ok | `Trang 2`!A1 vẫn stale | đúng (bảo vệ hồi quy) |
| `control_full_recalculation_gives_fresh_results_everywhere` | ok | F9 cho giá trị mới mọi trang | đúng |
| `control_full_recalculation_on_single_sheet_chain` | ok | F9 cho `3; 30; 31` | đúng |

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine`: chạy xong; chỉ định dạng lại tệp test mới. `git status --short` sau đó chỉ có
  tệp test mới (không tệp nào khác bị đổi). `cargo fmt -p vietcell-engine --check`: exit 0.
- `CARGO_TARGET_DIR=… cargo clippy -p vietcell-engine --tests -- -D warnings`: exit 0, không cảnh báo.
- Tệp test không chứa thuộc tính `#[allow(...)]`; dùng `#![cfg(test)]` để áp dụng miễn trừ trong `clippy.toml`.
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`.

## Quy tắc cho agent cài đặt

Agent cài đặt **không được sửa, xóa, đổi tên, bỏ qua (`#[ignore]`) hay vô hiệu hóa** bất kỳ test nào trong
`crates/engine/tests/calculate_sheet_scenarios.rs`. Nếu cho rằng một test sai so với spec đã duyệt, phải báo lại
để người/agent kiểm thử độc lập xem xét; sha256 ở trên dùng để phát hiện thay đổi. Sau khi cài đặt, agent kiểm
thử độc lập sẽ kiểm chứng lại trên bản đã build.

Không commit, không push.
