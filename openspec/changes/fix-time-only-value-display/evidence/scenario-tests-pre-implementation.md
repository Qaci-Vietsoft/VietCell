# Scenario test độc lập trước khi cài đặt — fix-time-only-value-display (RT-X-03)

- Ngày: 2026-12-28
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không phải agent cài đặt).
- Trạng thái: bằng chứng của agent, **chưa phải QA được chấp nhận**; cần người xem lại.
- Revision chạy thử: `9adeb5fc86f7ab0f3190f3b03c1b820d7884f314` (nhánh
  `fix-time-only-value-display`, chỉ có commit đề xuất; chưa có bản sửa, mã sản phẩm giống `main`).
- Toolchain: `rustc 1.100.1`.

## Đầu vào đã dùng

Chỉ hai tài liệu spec:

- `openspec/changes/fix-time-only-value-display/proposal.md`
- `openspec/changes/fix-time-only-value-display/specs/localization/number-format-codes/spec.md`
  (hai scenario mới: "A time without a date is shown", "Day zero with a date code")

Không đọc `design.md`, `tasks.md`, lịch sử git của mã sản phẩm, hay phần thân của
`crates/model/src/display.rs::moment`. Để biết cách đặt ô, áp định dạng và đọc văn bản hiển thị,
agent đã đọc:

- các test tích hợp có sẵn: `crates/engine/tests/home.rs`, `text_export.rs`, `locale_command.rs`
  (và kết quả grep trong các test khác về `DateSystem`);
- `crates/model/src/display.rs` dòng 85–130: phần thân `display::value` và `value_in_column`
  (không gồm `moment`, nằm phía trên dòng 85);
- `crates/engine/src/session/mod.rs`: thân `date_system` và `is_modified`;
- `crates/model/src/cells/cell.rs`: khai báo `Cell`, `CellContent` và các hàm truy cập;
- `crates/core/src/serial.rs`: khai báo enum `DateSystem`;
- kết quả grep tên hàm `date_system`/`locale` trong `crates/engine/src/cmd/context.rs` và `spec.rs`.

## Tệp test

- `crates/engine/tests/time_only_display_scenarios.rs` (mới; không sửa tệp nào khác).
- SHA-256 của tệp test (sau `cargo fmt`):
  `2d9b2ac72d8d13273fb015a2454d6970fcd34e1278342456be2903e478a60a95`

Mỗi test đi theo đường người dùng nhìn thấy: `file.new`, `data.setLocale` = `vi-VN`, kiểm tra
tài liệu dùng hệ ngày 1900, gõ giá trị vào A1 bằng `cell.set` (kiểm tra ô lưu dạng số), chọn A1 và
áp mã bằng `home.numberFormat`, rồi `file.exportCsv` và đọc lại văn bản A1 trong tệp CSV (xuất CSV
ghi văn bản đã định dạng của ô). Mọi test kiểm tra trước rằng ô **không trống**, sau đó so khớp
chính xác chuỗi mong đợi. Không có `#[ignore]`, không có thuộc tính `allow`.

## Ánh xạ scenario → test

| Scenario (delta) | Test | Nhập / mã | Mong đợi |
|---|---|---|---|
| A time without a date is shown | `time_only_half_day_with_hh_mm_shows_12_00` | `0,5` / `hh:mm` | `12:00` |
| A time without a date is shown | `time_only_0_999_with_hh_mm_shows_23_58` | `0,999` / `hh:mm` | `23:58` |
| A time without a date is shown | `time_only_typed_12_30_with_hh_mm_shows_12_30` | gõ `12:30` / `hh:mm` | `12:30` |
| A time without a date is shown | `time_only_typed_12_30_with_its_default_format_is_not_empty` | gõ `12:30`, giữ định dạng giờ tự nhận | không trống, bắt đầu bằng `12:30`; ô lưu sê-ri trong (0; 1) |
| A time without a date is shown | `time_only_half_day_with_hh_mm_ss_shows_12_00_00` | `0,5` / `hh:mm:ss` | `12:00:00` |
| A time without a date is shown | `time_only_half_day_with_h_mm_am_pm_shows_12_00_pm` | `0,5` / `h:mm AM/PM` | `12:00 PM` |
| Day zero with a date code | `day_zero_quarter_day_with_date_and_time_code_shows_00_01_1900_06_00` | `0,25` / `dd/mm/yyyy hh:mm` | `00/01/1900 06:00` |
| (đối chứng, proposal: giá trị ≥ 1 vẫn đúng) | `control_one_and_a_half_days_with_hh_mm_shows_12_00` | `1,5` / `hh:mm` | `12:00` |

