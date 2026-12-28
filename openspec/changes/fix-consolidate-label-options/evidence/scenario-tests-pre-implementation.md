# Test kịch bản trước cài đặt: fix-consolidate-label-options (RT-ANA-04)

- Ngày: 2026-12-29
- Người viết: agent kiểm thử độc lập (phiên riêng), **không** phải người.
- Trạng thái: **bằng chứng tạm của agent, chưa có người review**. Đây không phải QA đã chấp nhận,
  không phải G2/G3/G4.
- Bản thử: worktree `plan/wt-fix-consolidate-label-options`, nhánh `fix-consolidate-label-options`,
  HEAD `05892082b464265a682f5505934c5f7c82155d80`. Chưa có cài đặt sửa lỗi.

## Ghi chú về G1

`docs/process/changes.csv` ghi G1 của change này là phê duyệt chung trước của PIC qua chat ngày
2026-12-28 cho mọi proposal trong phiên. Sổ cũng ghi PIC chưa xem đúng proposal/delta này, và phê
duyệt đó không độc lập với PIC. Vì vậy bằng chứng này **không** coi delta đã có G1 riêng. Các test
viết theo văn bản proposal/delta hiện có. Nếu PIC sửa proposal hoặc delta khi duyệt, phải viết lại
test theo bản đã duyệt.

## Đầu vào (sha256)

| Tệp | sha256 |
|---|---|
| `openspec/changes/fix-consolidate-label-options/proposal.md` | `4e69f6298f8277fc0bc7b78ecb76ab2083175b66a229283581724bf35d321b66` |
| `openspec/changes/fix-consolidate-label-options/specs/analysis/data-tools/spec.md` | `58efb699234cd130caa0413cf630c5cb39b3741c2e84f79025d557ba48521ed5` |

## Đã đọc và không đọc

Đã đọc:
- proposal và delta spec nói trên;
- `crates/engine/tests/support/mod.rs` và `whatif_solver_scenarios.rs`, phần đầu
  `time_only_display_scenarios.rs`, chỉ để học cách dựng test (`Session::execute`,
  `ParamValues`, `history.undo`, `content_snapshot`/`same_content`);
- API công khai, không tệp nào chứa logic hợp nhất:
  - `crates/engine/src/cmd/outcome.rs`: kiểu `CommandOutcome`, `Outcome`, `FormattedOutcome`,
    `Warning`, và thân các hàm `is_complete`, `changed_something`, `kind`, `warnings`;
  - `crates/core/src/value.rs`: enum `Value` và chú thích của nó;
  - `crates/core/src/addr.rs`, `crates/core/src/addr/a1.rs`: API `CellAddr` (`new`, `row`,
    `column`) và các trait `Display`/`FromStr`;
  - `crates/engine/src/session/mod.rs`, `session/content.rs`: chữ ký `content`,
    `content_snapshot`, `same_content`;
- `Cargo.toml` (lints) và `clippy.toml`;
- tham số `data.consolidate`, lấy từ `vietcell-cli list --json` của bản CLI dựng sẵn
  `vietcell-cli-5150d3b.exe` (không phải HEAD): `sources` (text, bắt buộc), `destination` (cell),
  `function` (text), `byLabels`, `topRow`, `leftColumn`, `createLinks` (logical);
- `qa/retest-2026-12-21/phan-tich.md`: mục ANA-04, bảng S16–S18 và mục ANA-22;
  `qa/retest-2026-12-21/repro/phan-tich/R26.vcs`;
- `docs/process/defects.csv` (dòng RT-ANA-04, RT-ANA-22) và `docs/process/changes.csv` (dòng
  của change này).

Không đọc: `design.md`, `tasks.md`, mã sản phẩm dưới `crates/*/src` ngoài các chữ ký công khai nêu
trên, lịch sử git của sản phẩm.

Có chạy thăm dò hộp đen trên CLI dựng sẵn `vietcell-cli-5150d3b.exe` (bản của commit khác, không
phải HEAD), chỉ để chọn dữ liệu mẫu và hiểu định dạng báo cáo. Kết quả trước cài đặt ở dưới chỉ
lấy từ lần chạy test trên HEAD.

## Ánh xạ scenario → test

