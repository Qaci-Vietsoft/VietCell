# Testing the interface

Interface behaviour is asserted in three ways, and the order below is the order of preference.

**The accessibility tree is preferred.** It is what assistive technology actually consumes, so an
assertion on it checks the thing a person relies on rather than a picture of it. It also survives
changes nobody cares about: a margin moving, a colour being renamed, a control being reordered.
A drawing can look correct while exposing nothing at all, and that failure is invisible to a
comparison of images.

**Drawn output is compared only where the drawing is the behaviour.** A recording breaks on any
change to any pixel, so every case costs attention for the life of the project. Two cases earn
that; a third would have to argue for itself.

**Some things no automated test here can judge.** Those are listed last, and they are listed so a
contributor knows they are their responsibility rather than assuming the suite covered them.

## Asserted on the accessibility tree

- `every_control_exposes_its_role_its_state_and_whether_it_is_editable` — every control reports a
  role a person can act on, the cell editor reports itself editable, and undo on a document with
  no history reports itself unavailable rather than merely looking greyed.
- `a_control_with_no_name_fails_the_run_and_is_named` — a control with no accessible name fails
  the run, and the failure says which widget. Every other test in the suite leans on this guard
  being active, which is why it is asserted rather than assumed.
- `control_names_come_from_the_translation_system` — a control carries the Vietnamese
  catalogue's wording and none carries the untranslated English source, so a label that skipped
  the translation system fails.

## Asserted on the document, with no display

- `typing_into_a_cell_reads_back_with_no_display_present` — the interface runs, accepts typed
  characters and commits them through the command layer with `DISPLAY` and `WAYLAND_DISPLAY`
  absent from the environment. The check runs in a child process, because removing a variable
  in-process is `unsafe` in this edition and the workspace forbids that.
- `one_frame_reads_cells_in_proportion_to_the_viewport_not_the_sheet` — a value in the sheet's
  last cell does not change how many cells one frame reads, and one frame reads a millionth of
  the sheet or less. Stated as a relation between two runs rather than as a number we chose, so
  it does not break when the window size or a row height changes.
- `arrow_keys_move_the_selection_and_stop_at_the_sheet_edge` — an arrow key moves the selection
  through the command layer, and at the top edge it stays put rather than wrapping to the last
  row. The movement set itself, including the page and Home/End cases at all four bounds, is
  covered by unit tests on `grid::selection`, which is a pure function and needs no interface.

## Asserted on the editing surfaces

- `text_typed_in_one_surface_appears_in_the_other_and_reaches_the_cell` — while a cell is being
  edited there are two editable surfaces, the cell and the formula bar, they show the same text,
  and committing puts the value in the cell under Vietnamese decimal conventions.
- `committing_an_edit_goes_through_the_command_layer` — the edit leaves undo history, which only
  an executed command records. It also asserts a freshly opened document has nothing to undo, so
  the check cannot pass on a document that already had history.

## Asserted on undo and redo

- `undo_restores_the_cell_and_the_selection_and_redo_reapplies_it` — after an edit on B1, Ctrl+Z
  restores both what the cell held and where the selection was, and Ctrl+Y reapplies it. The
  selection half matters because a restored value under a moved cursor makes the next action
  unpredictable.
- `undo_is_reachable_by_a_control_as_well_as_by_the_keyboard` — clicking the control named
  "Hoàn tác" does what the shortcut does, so neither path is the only way in.

## Asserted on the status area

Read from the drawn text rather than from the accessibility tree, because the status area is
prose and not a control: there is no widget name to ask for.

- `a_partial_outcome_says_what_was_not_done_and_does_not_read_as_success` — the text names both
  the part that was done and the part that was not, and contains none of the wording a completed
  command gets.
- `an_unsupported_outcome_says_so_and_does_not_read_as_success` — it says it is not supported and
  says what, translated.
- `a_completed_command_is_the_only_thing_that_reads_as_success` — a completed command does carry
  that wording, so the two comparisons above are comparing against something real.
- `an_invalid_formula_reaches_the_status_area_from_a_real_command` — typing a formula is
  declined by the registry rather than silently accepted, so the path is exercised end to end and
  not only through a constructed outcome.

## Asserted on the status bar's selection aggregates

