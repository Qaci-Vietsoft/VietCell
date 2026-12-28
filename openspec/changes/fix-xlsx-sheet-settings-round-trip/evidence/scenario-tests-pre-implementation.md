# Bằng chứng: scenario test viết trước khi cài đặt

- Ngày: 2026-12-28
- Change: `fix-xlsx-sheet-settings-round-trip`
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, không tham gia cài đặt)
- Trạng thái: **tạm thời (provisional)**. Đây là kiểm tra trước khi cài đặt, chưa phải QA được
  chấp nhận. Cần người duyệt xem lại bằng chứng này.

## Đầu vào được dùng

Chỉ dùng hai tệp đặc tả:

- `openspec/changes/fix-xlsx-sheet-settings-round-trip/proposal.md`
- `openspec/changes/fix-xlsx-sheet-settings-round-trip/specs/io/spreadsheet-package/spec.md`
  (5 scenario mới sau "Two saves are byte-identical")

Không đọc `design.md`, `tasks.md`, lịch sử git của mã sản phẩm, hay mã `crates/io` (phần sẽ được
sửa). Để biết cách tạo phiên, chạy lệnh và kiểm tra mô hình, đã đọc:

- các test tích hợp sẵn có: `crates/engine/tests/files.rs`, `validation_error_style_scenarios.rs`,
  `validation_bounded_kinds.rs`, `filter_outline_scenarios.rs`, `storage_budget.rs`,
  `support/mod.rs`, `auditing_scenarios.rs` (cách gọi `sheet.add`); `crates/io/tests/hostile_pkg.rs`,
  `foreign.rs` (chỉ để xem cách dựng gói) và gói mẫu `crates/io/tests/corpus/namespaces/transitional.xlsx`;
- mã lệnh trong `crates/engine/src/cmd/`: `controls.rs` (tham số và hàm `data.validation`),
  `view.rs` (`set_freeze`, `toggle_flag`, `set_zoom`), `filter_outline.rs` (tham số nhóm,
  `resolve_outline_span`, `cmd_group`, `cmd_detail`, `cmd_outline_settings`), `outcome.rs`
  (`Warning`, `is_complete`), `spec.rs`, `params.rs`, `workbook.rs` (tham số `selection.set`);
- mô hình trong `crates/model/src/`: `sheet/mod.rs`, `validation.rs`, `sheet/outline.rs`,
  `sheet/panes.rs`, và các hàm truy cập trong `workbook.rs`.

Bản dựng được kiểm thử: nhánh `fix-xlsx-sheet-settings-round-trip` tại commit
`f391fd7bef8da1efc92979d8f10acc20d7d6c508` (chưa có bản sửa), `rustc 1.100.1`.

## Tệp test

- `crates/engine/tests/xlsx_sheet_settings_round_trip_scenarios.rs`
- SHA-256: `827d4f37f0cb5a827c9bdc6d701d9f35482ebc49d027a8a3013363d33ad0f1d6`

Cách chạy:

```sh
cargo test -p vietcell-engine --test xlsx_sheet_settings_round_trip_scenarios
```

Ghi chú về cách dựng test:

- Mọi test đi qua lệnh thật: `data.validation`, `view.freezePanes`, `view.zoom`,
  `view.gridlines`, `view.headings`, `data.group`, `data.hideDetail`, `data.outlineSettings`,
  `file.saveAs`, `file.open`, `cell.set`. Phiên mở lại là phiên sản xuất bình thường.
- Lệnh `data.validation` chưa có tham số cho tiêu đề/nội dung thông báo lỗi, thông báo nhập và
  cờ mũi tên chọn. Vì vậy phiên dựng sổ đăng ký thêm một lệnh **chỉ dùng trong test**
  (`test.decorateValidations`) ghi các trường công khai đó lên quy tắc có sẵn, mỗi quy tắc một giá
  trị khác nhau (có quy tắc tắt mũi tên chọn, có quy tắc không có thông báo nhập). Đây là fixture
  của test, không sửa mã sản phẩm.
- Tệp "do ứng dụng khác ghi" được dựng ngay trong test: gói ZIP không nén (stored) tự ghi, có
  `[Content_Types].xml`, `_rels/.rels`, `xl/workbook.xml`, `xl/_rels/workbook.xml.rels`,
  `xl/styles.xml`, `xl/worksheets/sheet1.xml`. Không thêm phụ thuộc mới.
- Hai test đối chứng (control) kiểm tra gói tự dựng mở được trên mã hiện tại, để lỗi của các
  scenario đọc tệp ngoài không phải do gói hỏng.
- Mỗi test kiểm tra trạng thái trước khi lưu (fixture đúng như scenario mô tả) rồi mới lưu, mở lại
  và so sánh, để lỗi chỉ ra đúng phần bị mất.

## Ánh xạ scenario → test