Tệp: `crates/engine/tests/consolidate_label_scenarios.rs`. Đích luôn là G1. Kết quả đọc trong cửa
sổ G1:L12, không giả định thứ tự liệt kê nhãn. "Báo cáo" là văn bản kết quả, các cảnh báo và trường
`about` của từng cảnh báo, định dạng theo bộ dịch tiếng Việt. Test không ràng buộc loại kết quả:
mọi dạng thành công (`is_complete`) hoặc `Partial` đều được chấp nhận, còn thất bại hay "không hỗ
trợ" thì không. Ở scenario cột trái và scenario nhãn thiếu, các cảnh báo (không tính văn bản chính)
không được nêu "Huế", vì Huế có mặt ở mọi vùng nguồn.

| Scenario / khẳng định | Test |
|---|---|
| Delta: "Consolidation by left-column labels only" (mới, RT-ANA-04) | `scenario_consolidation_by_left_column_labels_only` |
| Delta: "Consolidation by label aligns different orders" | `scenario_consolidation_by_label_aligns_different_orders` |
| Delta: "A label missing from one source is reported" | `scenario_label_missing_from_one_source_is_reported` |
| Delta: "Linked consolidation updates" | `scenario_linked_consolidation_updates` |
| Delta: "Non-numeric cells are reported, not coerced" | `scenario_non_numeric_cells_are_reported_not_coerced` |
| Proposal: `byLabels=true` đứng một mình vẫn dùng cả hàng đầu và cột trái | `proposal_by_labels_alone_uses_top_row_and_left_column` |
| Proposal: `byLabels=true topRow=true leftColumn=false` chỉ dùng hàng đầu | `proposal_top_row_only_ignores_left_column` |
| Proposal: một lần hoàn tác khôi phục (dữ liệu RT-ANA-04) | `proposal_one_undo_restores_left_column_consolidation` |

Tóm tắt kiểm tra:
- **Chỉ nhãn cột trái**: dữ liệu R26 (A1:B2, D1:E2). Mong đợi đúng ba cặp nhãn → giá trị bên phải:
  Hà Nội 100, Huế 51, Cần Thơ 9. Cửa sổ chỉ có đúng ba số, không có hàng tiêu đề, không có giá trị
  thiếu nhãn. Báo cáo nêu "Hà Nội" và "Cần Thơ".
- **Khác thứ tự**: hai vùng có hàng đầu và cột trái, nhãn Hà Nội, Đà Nẵng, Cần Thơ theo hai thứ tự
  khác nhau. Mong đợi 11, 22, 33 dưới "Doanh thu".
- **`byLabels` đứng một mình**: tiêu đề cột Q1, Q2 so với Q2, Q1 và nhãn hàng khác thứ tự. Chỉ khi
  ghép theo cả hai cạnh mới ra Hà Nội 11/22, Huế 33/44.
- **Chỉ hàng đầu**: Q1, Q2 so với Q2, Q1, mọi ô khác là số. Mong đợi Q1 = 21, 43; Q2 = 12, 34 (cột
  ghép theo tiêu đề, hàng theo vị trí) và chỉ có bốn số trong cửa sổ.
- **Nhãn thiếu**: ba vùng, Cần Thơ chỉ có ở vùng thứ hai. Mong đợi Cần Thơ 9, Huế 7, báo cáo nêu
  "Cần Thơ".
- **Liên kết**: `createLinks=true`, Hà Nội 30. Sau khi B2 đổi từ 10 thành 15, kết quả thành 35.
- **Ô không phải số**: B2="abc", hàm `average`. Mong đợi Huế 2 (loại ô chữ; nếu ép thành 0 sẽ ra 1),
  Hà Nội 3,5, báo cáo nêu vị trí "B2".
- **Hoàn tác**: lấy ảnh chụp trước, hợp nhất theo nhãn cột trái, một lần `history.undo`, nội dung
  trùng ảnh chụp.

## Kết quả trước cài đặt (HEAD 0589208)

Lệnh: `cb.sh <worktree> test -p vietcell-engine --test consolidate_label_scenarios` (wrapper có
khóa, `CARGO_TARGET_DIR` dùng chung `target/wt-impl`). Kết quả: **4 đạt, 4 lỗi**, exit 101.