Written by an independent testing session from the approved `add-status-bar-aggregates` delta,
before the feature was implemented. Read from the accessibility tree (a label's text is its
value). Each test runs in a child process whose platform configuration and data directories
(`APPDATA`, `LOCALAPPDATA`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME`, `USERPROFILE`) point at a
fresh temporary directory. Provided the implementation derives its settings location from those
variables, a persisted aggregate choice does not leak into another test or into the real
application's settings.

- `enabling_maximum_from_the_status_menu_survives_reopening_the_application` — "Lớn nhất" turned
  on from the status bar's right-click menu in one process, which then closes the shell through
  `on_exit`, is still on in a second process sharing only the user profile directory; selecting
  A1:A2 holding 3 and 8 there shows "Lớn nhất: 8".
- `turning_sum_off_hides_it_and_keeps_average_and_count` — with "Tổng" turned off, a numeric
  selection shows no "Tổng: ..." but still shows "Trung bình" and "Đếm".
- `a_mixed_range_under_vi_vn_shows_average_count_and_sum_in_vietnamese_notation` — 1000, 234,5
  and "ghi chú" under vi-VN show "Trung bình: 617,25", "Đếm: 3" and "Tổng: 1.234,5": Đếm counts
  every non-empty cell, the others only numbers.
- `aggregate_numbers_follow_the_locale_in_use_not_a_fixed_notation` — the same data under en-US
  shows "Tổng: 1,234.5", so the vi-VN notation is the locale's and not hard-coded.
- `a_text_only_range_shows_only_the_count` — two text cells show "Đếm: 2" and hide Tổng and
  Trung bình rather than showing 0.
- `a_single_cell_selection_shows_no_aggregates` — a two-number selection shows aggregates, and
  selecting A1 alone then shows none.
- `selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds` — clicking the header
  of column A, which holds five numbers, shows their sum, and the frames that compute it cost
  under 50 ms more than an ordinary frame.

## Asserted as reachability demonstrations

One per binding, found by name by `cargo xtask reachability`: a test called `reaches_<command>`
demonstrates that command. Each activates the control a person would use and asserts the document
changed through the session rather than on screen, because a control that repainted something
without executing its command would pass a visual check. Finding the control by its translated
name is also what makes renaming a control fail its test instead of silently unbinding the
command.

- `reaches_file_new` — the new workbook control opens a document rather than leaving the old one.
- `reaches_history_undo` — the undo control undoes.
- `reaches_history_redo` — the redo control reapplies what undo took away.
- `reaches_document_close` — the close control closes, when there is nothing unsaved to lose.
- `reaches_cell_set` — the editing surface reaches the cell command.
- `reaches_assist_formula_draft` — typing a description after `=` sends nothing by itself; Tab
  (after confirming the consent disclosure) reaches the drafting command, the draft is shown
  unaccepted, and accepting it writes the formula through the ordinary cell command.
- `reaches_assist_formula_draft_from_the_formula_bar` — the same Tab trigger from the formula
  bar, the surface its own hint text points people at. egui's focus system claims Tab before any
  widget sees it, so the formula bar must ask for the key through its event filter or the hint
  promises something that never happens.
- `reaches_assist_formula_draft_in_description_mode_without_an_equals_sign` — the AI button opens
  a description field: plain Vietnamese with no `=`, typing sends nothing, Enter asks once, and
  accepting writes the formula into the active cell.
- `escape_closes_the_description_field_without_sending` — Escape leaves description mode and
  nothing is sent.
- `enter_in_the_formula_bar_commits_the_formula` — Enter in the formula bar enters what was
  typed. A single-line field gives up focus itself on Enter, so the check must be "left the field
  with Enter", not "focused and Enter pressed", which never fired.
- `function_names_complete_while_a_formula_is_typed` — `=su` offers SUM first and SUMIF among the
  matches; Enter takes the suggestion instead of entering the half-typed formula, and the
  completed formula then enters normally.
- `tab_still_leaves_the_formula_bar_when_the_draft_is_not_a_formula` — the other side of that
  claim: with a plain value in the bar there is no description to draft from, so Tab navigates
  away as it does everywhere else rather than being swallowed.
- `reaches_selection_set` — clicking a cell in the grid reaches the selection command.
- `the_toolbar_is_built_from_the_binding_table_and_not_alongside_it` — the toolbar draws exactly
  as many controls as the table declares, so removing an entry removes a control and the table
  cannot be accurate while the interface is wrong.

## Asserted on the interface source

Some rules are about what the code may contain rather than about what it does, and reading the
source is the only way to state them for every path at once rather than for the paths a test
happens to exercise.

- `the_interface_changes_the_document_only_through_session_execute` — of everything the shell asks
  of its session, only `execute` may change anything. A control that bypassed the command layer
  would work on screen and be unreachable from automation, which is the failure this prevents.
- `no_colour_is_written_outside_the_token_module` — no colour literal appears anywhere but
  `theme.rs`, so a theme can change every colour the shell draws. Contrast itself is asserted in
  `theme.rs`: every one of the seven foregrounds on each of the three backgrounds clears 4.5:1,
  and a colour token in neither list must be recorded as not being a text pair, which is where
  the 1px divider is accounted for.

## Compared as drawn output

Recordings live under `crates/ui/tests/recorded/`. They are produced by this repository's own
code, including the GridCraft widgets attributed in ATTRIBUTION.md. To re-record after an intended change:

```text
UPDATE_SNAPSHOTS=1 cargo test -p vietcell-ui --test it matches_its_recording
```

The previous image is kept as `<case>.old.png`. A failed comparison leaves `<case>.new.png` and
`<case>.diff.png`; all three are gitignored, and only the recordings are committed.

- `the_shell_with_an_empty_workbook_matches_its_recording` — the shell over an empty workbook.
- `a_committed_value_matches_its_recording` — the same shell after a value is committed to A1.
- `an_altered_drawing_fails_names_the_case_and_leaves_both_images` — a changed drawing fails the
  comparison, the failure names the case, and both the produced image and the difference are left
  behind. Run against a throwaway copy of a recording, so the committed ones are untouched.

## Asserted about this document

- `every_test_in_this_suite_is_named_in_the_document` — every `#[test]` in the suite is named
  above. A test the document never mentions means the hand-checked list below may be asking a
  contributor to check something already covered.
- `nothing_listed_as_hand_checked_has_an_automated_test` — nothing in the hand-checked list names
  a test that exists, so the list cannot quietly become a list of things that are in fact
  automated.

## Sheet operations

- `reaches_sheet_add` ? creates a sheet through its menu and dialog.
- `reaches_sheet_activate` ? selects a sheet by its tab.
- `reaches_sheet_rename` ? renames the active sheet and edits it afterwards.
- `reaches_sheet_copy` ? copies a sheet with data.
- `reaches_sheet_move` ? changes tab order using an exact position.
- `reaches_sheet_delete` ? deletes a sheet and restores it with undo.
- `reaches_sheet_visibility` ? hides and shows a sheet while keeping a visible selection.
- `reaches_sheet_tab_colour` ? sets a tab colour through the dialog.

- `sheet_dialog_escape_cancels_without_changing_the_workbook` ? Escape cancels a sheet dialog and returns to editing.

## Reused ribbon

- `borrowed_ribbon_switches_tabs_and_reports_unavailable_controls_as_disabled` ? the reused
  ribbon switches all tabs and exposes unavailable commands as disabled controls.
- `borrowed_ribbon_dispatches_sheet_commands_and_can_collapse_for_editing` ? a ribbon control
  opens a real sheet command dialog; collapsing the ribbon keeps cell editing usable.

The file ribbon dispatches real commands through an injected native picker:
`reaches_file_open`, `reaches_file_save`, `reaches_file_save_as`, and
`reaches_file_export_csv` check imported values and the bytes written on disk.
`cancelling_native_path_selection_keeps_changes_and_creates_no_file` checks cancellation.
`case_only_save_confirmation_can_cancel_then_replace_on_a_folded_filesystem` checks actual
filesystem behavior: cancel and explicit replacement on a case-insensitive volume, or a separate
file with the original intact on a case-sensitive volume. Hosted Windows and Linux cover both.
`reopening_csv_in_the_interface_keeps_edits_and_skips_a_second_import` checks activation,
document count and retained edits through the same path picker. `read_only_open_can_cancel_then_import_and_save_to_a_different_file`
cancels a read-only offer, accepts a second offer, imports with typing options and saves edits
to another path while preserving the source.
`csv_export_options_write_chosen_unicode_encoding_bom_and_separator` chooses UTF-16BE,
BOM and comma through the actual controls and checks bytes, reimport and the shared report.
`csv_export_legacy_failure_preserves_file_and_can_retry_with_utf8` checks a located unrepresentable-letter
failure with the previous file intact, then retries successfully from the same dialog.
`csv_export_options_cancel_without_writing_or_moving_the_selection` checks modal keyboard
isolation and cancellation without output or document changes.

Home controls are exercised against document styles, values and undo: `reaches_home_bold`, `reaches_home_italic`, `reaches_home_underline`, `reaches_home_align_left`, `reaches_home_align_center`, `reaches_home_align_right`, `reaches_home_wrap_text`, `reaches_home_fill_color`, `reaches_home_font_color`, `reaches_home_font_name`, `reaches_home_font_size`, `reaches_home_borders`, `reaches_home_currency`, `reaches_home_percent`, `reaches_home_decimal_increase`, `reaches_home_decimal_decrease`, `reaches_home_clear`, `reaches_home_fill_down`.

`reaches_file_from_template` creates the class-list workbook through the template gallery.
`csv_preview_can_preserve_columns_as_text_and_cancel_without_opening_a_document` checks preview cancellation and text typing before commit.
`csv_preview_reads_defaults_in_the_active_data_locale` checks that an English data locale reads
dot decimals and month-first dates identically in the preview and the imported workbook.
`csv_column_type_pickers_keep_identifiers_override_dates_and_skip_values` selects the actual
column controls, checks exact phone/identifier text, day-first override under an English locale,
located mismatch warnings and skipped values. `csv_preview_can_type_columns_beyond_the_first_window`
changes the preview start, skips and restores column 17, then commits it as text without moving it.
`csv_formula_checkbox_is_opt_in_and_imports_without_calculation` imports formula-looking text
with defaults, explicitly enables interpretation on a second import, sees the no-evaluation
notice, and checks that the resulting formula still has a blank cached value.
`csv_separator_preview_reports_warnings_and_rechecks_an_override_before_commit` checks
quoted-separator inference, a located mixed-line-ending warning, disabled import for a delimiter
that makes quoting invalid, and re-reading after the user returns to automatic detection.

`reaches_insert_hyperlink` and `reaches_insert_remove_hyperlink` exercise link creation,
undo and removal through the Insert ribbon, checking document links and Vietnamese display text.

`reaches_file_export_ods` exports Vietnamese text, opens the ODS through File, edits it and
saves as XLSX, then checks the original ODS bytes. `reaches_home_number_format` changes
the display code and undoes it. `reaches_insert_symbol` chooses a gallery character,
appends it to text and undoes the insertion.

`reaches_data_set_locale` switches number and date display between English and Vietnamese
in File settings, preserving cell values and undo history.

`reaches_edit_format_painter` copies a source cell's style onto a blank destination.
`reaches_home_clear_format` keeps the value and undoes the format reset.
`reaches_home_fill_right` fills a selected horizontal range and undoes the edit.

`reaches_edit_find` uses Ctrl+F to search without Vietnamese accents and verifies
that the matching cell becomes active while its content is retained.

`reaches_edit_copy`, `reaches_edit_cut` and `reaches_edit_paste` drive the Home controls,
clipboard host events and undo. The headless paste test supplies the native event that follows
the viewport clipboard request.

`reaches_home_auto_sum`, `reaches_formula_insert_function` and
`reaches_formula_recalculate` drive formula controls, verify calculated values and undo.

`reaches_formula_calculation_mode` selects manual calculation in the formula controls.

`reaches_formula_define_name` creates a name from the selection, selects it in the manager
and edits its definition. `reaches_formula_delete_name` selects a name, deletes it and undoes.

`ctrl_f1_returns_space_to_the_sheet_without_interrupting_editing` checks ribbon collapse,
extra visible rows, continued cell editing and restoring the ribbon with Ctrl+F1.
`compact_home_keeps_fourteen_readable_rows_and_named_controls_on_small_windows` checks
720/1000/1440px windows, dense-grid usability and accessible format-toggle state.
`formula_bar_function_button_inserts_a_calculated_formula` exercises the formula bar action
through the function dialog and verifies its calculated result.

Windows drawing comparisons require zero differing pixels. The Linux software renderer is
allowed six failing pixels at the existing colour threshold, measured in run 48589188965
for both compact-UI cases. An intentionally changed drawing must still fail and leave its
comparison images. CI uploads failed comparison images for inspection.

`reaches_file_formats` verifies the translated read/save/export listing without changing
the document. `file_preview_uses_content_for_mislabelled_csv_and_xlsx` checks that CSV named
XLSX receives an import preview while XLSX named CSV opens as a workbook.
`reaches_insert_note` and `reaches_insert_remove_note` exercise the actual note controls,
preserve the underlying cell value and verify undo.
`legacy_encoding_override_redecodes_the_preview_before_import` changes from a UTF-8
interpretation with replacements to VNI and commits the decoded Vietnamese cells.
`many_decoding_warnings_keep_the_import_action_reachable` opens a thousand damaged CSV
fields under strict glyph checking, reaches Import and verifies the retained replacement data.
`data_ribbon_import_uses_the_same_legacy_preview_and_command` enters from Data and imports
VNI Vietnamese, identifiers and comma decimals through the same preview and `file.open`.
`reaches_page_setup` edits print scaling through the schema-driven dialog;
`reaches_page_print_area` takes the actual selection. `reaches_print_preview` opens and
closes paginated page cards, and `reaches_file_export_pdf` writes a PDF through the native
picker abstraction without changing cell contents.
`reaches_print_printers` lists an injected printer and `reaches_print_submit` hands a generated
PDF to an injected spooler with default-printer settings. Tests never send a job to real hardware.
`vietnamese_header_preset_opens_a_validated_pdf_date_dialog` selects the translated preset,
rejects an impossible date and exports with Vietnamese date input.
`preview_exports_the_same_explicit_date_and_header_fields` verifies that preview export keeps
the chosen date, header fields and appended note pages and produces exactly the headless PDF bytes.
`grid_wrapped_vietnamese_height_matches_print_and_cache_refreshes_after_undo` compares rendered
grid height with pagination, verifies that auto-height does not write document metadata, keeps
the cache across selection changes and refreshes after formatting/undo. Sparse-index and geometry
tests check custom imported sizes, hidden runs and keyboard movement across them.
U+FFFD has a VietCell procedural fallback glyph; strict checks for all other missing glyphs
remain enabled. Long warning lists use a bounded scrolling view.

`reaches_file_recovery_record` captures from the File ribbon and preserves the modified document.
`reaches_file_recovery_restore` focuses the Vietnamese startup action through AccessKit, presses
Enter, and verifies restored content, an unset save path and unchanged original bytes.
`reaches_file_recovery_defer` keeps the copy for later without replacing current cells.
`reaches_file_recovery_list` dismisses with Escape and reopens the offer from File.
Separate shell logic tests exercise the timer without painting, focus loss and exit with an
uncommitted editor draft. Recovery uses read-only document/storage access and `execute_for`,
which enters the same registry validation and transaction path as `execute`.

`reaches_edit_find_all` searches Vietnamese names without accents and preserves workbook content.
`find_all_formula_search_keeps_failed_parameters_and_retries_from_the_dialog` retains an unmatched
query, switches to stored-formula search and retries without changing calculated values.
`reaches_edit_replace` replaces multiple text cells and undoes the whole replacement once.
`reaches_edit_go_to` opens Go To with Ctrl+G and moves the active cell to the typed address.
`reaches_edit_go_to_special` opens Go To Special from the Home tab and selects the blank cells of the used range.
`reaches_edit_paste_special` copies a formula, opens Paste Special from the Home tab, pastes its value only and undoes it in one step.
`replace_shortcut_can_remove_text_and_escape_cancels_without_changing_the_sheet` exercises Ctrl+H,
empty replacement, an explicit search range and Escape cancellation.
`partial_replace_closes_after_a_real_edit_and_preserves_formula_cells_and_one_step_undo` checks
the partial outcome, retained formula results, dialog closure and a single undo.
`reaches_edit_fill` extends two numeric seeds from the dialog and undoes all added cells.
`reaches_data_sort` preserves a header, sorts Vietnamese names and keeps row values together.
`reaches_data_remove_duplicates` explicitly chooses comparison columns and a header, ignores case,
keeps Vietnamese accent distinctions and undoes the row compaction. These controls are activated
through AccessKit focus and Enter; Apply is also confirmed by keyboard.
`sorting_a_narrow_column_waits_for_an_explicit_expansion_choice` preserves the original rows
until expansion is chosen, then moves adjacent values with the sort key.
`filling_right_continues_the_vietnamese_weekday_list_across_the_week_boundary` exercises the
translated direction picker and the Saturday/Sunday/Monday sequence.

`ctrl_g_goes_to_a_name_on_another_sheet` opens Go To with Ctrl+G, types a defined name that
points at another sheet and checks that sheet is activated with exactly B2:B13 selected.
`f5_goes_to_x200_and_scrolls_the_grid_to_it` opens Go To with F5, goes to X200 and checks the
active cell and that the grid now draws row 200 and cell X200, which it did not draw before.
`ctrl_g_to_an_unknown_name_keeps_the_selection_and_reports_it` checks an undefined name is
refused and leaves the selection where it was.
`home_go_to_special_blanks_selects_exactly_a3_and_b2` uses the Home Go To Special button and the
blanks choice and checks only the two empty cells of the selected table become selected.

`reaches_column_format` sets decimal-comma widths, hides several columns, verifies keyboard
navigation skips them and undoes the hide while retaining the size.
`reaches_row_format` sets heights, hides rows, skips them by keyboard and combines show/reset
in one undoable operation. `axis_dialog_errors_keep_parameters_and_escape_preserves_the_workbook`
checks invalid grouping, retained fields and cancellation after correction.

## Everyday keyboard shortcuts

Independent scenario tests for `add-everyday-keyboard-shortcuts`, written from its approved
proposal and delta before implementation. Each drives real key events through the shell and
reads the workbook, the selection or the editing surfaces.

- `ctrl_semicolon_enters_todays_date_in_vietnamese_format` — Ctrl+; puts today's date as
  dd/mm/yyyy in the cell editor under vi-VN, and Enter stores it as a date value shown that way.
- `alt_enter_breaks_the_line_inside_the_cell` — Alt+Enter inserts a line break while editing; Enter
  commits both lines to A1 and moves to A2.
- `f4_cycles_the_reference_under_the_caret` — two F4 presses with the caret in `B2` of
  `=SUM(B2:B5)` give `=SUM(B$2:B5)` without committing.
- `f4_outside_a_reference_changes_nothing` — F4 while editing plain text leaves the draft alone.
- `ctrl_a_selects_the_data_region_then_the_whole_sheet` — Ctrl+A from B2 selects A1:C4, then the
  whole sheet.
- `ctrl_page_down_skips_a_hidden_sheet` — Ctrl+PageDown from "Tháng 1" opens "Tháng 3", skipping
  the hidden "Tháng 2".
- `ctrl_page_down_on_the_last_sheet_stays_without_error` — Ctrl+PageDown on the last sheet stays
  there and reports no failure.
- `ctrl_9_hides_the_selected_rows_and_one_undo_restores_them` — Ctrl+9 hides rows 3 and 4 only;
  one undo shows both again.
- `ctrl_minus_on_a_partial_selection_deletes_nothing_and_explains` — Ctrl+Minus on B2:C3 moves no
  data, records no history and draws a message naming rows and columns.
- `alt_equals_sums_the_cells_above` — Alt+= then Enter leaves `=SUM(A1:A3)` showing 6 in A4.
- `shortcut_table_matches_the_handled_keys` — `docs/keyboard-shortcuts.md` lists every binding
  of the change and the existing shortcuts, and each binding of the change is driven and must
  leave its command's effect.
Autofit is checked by double-clicking header boundaries and through Home > Định dạng. Widths are
compared with the text measured in the harness fonts plus the cell inset. Heights use the drawn row
header and the ink of every line.
`double_clicking_a_cell_still_opens_the_editor` is the control that proves the harness delivers a
double-click. `double_clicking_a_column_boundary_fits_its_longest_text` fits column B to its
longest Vietnamese text.
`double_clicking_a_selected_column_boundary_fits_every_selected_column_to_its_own_text` fits each
of columns A to C to its own text and undoes all three in one step.
`double_clicking_an_empty_column_boundary_restores_the_standard_width` returns an empty, widened
column to the default width.
`double_clicking_a_column_of_5000_characters_clamps_to_the_maximum_width` stops at the maximum
column width without an error.
`double_clicking_a_row_boundary_fits_three_wrapped_lines_with_stacked_diacritics` grows a clipped
row until every line and stacked mark is visible.
`reaches_home_autofit_column_width_and_undoes_it_in_one_step` and `reaches_home_autofit_row_height`
reach both ribbon entries; one undo restores the previous width.
## Paste special (independent QA scenarios)

Written by the independent testing session from the approved `add-paste-special` proposal and
delta before implementation; see `openspec/changes/add-paste-special/test-report.md`.

- `paste_special_values_by_keyboard_drops_the_formula` — after copying `=1+1` from A1, Ctrl+Alt+V
  on C1 opens the dialog, "Giá trị" is chosen and confirmed, and C1 holds the number 2 with no
  formula.
- `paste_special_with_nothing_copied_changes_no_cell_and_reports` — with both clipboards empty,
  Ctrl+Alt+V changes no cell and reports that there is nothing to paste.
- `paste_special_from_another_applications_text_offers_only_values` — when the host supplies
  plain text "1\t2" and nothing was copied inside VietCell, the dialog offers "Giá trị", shows
  "Định dạng" locked with a reason, and does not paste the text straight away.

## Asserted per ribbon tab and dialog

Each `reaches_*` test below presses the control a person would use (opening its ribbon menu
or dialog first where the Excel-style ribbon puts it behind one) and asserts the document or
the session outcome changed; the others assert the named behaviour of that tab or dialog. They
are grouped by the file that holds them.

### `bigfeatures.rs`

- `reaches_chart_insert` — the control for chart insert reaches its command.
- `reaches_sparkline_insert` — the control for sparkline insert reaches its command.
- `reaches_pivot_create` — the control for pivot create reaches its command.
- `reaches_pivot_recommend` — the control for pivot recommend reaches its command.
- `reaches_home_analyze_data` — the control for home analyze data reaches its command.
- `reaches_whatif_goal_seek` — the control for whatif goal seek reaches its command.
- `reaches_analysis_forecast_sheet` — the control for analysis forecast sheet reaches its command.
- `reaches_analysis_describe` — the control for analysis describe reaches its command.
- `reaches_whatif_data_table` — the control for whatif data table reaches its command.
- `reaches_whatif_scenario_save` — the control for whatif scenario save reaches its command.
- `reaches_whatif_scenario_apply` — the control for whatif scenario apply reaches its command.
- `reaches_whatif_scenario_delete` — the control for whatif scenario delete reaches its command.
- `reaches_solver_run` — the control for solver run reaches its command.
- `reaches_pivot_refresh` — the control for pivot refresh reaches its command.
- `reaches_pivot_update` — the control for pivot update reaches its command.
- `reaches_pivot_insert_chart` — the control for pivot insert chart reaches its command.
- `reaches_pivot_delete` — the control for pivot delete reaches its command.

### `comments.rs`

- `reaches_review_reply_comment` — the control for review reply comment reaches its command.
- `reaches_review_resolve_comment` — the control for review resolve comment reaches its command.
- `reaches_review_delete_comment` — the control for review delete comment reaches its command.
- `reaches_review_show_comments` — the control for review show comments reaches its command.
- `reaches_review_convert_to_comments` — the control for review convert to comments reaches its command.
- `reaches_review_next_comment` — the control for review next comment reaches its command.
- `reaches_review_previous_comment` — the control for review previous comment reaches its command.

### `data.rs`

- `reaches_data_filter` — the control for data filter reaches its command.
- `reaches_data_clear_filter` — the control for data clear filter reaches its command.
- `reaches_data_reapply` — the control for data reapply reaches its command.
- `reaches_data_text_to_columns` — the control for data text to columns reaches its command.
- `reaches_data_flash_fill` — the control for data flash fill reaches its command.
- `reaches_data_trim_whitespace` — the control for data trim whitespace reaches its command.
- `reaches_data_column_stats` — the control for data column stats reaches its command.
- `reaches_data_validation` — the control for data validation reaches its command.
- `reaches_data_group` — the control for data group reaches its command.
- `reaches_data_ungroup` — the control for data ungroup reaches its command.
- `reaches_data_subtotal` — the control for data subtotal reaches its command.

### `data_outline.rs`

- `reaches_data_hide_detail` — the control for data hide detail reaches its command.
- `reaches_data_show_detail` — the control for data show detail reaches its command.
- `reaches_data_show_levels` — the control for data show levels reaches its command.
- `reaches_data_outline_settings` — the control for data outline settings reaches its command.
- `reaches_data_advanced_filter` — the control for data advanced filter reaches its command.
- `reaches_data_filter_by` — the control for data filter by reaches its command.
- `reaches_data_filter_view` — the control for data filter view reaches its command.
- `reaches_data_cleanup_suggestions` — the control for data cleanup suggestions reaches its command.
- `reaches_data_consolidate` — the control for data consolidate reaches its command.
- `reaches_data_relationship` — the control for data relationship reaches its command.

### `files.rs`

- `reaches_workbook_settings` — the control for workbook settings reaches its command.
- `reaches_history_version_save` — the control for history version save reaches its command.
- `reaches_history_version_list` — the control for history version list reaches its command.
- `reaches_history_version_restore` — the control for history version restore reaches its command.
- `reaches_collab_share` — the control for collab share reaches its command.
- `reaches_collab_lock_range` — the control for collab lock range reaches its command.

### `formulas_audit.rs`

- `reaches_formulas_trace_precedents` — the control for formulas trace precedents reaches its command.
- `reaches_formulas_trace_dependents` — the control for formulas trace dependents reaches its command.
- `reaches_formulas_remove_arrows` — the control for formulas remove arrows reaches its command.
- `reaches_formulas_show_formulas` — the control for formulas show formulas reaches its command.
- `reaches_formulas_error_checking` — the control for formulas error checking reaches its command.
- `reaches_formulas_evaluate_formula` — the control for formulas evaluate formula reaches its command.
- `reaches_formulas_watch_window` — the control for formulas watch window reaches its command.
- `reaches_formulas_calculation_options` — the control for formulas calculation options reaches its command.
- `reaches_formulas_calculate_sheet` — the control for formulas calculate sheet reaches its command.
- `reaches_formulas_list_names` — the control for formulas list names reaches its command.
- `reaches_formulas_select_precedents` — the control for formulas select precedents reaches its command.
- `reaches_formulas_select_dependents` — the control for formulas select dependents reaches its command.
- `reaches_formulas_trace_error` — the control for formulas trace error reaches its command.
- `reaches_formulas_define_lambda` — the control for formulas define lambda reaches its command.
- `reaches_formulas_eval_let` — the control for formulas eval let reaches its command.
- `reaches_formulas_vn_function` — the control for formulas vn function reaches its command.

### `grid_context_menu.rs`

- `right_clicking_a_cell_opens_a_menu_with_insert_and_delete_row` — right clicking a cell opens a menu with insert and delete row.
- `insert_row_from_the_context_menu_shifts_data_down` — insert row from the context menu shifts data down.
- `clear_contents_from_the_context_menu_blanks_the_selected_cell` — clear contents from the context menu blanks the selected cell.

### `grid_filter_values.rs`

- `filter_arrow_menu_lists_each_distinct_value_as_a_checkbox` — filter arrow menu lists each distinct value as a checkbox.
- `unchecking_a_value_then_confirming_hides_only_its_rows` — unchecking a value then confirming hides only its rows.
- `cancel_leaves_the_filter_unchanged` — cancel leaves the filter unchanged.

### `grid_selection.rs`

- `clicking_a_column_header_selects_the_whole_column` — clicking a column header selects the whole column.
- `clicking_a_row_header_selects_the_whole_row` — clicking a row header selects the whole row.

### `home.rs`

- `reaches_home_align_top` — the control for home align top reaches its command.
- `reaches_home_align_middle` — the control for home align middle reaches its command.
- `reaches_home_align_bottom` — the control for home align bottom reaches its command.
- `reaches_home_merge_cells` — the control for home merge cells reaches its command.
- `reaches_home_merge_across` — the control for home merge across reaches its command.
- `reaches_home_merge_center` — the control for home merge center reaches its command.
- `reaches_home_unmerge_cells` — the control for home unmerge cells reaches its command.
- `reaches_home_orientation` — the control for home orientation reaches its command.
- `reaches_home_conditional_format` — the control for home conditional format reaches its command.
- `reaches_home_clear_rules` — the control for home clear rules reaches its command.
- `reaches_home_format_as_table` — the control for home format as table reaches its command.
- `reaches_home_cell_style` — the control for home cell style reaches its command.
- `reaches_home_increase_font_size` — the control for home increase font size reaches its command.
- `reaches_home_decrease_font_size` — the control for home decrease font size reaches its command.
- `reaches_home_strikethrough` — the control for home strikethrough reaches its command.
- `reaches_row_insert` — the control for row insert reaches its command.
- `reaches_row_delete` — the control for row delete reaches its command.
- `reaches_column_insert` — the control for column insert reaches its command.
- `reaches_column_delete` — the control for column delete reaches its command.
- `reaches_home_increase_indent` — the control for home increase indent reaches its command.
- `reaches_home_decrease_indent` — the control for home decrease indent reaches its command.
- `reaches_home_double_underline` — the control for home double underline reaches its command.
- `reaches_home_shrink_to_fit` — the control for home shrink to fit reaches its command.
- `reaches_home_manage_rules` — the control for home manage rules reaches its command.
- `reaches_home_new_cell_style` — the control for home new cell style reaches its command.

### `insert.rs`

- `reaches_insert_checkbox` — the control for insert checkbox reaches its command.
- `reaches_insert_table` — the control for insert table reaches its command.
- `reaches_cell_toggle_checkbox` — the control for cell toggle checkbox reaches its command.
- `reaches_insert_equation` — the control for insert equation reaches its command.

### `keyboard_shortcuts.rs`

- `ctrl_b_toggles_bold` — ctrl b toggles bold.
- `ctrl_i_toggles_italic` — ctrl i toggles italic.
- `ctrl_u_toggles_underline` — ctrl u toggles underline.
- `the_shortcuts_do_not_fire_while_editing_a_cells_text` — the shortcuts do not fire while editing a cells text.
- `ctrl_d_fills_down_from_the_cell_above` — ctrl d fills down from the cell above.
- `ctrl_r_fills_right_from_the_cell_to_the_left` — ctrl r fills right from the cell to the left.
- `ctrl_9_hides_the_selected_row_and_ctrl_shift_9_unhides_it` — ctrl 9 hides the selected row and ctrl shift 9 unhides it.
- `ctrl_0_hides_the_selected_column_and_ctrl_shift_0_unhides_it` — ctrl 0 hides the selected column and ctrl shift 0 unhides it.
- `ctrl_plus_inserts_a_whole_row_above_the_selected_row` — ctrl plus inserts a whole row above the selected row.
- `ctrl_minus_deletes_the_selected_whole_row` — ctrl minus deletes the selected whole row.
- `ctrl_shift_l_toggles_autofilter_on_the_selection` — ctrl shift l toggles autofilter on the selection.
- `ctrl_backtick_toggles_show_formulas` — ctrl backtick toggles show formulas.

### `macro_record.rs`

- `reaches_macro_record` — the control for macro record reaches its command.
- `reaches_macro_play` — the control for macro play reaches its command.
- `reaches_automation_script` — the control for automation script reaches its command.

### `objects.rs`

- `reaches_object_insert_image` — the control for object insert image reaches its command.
- `reaches_object_insert_shape` — the control for object insert shape reaches its command.
- `reaches_object_insert_icon` — the control for object insert icon reaches its command.
- `reaches_object_insert_smart_chip` — the control for object insert smart chip reaches its command.
- `reaches_object_insert_text_box` — the control for object insert text box reaches its command.
- `reaches_page_set_header_footer` — the control for page set header footer reaches its command.
- `reaches_object_insert_word_art` — the control for object insert word art reaches its command.
- `reaches_object_update` — the control for object update reaches its command.
- `reaches_object_delete` — the control for object delete reaches its command.
- `reaches_chart_update` — the control for chart update reaches its command.
- `reaches_chart_delete` — the control for chart delete reaches its command.
- `reaches_sparkline_clear` — the control for sparkline clear reaches its command.

### `pagelayout.rs`

- `reaches_page_layout_theme` — the control for page layout theme reaches its command.
- `reaches_page_layout_breaks` — the control for page layout breaks reaches its command.
- `reaches_page_set_background` — the control for page set background reaches its command.
- `reaches_page_clear_background` — the control for page clear background reaches its command.

### `prefill_selection_qa.rs`

- `goal_seek_first_field_is_replaced_by_typing_and_the_command_uses_the_typed_cell` — goal seek first field is replaced by typing and the command uses the typed cell.
- `data_table_consolidate_and_describe_first_fields_are_replaced_by_typing` — data table consolidate and describe first fields are replaced by typing.
- `clear_sparkline_field_is_replaced_by_typing` — clear sparkline field is replaced by typing.
- `lock_range_multi_cell_prefill_is_replaced_character_by_character` — lock range multi cell prefill is replaced character by character.
- `home_or_end_before_typing_inserts_at_the_caret_like_an_ordinary_field` — home or end before typing inserts at the caret like an ordinary field.
- `shift_tab_back_into_the_prefilled_first_field_selects_it_whole_again` — shift tab back into the prefilled first field selects it whole again.
- `clicking_back_into_the_prefilled_goal_seek_field_from_outside_selects_it_whole` — clicking back into the prefilled goal seek field from outside selects it whole.
- `clicking_inside_the_focused_consolidate_field_edits_in_place` — clicking inside the focused consolidate field edits in place.
- `reopening_a_dialog_with_a_new_selection_selects_the_new_prefill_whole` — reopening a dialog with a new selection selects the new prefill whole.
- `tabbing_to_the_multi_cell_changing_cells_field_replaces_it_character_by_character` — tabbing to the multi cell changing cells field replaces it character by character.
- `tabbing_into_an_empty_field_keeps_exactly_the_typed_text` — tabbing into an empty field keeps exactly the typed text.

### `prefill_selection_scenarios.rs`

- `typing_into_initially_focused_prefilled_field_replaces_the_suggestion` — typing into initially focused prefilled field replaces the suggestion.
- `tabbing_to_a_prefilled_field_and_typing_replaces_the_suggestion` — tabbing to a prefilled field and typing replaces the suggestion.
- `clicking_into_an_unfocused_prefilled_field_and_typing_replaces_the_suggestion` — clicking into an unfocused prefilled field and typing replaces the suggestion.
- `clicking_inside_the_focused_prefilled_field_places_the_caret_for_in_place_editing` — clicking inside the focused prefilled field places the caret for in place editing.
- `typing_into_an_empty_first_field_keeps_exactly_the_typed_text` — typing into an empty first field keeps exactly the typed text.

### `protection.rs`

- `reaches_review_unprotect_sheet` — the control for review unprotect sheet reaches its command.
- `reaches_review_allow_edit_ranges` — the control for review allow edit ranges reaches its command.
- `reaches_review_lock_cell` — the control for review lock cell reaches its command.

### `reachability.rs`

- `reaches_assist_connect` — the control for assist connect reaches its command.

### `review.rs`

- `reaches_review_spelling` — the control for review spelling reaches its command.
- `reaches_review_workbook_statistics` — the control for review workbook statistics reaches its command.
- `reaches_review_check_accessibility` — the control for review check accessibility reaches its command.
- `reaches_review_translate` — the control for review translate reaches its command.
- `reaches_review_new_comment` — the control for review new comment reaches its command.
- `reaches_review_protect_sheet` — the control for review protect sheet reaches its command.
- `reaches_review_protect_workbook` — the control for review protect workbook reaches its command.
- `reaches_review_add_to_dictionary` — the control for review add to dictionary reaches its command.
- `reaches_review_change_spelling` — the control for review change spelling reaches its command.

### `ribbon.rs`

- `formula_bar_has_a_visible_ai_assistant_button_that_opens_the_connect_dialog` — formula bar has a visible ai assistant button that opens the connect dialog.

### `status.rs`

- `a_failure_draws_a_warning_mark_that_no_other_outcome_draws` — a failure draws a warning mark that no other outcome draws.

### `table_design.rs`

- `reaches_table_header_row` — the control for table header row reaches its command.
- `reaches_table_total_row` — the control for table total row reaches its command.
- `reaches_table_first_column` — the control for table first column reaches its command.
- `reaches_table_last_column` — the control for table last column reaches its command.
- `reaches_table_banded_rows` — the control for table banded rows reaches its command.
- `reaches_table_banded_columns` — the control for table banded columns reaches its command.
- `reaches_table_style` — the control for table style reaches its command.
- `reaches_table_rename` — the control for table rename reaches its command.
- `reaches_table_resize` — the control for table resize reaches its command.
- `reaches_table_convert_to_range` — the control for table convert to range reaches its command.
- `reaches_table_total_function` — the control for table total function reaches its command.

### `table_filter_arrow.rs`

- `the_header_row_draws_a_filter_arrow_per_column` — the header row draws a filter arrow per column.
- `clicking_the_filter_arrow_and_sort_a_to_z_sorts_the_table_body` — clicking the filter arrow and sort a to z sorts the table body.

### `view.rs`

- `reaches_view_gridlines` — the control for view gridlines reaches its command.
- `reaches_view_headings` — the control for view headings reaches its command.
- `reaches_view_zoom100` — the control for view zoom100 reaches its command.
- `reaches_view_zoom` — the control for view zoom reaches its command.
- `reaches_view_freeze_top_row` — the control for view freeze top row reaches its command.
- `reaches_view_freeze_first_column` — the control for view freeze first column reaches its command.
- `reaches_view_unfreeze_panes` — the control for view unfreeze panes reaches its command.
- `reaches_view_normal` — the control for view normal reaches its command.
- `reaches_view_page_break_preview` — the control for view page break preview reaches its command.
- `reaches_view_page_layout` — the control for view page layout reaches its command.
- `reaches_view_freeze_panes` — the control for view freeze panes reaches its command.
- `reaches_view_split` — the control for view split reaches its command.
- `reaches_view_sheet_view` — the control for view sheet view reaches its command.
- `reaches_view_custom_views` — the control for view custom views reaches its command.

## Checked by hand
No automated test in this repository covers these. A contributor changing the interface is
responsible for them.

- Whether a Vietnamese label reads naturally, rather than merely being present and spelled with
  its diacritics. The translation check can see that a string was translated and that its
  characters survived; it cannot judge wording.
- Whether the window opens, resizes, moves between monitors and closes under a real window
  manager. The harness never opens a window.
- Whether a screen reader announces what the tree exposes, in the order a person expects. The
  tree is asserted; no screen reader is driven.
- Whether the embedded font renders a vowel carrying both a diacritic and a tone mark legibly at
  small sizes. Glyph coverage is checked; rendering quality is not.
- Whether two colours are distinguishable to someone with a colour vision deficiency. Contrast
  ratios are computable and will be checked; perceptual distinguishability is not.
