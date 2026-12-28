# Test scenario trước khi cài đặt: fix-describe-refuses-overwrite (RT-ANA-05)

- Ngày: 2026-12-29
- Người viết: agent kiểm thử độc lập (phiên riêng, không tham gia cài đặt).
- Trạng thái: **bằng chứng tạm thời của agent, chưa có người duyệt.** Đây không phải QA đã được chấp
  nhận. Tài liệu này không thay cho phê duyệt G1 của con người, không thay cho việc con người xem xét
  bằng chứng QA, và không phải kết quả G2/G3/G4.
- Worktree: `plan/wt-fix-describe-refuses-overwrite`, nhánh `fix-describe-refuses-overwrite`,
  HEAD `502a62571e2832c2a4cf222664a732dbb1252b80`. Agent không commit, không push và không đổi nhánh.

## Đầu vào và mã băm (sha256)

| Tệp | sha256 |
|---|---|
| `openspec/changes/fix-describe-refuses-overwrite/proposal.md` | `3213ed77a1aee24e1cc075f6ff17c4f8fee65a3b314137422ed67561c8d2f3b5` |
| `openspec/changes/fix-describe-refuses-overwrite/specs/analysis/data-tools/spec.md` | `c7651c3b2318f569a9016443ee0e24cdbb2af23b7bef5fae521415c1a434f983` |
| `qa/retest-2026-12-21/repro/phan-tich/R08.vcs` | `6902bb14a1dcb6a72a44212d67e062b08daa478e5741333869763fc129000ef4` |
| `qa/retest-2026-12-21/phan-tich.md` (chỉ đọc mục S26 và ANA-05) | `4d87d72394b69a6d9580de327780a2a2b68a988dbbbfe936f61ec3598fd0832d` |

## Những gì đã đọc

- Proposal và delta spec nêu trên, cùng tệp tái hiện `R08.vcs` và mục ANA-05 trong `phan-tich.md`.
- Phần dựng test (harness) có sẵn, chỉ để học cách viết: `crates/engine/tests/support/mod.rs`;
  `whatif_solver_scenarios.rs`, gồm khung session và ba test `analysis.describe` có sẵn;
  `flash_fill_t2c_scenarios.rs`, gồm `select_range` và test từ chối ghi đè của `data.textToColumns`.
  Tra cứu thêm `rg "\.history()"` trong các test có sẵn.
- Chữ ký công khai, không đọc phần thân hàm:
  - `crates/engine/src/history.rs`: `can_undo`, `undo_len`.
  - `crates/engine/src/session/mod.rs`: `Document::history()`.
  - `crates/engine/src/cmd/outcome.rs`: các struct `CommandOutcome`, `FormattedOutcome` và enum
    `Outcome`, kèm chú thích của chúng.
  - Danh sách tệp trong `crates/engine/src/cmd/`.
- Tham số lệnh lấy từ `vietcell-cli list --json`. Lưu ý: tệp nhị phân dùng ở đây là
  `target/wt-clippy/debug/vietcell-cli.exe`, bản dựng của một worktree khác. Nó chỉ dùng để tra tên
  tham số: `analysis.describe(range, destination?, labels?)`, `selection.set(cell, range?)`,
  `home.bold`, `history.undo`.
- `docs/commands.md`: đọc phần đầu. Trong đó không có mục `analysis.describe`.
- **Không đọc:** `design.md`, `tasks.md`, phần thân mã sản phẩm trong `crates/*/src`, lịch sử git của
  sản phẩm.

## Ánh xạ scenario → test

Tệp test: `crates/engine/tests/describe_overwrite_scenarios.rs`.

| Nguồn | Scenario / điều khẳng định | Test |
|---|---|---|
| Delta | Kết quả đặt ở C1 trong khi C2 có chữ: lệnh thất bại, nêu vùng đích (C1). C2 vẫn là "Quan trọng", toàn bộ sổ không đổi, không thêm bước hoàn tác | `scenario_describe_refuses_destination_holding_text` |
| Delta | Đầu vào A1:A8, kết quả đặt ở A3: lệnh thất bại, nêu A3. A1:A8 giữ nguyên, sổ không đổi, không thêm bước hoàn tác | `scenario_describe_refuses_destination_covering_input` |
| Delta, kèm "Each operation is one undo step" | Vùng đích trống: kết quả được ghi từ C1 (có số lượng 3, trung bình 7, nhỏ nhất 5, lớn nhất 9). Thêm đúng một bước hoàn tác, và hoàn tác một lần thì sổ về đúng trạng thái trước | `scenario_describe_writes_to_empty_destination_as_one_undo_step` |
| Delta | Vùng đích trống: kết quả nêu vùng đã ghi dưới dạng `C1:<ô>`, và vùng này phủ mọi ô đã ghi | `scenario_describe_reports_the_range_it_wrote` |
| Proposal, What Changes | Thông báo từ chối là "Vùng đích đã có dữ liệu.", giống `data.textToColumns` | `proposal_describe_refusal_uses_destination_has_data_message` |
| Proposal, What Changes | Vùng đích chồng lên vùng đầu vào thì bị từ chối kể cả khi các ô bị chồng đang trống (đầu vào A1:A8, chỉ A1:A3 có số, đích A5) | `proposal_describe_refuses_overlap_with_empty_input_cells` |
| Proposal, What Changes | Ô có công thức trong vùng đích là ô không trống, nên lệnh bị từ chối | `proposal_describe_refuses_destination_holding_formula` |
| Proposal, mục "PIC cần xác nhận" | Ô chỉ có định dạng (in đậm C1:E20, không có giá trị) được coi là trống, nên lệnh vẫn ghi kết quả. Test có kiểm tra rằng định dạng thực sự đã được ghi vào sổ | `proposal_describe_treats_formatting_only_cells_as_empty` |
| Đối chứng | Dữ liệu ở xa khối kết quả (Z50) không chặn lệnh và không bị đổi | `control_describe_ignores_data_outside_result_block` |
| Đối chứng | Sau một lần bị từ chối, thử lại với vùng đích trống (F1) thì thành công. Tổng cộng thêm đúng một bước hoàn tác, C2 giữ nguyên | `control_describe_retry_at_empty_destination_after_refusal` |

