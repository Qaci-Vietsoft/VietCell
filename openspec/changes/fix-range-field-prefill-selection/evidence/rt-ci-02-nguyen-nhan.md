# Nguyên nhân 59 test giao diện đỏ (RT-CI-02)

Báo cáo của agent phân tích (chỉ đọc mã, không sửa) trên upstream/main fb252ca, ngày 28/12/2026. Giữ nguyên văn tiếng Anh. Các kết luận "STALE-TEST" cần PIC xác nhận thay đổi giao diện là có chủ ý.

# RT-CI-02: root causes of the 59 failing `vietcell-ui --test it` tests (HEAD fb252ca)

## Timeline (from CI logs via `gh api`)
- 7bd6130 (14/12): ci green. The 33 "old" tests below passed.
- 341e981 "feat: complete VietCell MVP feature implementation" (15/12, 474 files, Copilot co-authored; PR #25 merge 68ff5dc) replaced the
  data-driven Home ribbon (`HOME` control! list) with hand-drawn `draw_home_tab` (menus, split buttons, palette, combo boxes).
  The HOME list is now dead for the Home tab (ribbon.rs:597 dispatches "Home" to draw_home_tab). CI preflight was red from 4652ca8 through
  f4b89a6, so the test job never ran, and nobody saw the breakage.
- f4b89a6 / 5db62cf / 03f46d7 (17/12): **36** ui failures (the QA baseline; list in cilogs/base36.txt).
- PRs #58–#67 (17/12) went in with preflight red, so the tests did not run. 3186cac (#67 branch) shows **59**, the same set as today.
  So the 23 new failures come from merges #58 (b28dcb3 prefill), #60, #64, #65, #66 and #67.

## Table (test | cluster | root cause | evidence | verdict)
axis_format::axis_dialog_errors_keep_parameters_and_escape_preserves_the_workbook | C1 Home redesign | Button "Định dạng hàng" no longer exists; row.format is the hard-coded item "Chiều cao hàng..." inside the "Định dạng" popup | ribbon.rs:3638-3643; 341e981 | STALE-TEST
axis_format::reaches_column_format | C1 | same, "Định dạng cột" -> popup item "Độ rộng cột..." | ribbon.rs:3641; 341e981 | STALE-TEST
axis_format::reaches_row_format | C1 | same as above | ribbon.rs:3642; 341e981 | STALE-TEST
editing_tools::reaches_edit_find_all | C1 | Button "Tìm tất cả" gone; now "Tìm tất cả..." inside the "Tìm kiếm" popup (hard-coded) | ribbon.rs:3728-3735; 341e981 | STALE-TEST
editing_tools::find_all_formula_search_keeps_failed_parameters_and_retries_from_the_dialog | C1 | same | ribbon.rs:3730 | STALE-TEST
editing_tools::reaches_edit_replace | C1 | "Thay thế" -> popup item "Thay thế..." | ribbon.rs:3731 | STALE-TEST
editing_tools::partial_replace_closes_after_a_real_edit_and_preserves_formula_cells_and_one_step_undo | C1 | same | ribbon.rs:3731 | STALE-TEST
editing_tools::reaches_edit_fill | C1 | "Điền chuỗi" -> popup item "Điền chuỗi..." under "Điền" | ribbon.rs:3694 | STALE-TEST
editing_tools::filling_right_continues_the_vietnamese_weekday_list_across_the_week_boundary | C1 | same | ribbon.rs:3694 | STALE-TEST
editing_tools::reaches_data_sort | C1 | "Sắp xếp hàng" is no longer on Home; data.sort dialog only via Data > "Sắp xếp" popup > "Tuỳ chỉnh..." | ribbon.rs:2205-2258 | STALE-TEST
editing_tools::sorting_a_narrow_column_waits_for_an_explicit_expansion_choice | C1 | same | ribbon.rs:2258 | STALE-TEST
home::reaches_home_font_name | C1+A11Y | Font combo's accessible name is its current value ("Be Vietnam Pro"); "Tên phông chữ" is only hover text (probe). Flow also changed: a popup list, not a dialog | widgets.rs:342 (combo_button), ribbon.rs:3807; 341e981 | PRODUCT-BUG (a11y name) + STALE-TEST (flow)
home::reaches_home_font_size | C1+A11Y | same; combo named "11" | widgets.rs:342, ribbon.rs:3834 | PRODUCT-BUG (a11y) + STALE-TEST
ribbon::compact_home_keeps_fourteen_readable_rows_and_named_controls_on_small_windows | C1+A11Y | asserts get_by_label("Tên phông chữ").role()==Button; the control is now a ComboBox with no proper name | widgets.rs:342; ribbon.rs test :80 | PRODUCT-BUG (a11y) + STALE-TEST (role)
home::reaches_home_fill_color | C1 | Fill colour is a split button: the main part applies the last colour, the arrow opens a palette. There is no "Mã màu thập lục phân" hex dialog any more | ribbon.rs:3958-3997; widgets.rs color_palette | STALE-TEST (product gap: custom hex colour is not reachable from the ribbon; needs a decision)
home::reaches_home_font_color | C1 | same for font colour | ribbon.rs:4002-4040 | STALE-TEST (same decision)
home::reaches_home_number_format | C1 | No control is named "Tùy chỉnh": the combo is named "Định dạng số" and the dialog entry is the hard-coded "Tuỳ chỉnh..." (uỳ vs ùy, plus "...") inside the popup | ribbon.rs:3350-3380 | STALE-TEST (+ i18n inconsistency)
home::reaches_home_clear_format | C1 | "Xóa định dạng" (catalogue) vs hard-coded "Xoá định dạng" (oá) inside the "Dọn ô" popup | ribbon.rs:3711-3712; vi-VN.toml "Clear formatting" | STALE-TEST (+ i18n inconsistency)
home::reaches_home_fill_right | C1 | "Điền sang phải" is now the popup item "Điền sang phải (Ctrl+R)" under "Điền" | ribbon.rs:3693 | STALE-TEST
home::reaches_home_fill_down | C1 | same, "Điền xuống (Ctrl+D)" | ribbon.rs:3692 | STALE-TEST
home::reaches_home_clear | C1 | catalogue "Clear"="Xoá" now matches the Cells **Delete** menu button; clicking it opens the row/col/sheet delete popup (probe), so A1 stays 8.75. Clear is now "Dọn ô" > "Xoá tất cả" | ribbon.rs:3613, 3711 | STALE-TEST (label collision)
home::reaches_formula_recalculate | C1 | Formulas tab has no "Tính lại sổ tính"; formula.recalculate is reachable only by F9 (shell.rs:2024). bindings.rs still claims a Ribbon path | ribbon.rs:2144-2183; bindings.rs:167 | STALE-TEST (+ bindings table lies to reachability)
home::reaches_formula_calculation_mode | C1 | formula.calculationMode was replaced by the "Calculation Options" popup (formulas.calculationOptions) | ribbon.rs:2146-2173; bindings.rs:152 | STALE-TEST (same)
ribbon::borrowed_ribbon_switches_tabs_and_reports_unavailable_controls_as_disabled | C1 | "Gộp ô" was disabled when merge was unimplemented; 341e981 implemented home.mergeCenter, so it is enabled (probe) | ribbon.rs:3287-3297 | STALE-TEST
ribbon::borrowed_ribbon_dispatches_sheet_commands_and_can_collapse_for_editing | C1 | "Màu thẻ trang" now opens a colour palette popup, not a dialog with "Hủy". It is also at x=1099-1226, off-screen in the 1000px harness (probe) | ribbon.rs:3014-3043 | STALE-TEST
insert::reaches_insert_hyperlink | C6 off-screen | "Liên kết" is at x=1925-2003 (probe); the default harness is 1000px and even 1920px does not show it. The pointer click misses, so no dialog opens | ribbon.rs:1543-1597; probe | STALE-TEST (needs scroll_to_me); UX question: the Insert tab overflows at 1920px
insert::reaches_insert_remove_hyperlink | C6 | same | same | STALE-TEST
insert::reaches_insert_note | C6 | "Sửa ghi chú" at x=1925-2025 with a 1920px window, so the click misses and no note dialog opens (probe) | same | STALE-TEST
insert::reaches_insert_remove_note | C6 | same | same | STALE-TEST
insert::reaches_insert_symbol | C6 | "Chèn ký hiệu" at x=2028-2147 is off-screen, so the popup never opens and "²" is never shown | same | STALE-TEST
comments::reaches_review_convert_to_comments | C6 | adds the note through Insert > "Sửa ghi chú", which is off-screen at 1920px. Added after 341e981 (e55e6ca), so it has never passed | comments.rs:113-119; probe | TEST-HARNESS (authoring error)
view::reaches_view_custom_views | C6 | at 1000px "Chế độ xem tùy chỉnh" is at x=909-1082; its centre (995) is past the ribbon's visible edge (clipped at about 984), so the click misses. Moved by the 3-column Window group | 2927ee8 (#66); probe | STALE-TEST (needs scroll_to_me or a wider harness)
data::reaches_data_subtotal | C6 | the test uses support::harness() (1000px) and data.rs's open_data_tab never resizes. "Tổng phụ" is at x=1740, so the click misses. At 1920 the popup and "Tổng (SUM)" work (probe). Has never passed | data.rs:131,15-19; c579889 | TEST-HARNESS (authoring error)
bigfeatures::reaches_pivot_recommend | C7 | looks up the untranslated English literal "Recommended PivotTables"; the button is named translate("Recommended\nPivotTables")="Đề xuất\nPivotTable". Has never passed | bigfeatures.rs:118; ribbon.rs:969; 975866a | TEST-HARNESS (authoring error)
bigfeatures::reaches_analysis_describe | C2 prefill | the range field is prefilled with the active cell "A6" and starts focused; the test clicks (caret to end) and types: "A6A1:A3" | sheet_tabs.rs:788 suggest(), :478-491; b28dcb3 (#58) | PRODUCT-BUG (initial select-all broken, see C2) + STALE-TEST (no Ctrl+A)
bigfeatures::reaches_whatif_data_table | C2 | "A1"+"C1:D2" = "A1C1:D2" | same | PRODUCT-BUG + STALE-TEST
bigfeatures::reaches_whatif_goal_seek | C2 | targetCell prefilled "A3" -> "A3A1" | sheet_tabs.rs:789 | PRODUCT-BUG + STALE-TEST
data_outline::reaches_data_consolidate | C2 | sources prefilled "B3" -> "B3B1:B2" -> "`B` at position 2". **Not** a whole-column rejection (RT-X-08) | sheet_tabs.rs:788 | PRODUCT-BUG + STALE-TEST
files::reaches_collab_lock_range | C2 | range prefilled "A1" -> "A1A1:A1" -> "Định dạng vùng dữ liệu không hợp lệ" | sheet_tabs.rs:788; probe | PRODUCT-BUG + STALE-TEST
objects::reaches_sparkline_clear | C2 | range prefilled with the selection "A1:A2" -> "A1:A2B1:B2" -> invalid range | sheet_tabs.rs:788 | PRODUCT-BUG + STALE-TEST
bigfeatures::reaches_solver_run | C3 dialog jump | Solver has more than 7 fields, so it uses the scrolling dialog, which moves up about 37px after opening (267->230). The click on "Ô mục tiêu" lands on the stale position and focus is lost, so "A1" goes nowhere. The objective stays as the prefilled "A3" (empty): "objective cell must contain a formula" (probe). Once C3 is fixed it hits C2 ("A3A1") | 3836221 (#58, "dialogs with >7 fields scroll"), b28dcb3 | TEST-HARNESS (stale coordinates) + minor product layout jitter; UNSURE whether users notice
objects::reaches_chart_update | C3 | chart.update has 8 fields, scrolls and jumps 22px; the click on "ID biểu đồ" misses, focus is lost, the id stays "" and the result is "Không tìm thấy biểu đồ" (probe). chart_delete (1 field) passes | same | TEST-HARNESS + minor jitter (UNSURE)
bigfeatures::reaches_pivot_update | C4 a11y | 4 column-picker ComboBoxes (rows/columns/values/filters) have no accessible name, so the kittest a11y check panics | sheet_tabs.rs:858 `ComboBox::from_id_salt` with no label; b28dcb3 (#58) | PRODUCT-BUG (a11y, violates ui/accessibility "Every control exposes role, name")
data_outline::reaches_data_filter_by | C4 | Letter picker for filterBy.column, unnamed | sheet_tabs.rs:816,858 | PRODUCT-BUG
editing_tools::reaches_data_remove_duplicates | C4 | Letters picker for columns, unnamed | sheet_tabs.rs:815,858 | PRODUCT-BUG
table_design::reaches_table_total_function | C4 | Name picker for table.totalFunction column, unnamed | sheet_tabs.rs:814,858 | PRODUCT-BUG
data::reaches_data_text_to_columns | C5 opens dialog | data.textToColumns now opens its dialog instead of running on defaults, so there is no outcome and unwrap(None) at data.rs:31 | shell.rs:1896; b28dcb3 (#58) | STALE-TEST
files::reaches_history_version_save | C5 | history.versionSave now opens a dialog | shell.rs:1901; b28dcb3 | STALE-TEST
files::reaches_history_version_list | C5 | history.versionList opens the versions window | shell.rs:1863-1865; 36a09f7 (#65) | STALE-TEST
review::reaches_review_protect_sheet | C5 | review.protectSheet opens a dialog | shell.rs:1898; b28dcb3 | STALE-TEST
review::reaches_review_spelling | C5 | review.spelling opens the spelling walk-through dialog | shell.rs:1859-1861; 7ff91d6 (#66) | STALE-TEST
protection::reaches_review_allow_edit_ranges | C5 | review.allowEditRanges opens a dialog | shell.rs:1900; b28dcb3 | STALE-TEST
protection::reaches_review_unprotect_sheet | C5 | "Protect sheet" opens a dialog, so the sheet is never protected (assert at :46). Unprotect also needs a password now (8ec308b) | shell.rs:1898-1899; b28dcb3, 8ec308b (#66) | STALE-TEST
home::reaches_home_manage_rules | C5 | home.manageRules opens the Manage Rules window, so last_outcome is None (home.rs ok()) | shell.rs:1855-1857; bfcd56b (#65) | STALE-TEST
commands::no_colour_is_written_outside_the_token_module | C8 arch | Colour literals outside theme.rs: grid.rs:2144,2219,2221,2223 (CF scales/icons, bfcd56b #65), grid.rs:2464,2479,2482 (page-break preview, 0f97758 #65), grid.rs:2541 (trace arrows, e1ec14d #64), grid.rs:4012 (56325e0 #68), gridcraft/icons.rs:719-722,1342 (AI icon, 2aede63 #67), assist/connect.rs:239 (b3e26a9 #67) | HEAD line numbers | PRODUCT-BUG (theming rule; visible only when the theme changes)
commands::the_interface_changes_the_document_only_through_session_execute | C8 | UI calls `session.active_id()`, which is not in ALLOWED. It is read-only (`Option<DocumentId>`) | shell.rs:593,689,3110,3668,3677; c5db788 (#60), 2aede63, 36a09f7, e1ec14d | STALE-TEST (add to ALLOWED with justification) or a trivial product rewrite; harmless
documented::every_test_in_this_suite_is_named_in_the_document | C9 doc | docs/interface-testing.md names none of 175 tests added after 7bd6130 (data, table_design, view, formulas_audit, ...) | documented.rs:73 | DOC DEBT (update the doc; the test is correct)
drawn::the_shell_with_an_empty_workbook_matches_its_recording | C10 | Recordings date from d2896d9 (12/12). Diff of about 95k px = the intentional chrome redesign (wordmark removed, new Home ribbon, AI button); seen in shell-empty.png vs .new.png. Ubuntu and Windows both passed at 7bd6130 | tests/recorded/*.png | STALE-TEST (re-record after human visual review); not PLATFORM
drawn::a_committed_value_matches_its_recording | C10 | same (89k px) | same | STALE-TEST

## Summary by root cause (59 = 25+8+1+6+2+4+8+2+1+2; the 36 baseline failures plus 23 new)
- **C1 Home/ribbon redesign 341e981 (25, all baseline):** the tests expect the old flat buttons. Home, Data, Review and View now render through
  hand-drawn functions (ribbon.rs:597-606). The `HOME/DATA/REVIEW/VIEW` control! tables and the 193 `PathKind::Ribbon` bindings render nothing
  for those tabs. So "the key exists in ribbon.rs/bindings.rs" does **not** mean the control exists, which also misleads reachability (RT-CI-03).
  Fix: update the tests to open the popup first and click the real item, or route the hard-coded menu strings through `t!()` (RT-CI-04) and
  query by key. 3 of these also expose a real a11y bug: combo_button uses the value as the accessible name (widgets.rs:342).
- **C2 prefill concatenation (6, new, b28dcb3 #58):** a real **PRODUCT-BUG**. The probe opened Lock range with A1 selected and typed
  "B2:C3" without clicking: the result was "A1B2:C3". c37af37's select-on-focus checks `gained_focus()` (sheet_tabs.rs:478) *before*
  `request_focus()` (:489-491). egui 0.37 defines `gained_focus = !had_focus_last_frame && has_focus` (memory/mod.rs:882), so the
  auto-focused first field never gets select-all; fields reached later by click or Tab do. Product fix: select the text when issuing the
  initial focus. A product fix alone will **not** make these tests green: clicking an already-focused field puts the caret at the click point.
  The bigfeatures/data_outline/files/objects helpers also need the Ctrl+A that the editing_tools/axis_format helpers already do. Not RT-X-08.
- **C3 scrolling-dialog jump (2, new, 3836221 #58):** dialogs with more than 7 fields move up 22-37px a frame after opening. The kittest
  pointer click hits the stale position, focus is lost and the typing is dropped. Fix the tests (focus via accesskit, or an extra run() before
  clicking). Possible minor product jitter, user impact UNSURE.
- **C4 unnamed column pickers (4, new, b28dcb3):** `egui::ComboBox::from_id_salt(...)` at sheet_tabs.rs:858 has no label. PRODUCT-BUG
  against ui/accessibility "Every control exposes role, name". Fix: label it (e.g. `.labelled_by` the field label). These tests may hide
  later failures once the a11y check passes.
- **C5 the command now opens a dialog or window (8, new):** b28dcb3 (textToColumns, versionSave, protectSheet, allowEditRanges),
  7ff91d6 (spelling), 36a09f7 (versionList), bfcd56b (manageRules). Intentional, so STALE-TEST: drive the dialog.
- **C6 control off-screen or clipped (8):** the Insert tab's "Links and notes" group is at x≈1925-2147, past even a 1920px window. View
  "Custom Views" is clipped at 1000px after 2927ee8. Fix the tests with scroll_to_me() (editing_tools already does this). data_subtotal and
  convert_to_comments were authoring errors and never passed. UX question: should the Insert tab need scrolling at 1920px?
- **C7 untranslated label (1):** pivot_recommend queries English text; it has never passed. Fix the test.
- **C8 architecture tests (2):** colour literals outside theme.rs come from #64/#65/#67/#68 (PRODUCT fix: move them to tokens). `active_id` is
  read-only (c5db788 #60, +3). Either add it to ALLOWED, which needs reviewer sign-off because it changes a guardrail, or use
  `active_document()`.
- **C9 (1):** docs/interface-testing.md lacks 175 test names. Fix the doc.
- **C10 (2):** drawn recordings are stale after the redesign (visual diff checked), not platform. Re-record after a human visual review.

Provenance: every failing test was added by an implementation commit (cilogs/origin.txt). None came from an "independent scenario tests (red
before implementation)" commit, and c7146ec is not referenced in openspec/changes. So updating them does not violate the AGENTS.md
independent-test rule, but the STALE verdicts still need PIC confirmation that the UI changes were intended. Note: 341e981 reached main through
#25 `update-vietsoft-workflow` (merge 68ff5dc), which AGENTS.md describes as tooling/docs-only "changes no spreadsheet behaviour". Preflight was
red 4652ca8..f4b89a6 and for PRs #58–#66, so the UI tests never ran in CI while these breakages landed.

Human/product decisions: (1) font combo naming: name it "Tên phông chữ", with the current font as its value; (2) custom hex colour cannot be
reached from the ribbon (palette only); (3) formula.recalculate is F9-only and calculationMode was replaced by calculationOptions, but
bindings.rs still claims ribbon paths for both; (4) hard-coded menu strings with inconsistent spelling (Xoá/Xóa, Tuỳ/Tùy, "...", "Xoá" used for
both Clear and Delete); (5) whether to add active_id to ALLOWED; (6) re-recording the snapshots; (7) whether the Insert ribbon at 1920px and
the dialog jump are acceptable UX; (8) severity of the C2 prefill bug (users typing straight into a range dialog get a corrupted address).

macOS (94 = the same 59 + 35 failing only on macOS, assurance job 161336075879): the samples show the session in "en-US" ("GIVEN: the session must use
vi-VN" left "en-US"; "Invalid formula at position 8"; "8,75" stays text). engine/src/locale.rs:171 reads LC_ALL/LC_MESSAGES/LANG. macOS
runners export LANG=en_US.UTF-8, while Ubuntu's C.UTF-8 is filtered out and Windows sets none, so vi-VN applies there. No workflow overrides
LANG. Inferred: the tests implicitly assume the vi-VN default; pin the locale in the test env. case_only_save_obeys_... is likely the
case-insensitive APFS filesystem (inferred).