| Scenario (spec) | Test |
|---|---|
| Validation rules survive and still enforce | `scenario_validation_rules_survive_with_the_same_ranges_and_settings` (6 quy tắc: danh sách ×2, số nguyên có cận, ngày, độ dài chuỗi, công thức; stop/warning/information; tiêu đề, nội dung lỗi, thông báo nhập, mũi tên chọn; so sánh toàn bộ `Validation` theo vùng) |
| Validation rules survive and still enforce | `scenario_stop_rules_still_refuse_invalid_values_after_reopening` (sau khi mở lại: 11 vào C3 bị chặn, giá trị ngoài danh sách vào B3 bị chặn, 7 vào C3 được nhận) |
| The sheet view survives | `scenario_sheet_view_survives_freeze_zoom_gridlines_and_headings` (cố định 3 hàng 2 cột, thu phóng 135%, ẩn đường lưới, ẩn tiêu đề; thêm trang thứ hai để mặc định, sau khi mở lại trang đó vẫn mặc định, tức thiết lập nằm đúng trang) |
| Outlines survive with their collapsed state | `scenario_outlines_survive_with_levels_collapsed_state_and_summary_position` (nhóm hàng 2:9 chứa 3:5, nhóm cột C:D, 3:5 thu gọn với hàng chi tiết ẩn, hàng tổng ở trên) |
| Settings written by another application are read | `scenario_foreign_file_validation_rules_are_read` (6 quy tắc, gồm `showDropDown="1"` nghĩa là ẩn mũi tên, `sqref` nhiều vùng, ngày dạng số sê-ri) |
| Settings written by another application are read | `scenario_foreign_file_stop_rule_enforces` |
| Settings written by another application are read | `scenario_foreign_file_sheet_view_is_read` (`pane` frozen xSplit=1 ySplit=2, zoomScale=85, showGridLines=0, showRowColHeaders=0) |
| Settings written by another application are read | `scenario_foreign_file_outlines_are_read` (outlineLevel/hidden/collapsed theo hàng, `<col outlineLevel>`, `outlinePr summaryBelow="0"`) |
| An unreadable setting is reported, not fatal | `scenario_unparsable_validation_formula_is_skipped_with_a_warning` (formula1 `((1+` trên D2:D5) |
| An unreadable setting is reported, not fatal | `scenario_uninterpretable_validation_type_is_skipped_with_a_warning` (type `bogusKind` trên E2:E5) |
| An unreadable setting is reported, not fatal | `scenario_uninterpretable_outline_entry_is_skipped_with_a_warning` (`outlineLevel="abc"` ở hàng 7) |
| (đối chứng, không phải scenario) | `control_hand_crafted_package_without_settings_opens`, `control_hand_crafted_settings_package_opens_with_its_cells` |

Với scenario "unreadable", `file.open` được chấp nhận khi kết quả là hoàn tất hoặc `Partial`
(spec chỉ yêu cầu "the file still opens"), miễn tài liệu đang mở đúng là tệp đó. Test yêu cầu: tệp
vẫn mở, ô vẫn đọc được, quy tắc/nhóm hợp lệ bên cạnh
vẫn được nạp, phần hỏng bị bỏ qua, và cảnh báo của kết quả mở (thông điệp, đối tượng `about` hoặc
bản tiếng Việt hiển thị) có tên trang (`Báo cáo`) và vùng (`D2:D5`, `E2:E5`, hoặc số hàng `7`).

## Kết quả trên mã chưa sửa (2026-12-28)

`test result: FAILED. 2 passed; 11 failed`

| Test | Kết quả | Lý do thất bại |
|---|---|---|
| `control_hand_crafted_package_without_settings_opens` | PASS | (đối chứng) |
| `control_hand_crafted_settings_package_opens_with_its_cells` | PASS | (đối chứng) |
| `scenario_validation_rules_survive_with_the_same_ranges_and_settings` | FAIL | mở lại còn 0/6 quy tắc |
| `scenario_stop_rules_still_refuse_invalid_values_after_reopening` | FAIL | 11 vào C3 được nhận (`Done`) |
| `scenario_sheet_view_survives_freeze_zoom_gridlines_and_headings` | FAIL | `freeze` thành `None` |
| `scenario_outlines_survive_with_levels_collapsed_state_and_summary_position` | FAIL | nhóm hàng thành `[]` |
| `scenario_foreign_file_validation_rules_are_read` | FAIL | 0/6 quy tắc được đọc |
| `scenario_foreign_file_stop_rule_enforces` | FAIL | giá trị ngoài danh sách được nhận |
| `scenario_foreign_file_sheet_view_is_read` | FAIL | `freeze` là `None` |
| `scenario_foreign_file_outlines_are_read` | FAIL | nhóm hàng là `[]` |
| `scenario_unparsable_validation_formula_is_skipped_with_a_warning` | FAIL | quy tắc hợp lệ B2:B5 không được nạp |
| `scenario_uninterpretable_validation_type_is_skipped_with_a_warning` | FAIL | quy tắc hợp lệ B2:B5 không được nạp |
| `scenario_uninterpretable_outline_entry_is_skipped_with_a_warning` | FAIL | nhóm hợp lệ 2:4 không được nạp |

Ba test "unreadable" đã qua phần "tệp vẫn mở, ô vẫn đọc được" trên mã hiện tại; chúng chỉ thất bại
ở chỗ quy tắc/nhóm hợp lệ bên cạnh phải được nạp (và chưa tới bước kiểm tra cảnh báo). Vì vậy 11 test
thất bại phản ánh cùng một thiếu sót (lớp tệp không ghi/đọc các thiết lập này), không phải 11 lỗi
độc lập.

Mọi kiểm tra trạng thái trước khi lưu đều qua; tất cả lỗi xảy ra ở bước sau khi lưu/mở lại hoặc
sau khi mở tệp ngoài. Điều này khớp với lỗi đã báo (RT-X-04, RT-ANA-07): lớp tệp bỏ các thiết lập.

`cargo fmt --all -- --check` sạch; `cargo clippy -p vietcell-engine --test
xlsx_sheet_settings_round_trip_scenarios -- -D warnings` sạch.

## Ràng buộc cho agent cài đặt

Agent cài đặt không được sửa, tắt hay bỏ qua các test trên. Sau khi cài đặt, agent kiểm thử độc
lập sẽ chạy lại trên bản dựng mới và ghi `test-report.md`.
