# Kiểm thử kịch bản trước khi cài đặt: fix-typed-entry-follows-locale (RT-CALC-02)

- Ngày: 2026-12-29
- Người viết: agent kiểm thử độc lập (phiên riêng, không tham gia cài đặt)
- Tình trạng: **bằng chứng tạm thời của agent, chưa có người duyệt.** Đây không phải QA đã được chấp
  nhận, không phải phê duyệt G1/G2/G3/G4 và không thay cho việc con người xem lại.
- Worktree: `plan/wt-fix-typed-entry-follows-locale`, nhánh `fix-typed-entry-follows-locale`,
  HEAD `18b4da55b6068a04623ad13e9047bd74161bc857` (chưa có mã sửa lỗi).

## Đầu vào và mã băm

| Tệp | sha256 |
|---|---|
| `openspec/changes/fix-typed-entry-follows-locale/proposal.md` | `d8062d5901e400d185923e7c433a92b23f1d99e36047629c1220285d04b69131` |
| `openspec/changes/fix-typed-entry-follows-locale/specs/core/value-model/spec.md` | `5a854ea387d1ea09ea2148e3892b79209452cc0a1f8768e031dd7105739037bb` |

## Đã đọc và không đọc

- Đã đọc: proposal và delta spec ở trên; `crates/engine/tests/support/mod.rs`, `clipboard.rs`,
  `locale_command.rs`, `workbook_settings_scenarios.rs`, `time_only_display_scenarios.rs`, một phần
  `formulas.rs`, `fill.rs`, `files.rs` (chỉ để học cách dựng phiên kiểm thử); `docs/commands.md` (đầu
  tệp); mục CALC-02 và các dòng L-03/L-04 trong `qa/retest-2026-12-21/cong-thuc.md`.
- Không mở: `design.md` và `tasks.md` (chỉ thấy tên trong danh sách thư mục), mã nguồn sản phẩm dưới
  `crates/*/src` (kể cả các tệp mà mục Impact của proposal nêu tên), lịch sử git của sản phẩm.
- Không dùng `support/mod.rs` làm harness: lệnh `cell.set` thử nghiệm ở đó cố định quy ước tiếng Việt,
  nên kiểm thử dùng registry thật `cmd::workbook::registry()` và `Session::execute`.

## Ánh xạ scenario → kiểm thử

Tệp: `crates/engine/tests/typed_entry_locale_scenarios.rs`. Mọi kiểm thử đặt locale tường minh, khẳng
định hệ ngày 1900. Sê-ri: 31/12/2026 = 46387, 17/02/2026 = 46070, 03/04/2026 đọc ngày trước = 46115
(đọc tháng trước sẽ là 46085).

| Scenario (delta / proposal) | Kiểm thử | Khẳng định chính |
|---|---|---|
| Vietnamese date order is recognized (đối chứng) | `scenario_vietnamese_date_order_is_recognized` | vi-VN `31/12/2026` → `Number(46387)`, mã định dạng có thứ tự ngày-tháng-năm |
| Ambiguous date is read in locale order (đối chứng) | `scenario_ambiguous_date_is_read_day_first_under_vietnamese` | vi-VN `03/04/2026` → `Number(46115)` |
| Leading apostrophe forces text (đối chứng) | `scenario_leading_apostrophe_forces_text` | `'0912345678` → văn bản `0912345678` |
| US English entry follows its own conventions (`data.setLocale`) | `scenario_us_english_entry_follows_its_own_conventions` | `8.5` → 8.5, `1,234.5` → 1234.5, `2/17/2026` → 46070 có định dạng ngày (có d, m, y; không ép `m/d/yyyy` vì PIC chưa xác nhận); `=A1+1` và `=SUM(A1,1)` → 9.5 |
| Như trên, đổi locale qua `workbook.settings locale=en-US` | `scenario_us_english_entry_follows_its_own_conventions_after_workbook_settings` | như trên; khẳng định locale đang dùng là en-US sau lệnh |
| Switching the locale changes how later entry is read, not stored values | `scenario_switching_locale_changes_later_entry_not_stored_values` | vi-VN `7,5` → 7.5; đổi sang en-US; A1 giữ 7.5 và mã định dạng; A2 `8.5` → 8.5 |
| Proposal (What Changes): dán văn bản thuần đọc theo locale | `proposal_plain_text_paste_follows_us_english_conventions` | en-US `edit.paste text="8.5\t1,234.5\t2/17/2026"` → 8.5, 1234.5, 46070 (chỉ kiểm giá trị) |
| Đối chứng dán dưới vi-VN | `control_plain_text_paste_follows_vietnamese_conventions` | vi-VN `8,5\t1.234,5\t17/02/2026` → 8.5, 1234.5, 46070 |