Một lần từ chối chỉ được tính là hợp lệ khi thỏa cả ba điều kiện (hàm `assert_refused`):

- `diagnostic` rỗng, tức lệnh tồn tại và tham số hợp lệ;
- `outcome` là `Failed` hoặc `FailedWithContext`;
- `is_success` của bản định dạng là false.

Nhờ vậy, lỗi tham số hay lỗi tra lệnh không thể làm test đạt sai.

## Kết quả trước khi cài đặt (HEAD 502a625)

Lệnh chạy: `cb.sh <worktree> test -p vietcell-engine --test describe_overwrite_scenarios`.
Kết quả: 3 đạt, 7 không đạt, 0 bỏ qua. Lần chạy đầu không biên dịch được vì test viết nhầm
`Session::history()`; agent đã sửa thành `Document::history()` rồi mới chạy lần này.

| Test | Kết quả | Lý do |
|---|---|---|
| `scenario_describe_refuses_destination_holding_text` | FAIL (đúng kỳ vọng) | Lệnh trả về `Done` ("Đã hoàn tất"), không từ chối |
| `scenario_describe_refuses_destination_covering_input` | FAIL (đúng kỳ vọng) | Lệnh trả về `Done` và ghi đè lên vùng đầu vào |
| `scenario_describe_writes_to_empty_destination_as_one_undo_step` | PASS | Hành vi ghi và hoàn tác hiện tại đã đúng |
| `scenario_describe_reports_the_range_it_wrote` | FAIL (đúng kỳ vọng) | Kết quả chỉ có "Đã hoàn tất" và "Đã dùng mặc định: labels = false", không nêu vùng đã ghi |
| `proposal_describe_refusal_uses_destination_has_data_message` | FAIL (đúng kỳ vọng) | Lệnh trả về `Done` |
| `proposal_describe_refuses_overlap_with_empty_input_cells` | FAIL (đúng kỳ vọng) | Lệnh trả về `Done` |
| `proposal_describe_refuses_destination_holding_formula` | FAIL (đúng kỳ vọng) | Lệnh trả về `Done` |
| `proposal_describe_treats_formatting_only_cells_as_empty` | PASS | Test chống hồi quy: hiện tại lệnh ghi đè mọi thứ |
| `control_describe_ignores_data_outside_result_block` | PASS | Đối chứng |
| `control_describe_retry_at_empty_destination_after_refusal` | FAIL (đúng kỳ vọng) | Lần đầu đáng lẽ bị từ chối nhưng lại trả về `Done` |

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine -- --check`: đạt.
- `cb.sh <worktree> clippy -p vietcell-engine --tests -- -D warnings`: đạt (rc=0, không có cảnh báo).
- Tệp test có `#![cfg(test)]`, không có `#[ignore]`, không có `#[allow]`, không dùng
  `unwrap`/`expect`.

## Mã băm tệp test

`crates/engine/tests/describe_overwrite_scenarios.rs`:
`8ec3ac697cf9fe109a60e1b5456738414da5adc250e57d9a6c623e8a79a574ac`

## Ràng buộc với người cài đặt

Agent cài đặt **không được sửa, bỏ qua (`#[ignore]`), vô hiệu hoá hay xoá** các test trong tệp này,
và không được nới các điều kiện kiểm. Nếu một test có vẻ sai so với spec đã duyệt, hãy ghi lại để
con người và agent kiểm thử độc lập xem xét. Agent cài đặt không tự sửa test.

## Ghi chú cho người duyệt

- Ba test `proposal_*` (thông báo, chồng lấn với ô trống, công thức) kiểm các điều khẳng định trong
  proposal mà delta scenario không nói rõ. Test chỉ-định-dạng kiểm lựa chọn mà proposal đánh dấu
  "PIC cần xác nhận". Nếu PIC chọn khác, cần sửa spec trước, rồi agent kiểm thử mới cập nhật test.
- Test "nêu vùng đã ghi" chấp nhận mọi khối `C1:<ô>` phủ hết các ô đã ghi, có hoặc không có `$`,
  xuất hiện trong văn bản kết quả hoặc trong cảnh báo. Test không đòi đúng kích thước khối.
- "Nêu vùng đích" khi từ chối được kiểm bằng việc văn bản kết quả chứa địa chỉ đích (C1, A3, A5). Không
  địa chỉ nào trong số này là chuỗi con của địa chỉ vùng đầu vào tương ứng.