| Test | Kết quả | Lý do |
|---|---|---|
| `scenario_consolidation_by_left_column_labels_only` | **FAIL** (mong đợi) | Hàng đầu bị coi là tiêu đề. Cửa sổ: H1 "100", I1 "9" (chữ), G2 Huế, H2 50, I2 1. Hà Nội, Cần Thơ mất; Huế không thành 51. Đúng như RT-ANA-04. |
| `proposal_top_row_only_ignores_left_column` | **FAIL** (mong đợi) | Cột trái vẫn bị coi là nhãn: các số 1, 3, 10, 30 thành nhãn hàng dạng chữ, Q1 và Q2 không ghép được (I2 trống). Cùng nguyên nhân: `byLabels=true` bỏ qua `topRow`/`leftColumn` nêu rõ. |
| `scenario_label_missing_from_one_source_is_reported` | **FAIL** (mong đợi) | Giá trị đúng, nhưng báo cáo chỉ có "Đã hoàn tất" và các dòng "Đã dùng mặc định", không nêu Cần Thơ. Proposal có nêu sửa phần này ("Kết quả báo các nhãn chỉ có ở một số vùng nguồn"). |
| `scenario_non_numeric_cells_are_reported_not_coerced` | **FAIL** | Giá trị đúng (Huế 2), nhưng không báo ô B2. Đây là RT-ANA-22 (đang mở), proposal này **không** nêu sửa. Xem phần "Xung đột phạm vi". |
| `scenario_consolidation_by_label_aligns_different_orders` | PASS | Hành vi hiện có, dùng làm đối chứng. |
| `proposal_by_labels_alone_uses_top_row_and_left_column` | PASS | Đối chứng tương thích ngược. |
| `scenario_linked_consolidation_updates` | PASS | Đối chứng. |
| `proposal_one_undo_restores_left_column_consolidation` | PASS | Lệnh hiện tại ghi ra dữ liệu (sai) và một lần hoàn tác khôi phục được. |

Nhật ký chạy được giữ ở thư mục nháp của phiên:
`C:\Users\VUHUY\AppData\Local\Temp\claude\s\079701148534\scratchpad\tests-ana04\test-run2.log` (lần chạy cuối, trên bản tệp có sha256 ở dưới; lần 1 trên bản trước đó cho cùng kết quả 4/4).

## Xung đột phạm vi cần quyết định

Requirement trong delta được viết lại đầy đủ (MODIFIED), nên gồm cả scenario "Non-numeric cells are
reported, not coerced". Scenario này hỏng do RT-ANA-22, mà proposal không nhắc tới. Nếu không mở rộng
phạm vi thì test này nhiều khả năng **vẫn lỗi sau cài đặt** và làm CI đỏ. Test viết đúng theo spec,
không dùng `#[ignore]` và không nới điều kiện. Điều phối viên/PIC cần chọn một trong hai: mở rộng
change này để báo ô không phải số, hoặc sửa delta/phạm vi (và báo cho agent kiểm thử viết lại test).
Bên cài đặt không được tự quyết bằng cách sửa test.

## Quan sát khác (không chặn)

Báo cáo của lệnh hiện ghi "Đã dùng mặc định: topRow = false" và "leftColumn = false" khi hai tham số
không được nêu. Như vậy lệnh không phân biệt được "không nêu" với `false` nêu rõ, trừ khi bên cài đặt
đổi cách gán mặc định. Test `proposal_by_labels_alone_uses_top_row_and_left_column` giữ hành vi
tương thích cho trường hợp này. Sau khi sửa, dòng "Đã dùng mặc định ... = false" có thể khiến người
dùng CLI hiểu sai; PIC nên xem lại.

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine --check`: đạt.
- `cb.sh <worktree> clippy -p vietcell-engine --tests -- -D warnings`: đạt (exit 0, không có cảnh báo), cả crate engine kèm mọi test.
- Tệp có `#![cfg(test)]`, không có `#[ignore]`, không có `#[allow]`.

## Tệp test

- `crates/engine/tests/consolidate_label_scenarios.rs`
- sha256: `37e87bd3b6b01e411d3bea853d1204864ab08bcdbb5b45a36ab85df465104f82`

## Ràng buộc với bên cài đặt

Agent/phiên cài đặt **không được** sửa, xóa, đổi tên, thêm `#[ignore]`/`#[allow]`, nới điều kiện
hay vô hiệu hóa các test trong tệp này dưới bất kỳ hình thức nào. Khi kiểm chứng sau cài đặt, phải so
sha256 của tệp với giá trị trên. Nếu một test có vẻ sai so với spec đã duyệt, ghi lại và chuyển cho
agent kiểm thử độc lập hoặc PIC xử lý.