Không phủ (ghi để người duyệt biết):

- Giờ (`1:30 PM`, ngày giờ `m/d/yyyy h:mm:ss`): delta không có scenario giờ; phải tự bịa kết quả mong
  đợi nên bỏ qua.
- `8,5` dưới en-US: spec không nói kết quả (QA ghi "văn bản hoặc 85"), không khẳng định.
- Nhị phân CLI, cổng MCP và phát lại kịch bản: chỉ phủ ở mức engine qua `Session::execute`, ranh giới
  mà `docs/commands.md` mô tả là dùng chung cho các client đó.
- Đọc số trong hộp kiểm/điều khiển và Solver (mục Impact): delta không có scenario.

## Kết quả trước khi cài đặt (HEAD 18b4da5)

Lệnh: `cb.sh <worktree> test -p vietcell-engine --test typed_entry_locale_scenarios` → exit 101,
`4 passed; 4 failed; 0 ignored`.

| Kiểm thử | Kết quả | Lý do |
|---|---|---|
| `scenario_vietnamese_date_order_is_recognized` | ok | hành vi vi-VN hiện có |
| `scenario_ambiguous_date_is_read_day_first_under_vietnamese` | ok | hành vi vi-VN hiện có |
| `scenario_leading_apostrophe_forces_text` | ok | hành vi hiện có |
| `control_plain_text_paste_follows_vietnamese_conventions` | ok | hành vi vi-VN hiện có |
| `scenario_us_english_entry_follows_its_own_conventions` | FAILED | dòng 215: `left: Text("8.5")`, `right: Number(8.5)` — đúng lỗi RT-CALC-02 |
| `scenario_us_english_entry_follows_its_own_conventions_after_workbook_settings` | FAILED | dòng 215: `left: Text("8.5")`, `right: Number(8.5)`; bước đổi locale qua `workbook.settings` đã thành công |
| `scenario_switching_locale_changes_later_entry_not_stored_values` | FAILED | dòng 298 (A2): `left: Text("8.5")`; A1 vẫn 7.5 và giữ định dạng (các khẳng định trước đó đạt) |
| `proposal_plain_text_paste_follows_us_english_conventions` | FAILED | dòng 323 (A1): `left: Text("8.5")` — dán văn bản cũng đọc theo vi-VN |

Mọi lần thất bại đều ở khẳng định giá trị đầu tiên dưới en-US, không ở bước dựng phiên hay tham số.
Các khẳng định sau đó (`1,234.5`, ngày, công thức 9.5) chưa được chạy tới trong lần này.

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine`: chỉ chạm tệp kiểm thử mới.
- `cb.sh <worktree> clippy -p vietcell-engine --tests -- -D warnings`: exit 0.
- Tệp dùng `#![cfg(test)]`, không có `#[ignore]` hay `#[allow]`.

## Mã băm tệp kiểm thử

`crates/engine/tests/typed_entry_locale_scenarios.rs`:
`744ba3035cb8f2b7b1d8fb6380ecdbfb4beaa57a9c3952fe762b2124d71b7098`

## Ràng buộc với người cài đặt

Agent/phiên cài đặt **không được sửa, đổi tên, bỏ qua (`#[ignore]`), tắt (`cfg`, `#[allow]`, xoá) hoặc
nới lỏng** các kiểm thử này. Nếu cho rằng một kiểm thử sai so với spec đã duyệt, phải ghi lại và đưa
cho người duyệt/agent kiểm thử độc lập quyết định. Sau khi cài đặt, agent kiểm thử độc lập sẽ chạy lại
trên bản đã build và đối chiếu mã băm ở trên.