Ghi chú: với gõ `12:30` không áp mã, spec chỉ nói "as the codes require"; test chỉ yêu cầu không
trống và bắt đầu bằng `12:30`, để không ràng buộc mã giờ mặc định (`hh:mm` hay `hh:mm:ss`).

## Kết quả trên mã chưa sửa

Lệnh:

```
export CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy
cargo test -p vietcell-engine --test time_only_display_scenarios
```

`test result: FAILED. 1 passed; 7 failed`

| Test | Kết quả | Lý do |
|---|---|---|
| `time_only_half_day_with_hh_mm_shows_12_00` | FAILED | ô trống (`Blank`) |
| `time_only_0_999_with_hh_mm_shows_23_58` | FAILED | ô trống |
| `time_only_typed_12_30_with_hh_mm_shows_12_30` | FAILED | ô trống |
| `time_only_typed_12_30_with_its_default_format_is_not_empty` | FAILED | ô trống |
| `time_only_half_day_with_hh_mm_ss_shows_12_00_00` | FAILED | ô trống |
| `time_only_half_day_with_h_mm_am_pm_shows_12_00_pm` | FAILED | ô trống |
| `day_zero_quarter_day_with_date_and_time_code_shows_00_01_1900_06_00` | FAILED | ô trống |
| `control_one_and_a_half_days_with_hh_mm_shows_12_00` | ok | `12:00` |

Đúng như proposal mô tả (RT-X-03): mọi giá trị trong khoảng `0 ≤ sê-ri < 1` hiển thị trống,
giá trị từ 1 trở lên hiển thị đúng. Mọi ca thất bại đều thất bại ở bước kiểm tra "không trống"; ở
mỗi ca, bước `cell.set` đã lưu ô dạng số và `home.numberFormat` đã hoàn tất, nên lỗi nằm ở hiển thị
chứ không ở nhập liệu.

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine --check`: sạch.
- `cargo clippy -p vietcell-engine --tests -- -D warnings`: sạch.

## Đính chính spec ngày 2026-12-28 (commit `45d6838`)

Tác giả spec đã sửa delta (lỗi của spec, không phải lỗi của test): dưới vi-VN, mẫu `h:mm AM/PM`
hiển thị `12:00` kèm chỉ báo buổi chiều **theo locale**, tức `12:00 CH`, không phải `12:00 PM`.
Agent kiểm thử độc lập đọc lại delta đã sửa và chỉ đổi đúng một test (vẫn giữ kiểm tra "không
trống"), cùng dòng mô tả scenario ở đầu tệp test:

- `time_only_half_day_with_h_mm_am_pm_shows_12_00_pm` (mong đợi `12:00 PM`) →
  `time_only_half_day_with_h_mm_am_pm_shows_12_00_ch_under_vi_vn` (mong đợi `12:00 CH`).
- Các bảng ở trên giữ nguyên làm bản ghi lần chạy trước cài đặt; SHA-256 cũ
  `2d9b2ac7…0a95` thay bằng SHA-256 mới của tệp test (sau `cargo fmt`):
  `398e2f777034d2352cacf10891186b89cc31a2591978cbbce38cafa3fab11e7e`

Chạy lại sau khi bản cài đặt đã có trong worktree (HEAD `45d6838` cộng thay đổi chưa commit ở
`crates/model/src/display.rs`): `test result: ok. 8 passed; 0 failed` — cả 8 test đạt, gồm
`time_only_half_day_with_h_mm_am_pm_shows_12_00_ch_under_vi_vn`. `cargo fmt -p vietcell-engine`
và `cargo clippy -p vietcell-engine --tests -- -D warnings` sạch. Đây là kiểm tra sơ bộ của agent
kiểm thử; phép xác minh bản build chính thức vẫn cần chạy trên revision đã commit và người xem lại.

## Ràng buộc cho agent cài đặt

Agent cài đặt không được sửa, tắt hay bỏ qua các test trong
`crates/engine/tests/time_only_display_scenarios.rs`. Sau khi cài đặt, phiên kiểm thử độc lập chạy
lại tệp này trên revision đã build và đối chiếu SHA-256 mới ở mục đính chính.
