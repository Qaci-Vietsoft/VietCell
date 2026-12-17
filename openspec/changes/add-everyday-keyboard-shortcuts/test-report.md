# Test report — add-everyday-keyboard-shortcuts

Independent scenario tests, written by a separate testing agent **before implementation**.
The only spec inputs were `proposal.md` and `specs/ui/grid-view/spec.md`. The agent did not
read `tasks.md`, any `design.md`, or implementation history. It read UI code only to learn how
to drive the harness.

- Tested commit: `c69eb27f5e6897342ea1f1d41443a36cd098b100`. That is the G1 approval commit;
  no implementation exists yet. The red run was repeated on the tests' own commit, which adds
  only tests, documentation and this report; the results were the same.
- Test file: `crates/ui/tests/it/everyday_shortcuts.rs`, registered in `crates/ui/tests/it/main.rs`.
- Command:
  `CARGO_TARGET_DIR=<shared target> cargo test -p vietcell-ui --test it -- everyday_shortcuts`
- Lint: `cargo fmt -p vietcell-ui --check` and
  `cargo clippy -p vietcell-ui --tests -- -D warnings` are both clean.
- Status: **provisional pre-implementation evidence (red run), not accepted QA.** The built
  revision still needs a verification run after implementation.

## Result: 9 failed (red), 2 passed

| Scenario (spec) | Test | Result now | Reason |
| --- | --- | --- | --- |
| Ctrl+; nhập ngày theo vi-VN | `ctrl_semicolon_enters_todays_date_in_vietnamese_format` | FAIL | Ctrl+; is not handled: the editable surfaces show `[""]`, not a date |
| Alt+Enter xuống dòng trong ô | `alt_enter_breaks_the_line_inside_the_cell` | FAIL | Alt+Enter ends the edit instead of inserting a line break: A1 ends as `"Lớp"` alone (the in-cell editor is a single-line `TextEdit`) |
| F4 luân phiên tham chiếu | `f4_cycles_the_reference_under_the_caret` | FAIL | F4 is not handled while editing: the draft stays `=SUM(B2:B5)`. The GIVEN, caret inside `B2`, was verified first by typing a probe character |
| F4 ngoài tham chiếu không đổi gì | `f4_outside_a_reference_changes_nothing` | **PASS** | Passes because the behaviour is absent: nothing handles F4, so `"abc"` is untouched. It stays as a regression guard |
| Ctrl+A chọn vùng dữ liệu rồi cả trang tính | `ctrl_a_selects_the_data_region_then_the_whole_sheet` | FAIL | Ctrl+A is not handled: the selection areas stay `[]` |
| Ctrl+PageDown bỏ qua trang tính ẩn | `ctrl_page_down_skips_a_hidden_sheet` | FAIL | The active sheet stays "Tháng 1". Today Ctrl+PageDown only feeds cell movement |
| Ctrl+PageDown ở trang cuối | `ctrl_page_down_on_the_last_sheet_stays_without_error` | **PASS** | Passes because the behaviour is absent: no sheet switching exists, so the sheet stays and nothing fails. It stays as a regression guard |
| Ctrl+9 ẩn hàng đang chọn | `ctrl_9_hides_the_selected_rows_and_one_undo_restores_them` | FAIL | Rows 3 and 4 stay visible |
| Ctrl+Minus trên vùng không trọn hàng | `ctrl_minus_on_a_partial_selection_deletes_nothing_and_explains` | FAIL | No data moves and no history is recorded, but no message names rows and columns. The only new drawn text is extra row and column headers (`30`…`34`, `X`, `Y`), because egui's built-in keyboard zoom consumed Ctrl+Minus and zoomed out |
| Alt+= tính tổng phía trên | `alt_equals_sums_the_cells_above` | FAIL | A4 holds no formula after Alt+= and Enter |
| Bảng phím tắt khớp với phím đã cài | `shortcut_table_matches_the_handled_keys` | FAIL | `docs/keyboard-shortcuts.md` does not exist, and none of the 19 bindings of the change leaves its effect (list below). The Ctrl+B control passes, so the driving code works |

The shortcut-table test reports all problems together. Its current output is the missing file,
then "is not handled" for each of these: Ctrl+;, Ctrl+Shift+;, Alt+Enter, F4, Ctrl+A,
Ctrl+Space, Shift+Space, Ctrl+PageDown, Ctrl+PageUp, Ctrl+9, Ctrl+0, Ctrl+Shift+9,
Ctrl+Shift+0, Ctrl+Plus, Ctrl+Minus, Alt+=, Ctrl+T, Ctrl+Shift+4 and Ctrl+Shift+5.

## How the tests drive and observe

- **Key events.** Keys are sent as `egui::Event::Key` with the modifiers Windows delivers:
  Ctrl sets both `ctrl` and `command`. Text is sent as `egui::Event::Text`.
- **Setup.** Each GIVEN is built with registered commands before the shell is created:
  `cell.set`, `selection.set`, `sheet.add`, `sheet.rename`, `sheet.visibility`,
  `sheet.activate`, `row.format` and `column.format`. Every GIVEN is asserted with its own
  message, so only a THEN can fail.
- **File dialogs.** A fake `FilePicker` that returns `None` is installed, so no native dialog
  can open.
- **Undo.** The Ctrl+9 test undoes with the ribbon Undo button, so it does not depend on the
  Ctrl+Z shortcut.
- **Observation.** The tests read only these: workbook cells, styles, hidden rows and columns
  and tables; the selection and active sheet; history length; the shell's last outcome; the
  values of the editable surfaces in the accessibility tree; and the text drawn in the frame.

## Assumptions

1. **Today's date.** The system clock cannot be controlled, and the UI crate has no
   date-library dev-dependency. No `Cargo.toml` change was made. The test works out "today" as
   follows:
   - It takes the UTC day from `std::time::SystemTime` and converts it to a 1900-system serial
     (UTC day + 25569).
   - The standard library has no local time zone, so it accepts the UTC day or either
     neighbouring day. Local midnight is never more than 14 hours from UTC.
   - The draft text, the stored value and the drawn text must all agree on the **same** day.
     The day is formatted with `vietcell_core::serial::date_from_serial(..).written()`, then
     rearranged to dd/mm/yyyy.
   - The stored value must be `Value::Number(serial)`, a date value rather than text.
   - "Displayed 17/12/2026" is checked by finding that exact string among the texts drawn in
     the frame.
   - Column A is widened to 160 px in the GIVEN. A throwaway control showed why: `cell.set
     A1 "17/12/2026"` stores `Number(46373)`, but at the default column width it is drawn as
     `####`. With the column widened, the drawn text is `17/12/2026`. That control confirms the
     display check can see a correctly entered date. The default width drawing a ten-character
     date as `####` is outside this change's scenarios and is recorded here only.
   - The vi-VN locale is asserted as a precondition.
2. **Two lines.** "Two lines" in the Alt+Enter scenario means `str::lines()` on the stored text
   gives exactly `["Họ tên", "Lớp"]`, so LF or CRLF are both accepted.
3. **F4 order.** The cycle is the spec's `A1 → $A$1 → A$1 → $A1`. Two presses on `B2` therefore
   give `B$2`. F4 must not commit the edit.
4. **Ctrl+Minus message.** The spec does not fix the wording or channel of the message about
   selecting whole rows or columns. The test diffs the drawn text before and after the press
   and requires a **new** string containing both "hàng" and "cột". It also requires that no data
   moved and that history length is unchanged. A throwaway control showed that command messages
   reach the scanned text: Ctrl+B on a number newly draws "Đã hoàn tất".
5. **Ctrl+A comparison.** The first press is compared by bounds (rows 1–4, columns 1–3), not by
   the exact `RangeAddr` value, so corner order and anchors do not matter.
6. **Alt+= result.** The stored formula is compared without its leading `=` and
   case-insensitively, as `SUM(A1:A3)`. The cached value must be 6.
7. **Key aliases.** The shortcut-table probes accept more than one physical delivery for some
   bindings, and the document may use any of the listed spellings:
   - Ctrl+Shift+; may arrive as `Semicolon`+Ctrl+Shift, `Colon`+Ctrl+Shift or `Colon`+Ctrl,
     because egui maps the logical `:`.
   - Ctrl+Plus may arrive as `Plus`+Ctrl, `Plus`+Ctrl+Shift or `Equals`+Ctrl+Shift.
   - The document may spell Ctrl+Plus as `Ctrl+Plus`, `Ctrl++` or `Ctrl+Shift+=`.
   - Other aliases include `Ctrl+-`, `Ctrl+$`, `Ctrl+%`, `Ctrl+(`, `Ctrl+)`, `Ctrl+PgDn` and
     `Ctrl+Page Down`.
   - Spellings are compared after removing whitespace and lower-casing.
8. **Existing shortcuts in the table.** The table must also list the existing shortcuts the
   proposal names: Ctrl+O/S/N/Z/Y/F/H/K/B/I/U/D/R, Ctrl+`, Ctrl+Shift+L, F2 and F9, plus the
   arrow keys ("mũi tên" or "arrow"). These are checked for presence only, not driven. Driving
   Ctrl+O, Ctrl+S, Ctrl+Z or F9 from a neutral state has no reliable observable effect.
9. **One effect per binding.** Each probed binding must leave the effect of its registered
   command. An earlier version of this test used a generic "anything changed" check, and it
   gave false positives: Alt+Enter commits the edit, Ctrl+PageDown moves the active cell, and
   Ctrl+Plus and Ctrl+Minus trigger egui zoom. The effects checked are:

   | Binding | Effect checked |
   | --- | --- |
   | Ctrl+; | the draft contains a date |
   | Ctrl+Shift+; | the draft contains a time |
   | Alt+Enter | the draft contains a newline and nothing was committed |
   | F4 | `=B2` becomes `=$B$2` |
   | Ctrl+A | from A1 of a filled A1:B2, the selection becomes A1:B2 or the whole sheet |
   | Ctrl+Space | the whole column is selected |
   | Shift+Space | the whole row is selected |
   | Ctrl+PageDown / Ctrl+PageUp | the active sheet changes |
   | Ctrl+9 / Ctrl+0 | the row or column is hidden |
   | Ctrl+Shift+9 / Ctrl+Shift+0 | a hidden row or column inside the selection is shown |
   | Ctrl+Plus | a whole-row insert moves data down |
   | Ctrl+Minus | a whole-row delete moves data up |
   | Alt+= | a SUM formula appears |
   | Ctrl+T | a table exists |
   | Ctrl+Shift+4 | the number format contains `₫` (the vi-VN currency `home.currency` applies) |
   | Ctrl+Shift+5 | the number format contains `%` |

   Each probe first checks that the effect is absent before the press.

## Reverse direction: every handled key is in the table

**This is not checked automatically yet; the test needs a seam for it.** The shell's
`keyboard()` handler is a chain of `if` conditions, not a table, so nothing can list the keys
it handles. Two options:

- **Recommended seam.** Make one public shortcut table, such as
  `vietcell_ui::shell::SHORTCUTS: &[(Modifiers, Key, command_id)]`, that the dispatcher
  actually uses. The test then compares that table with `docs/keyboard-shortcuts.md` in both
  directions.
- **Fallback without a seam.** Probe by brute force: press every chord (letters, digits,
  F-keys, punctuation and navigation keys, each with Ctrl, Ctrl+Shift and Alt) that the
  document does not list, from a prepared state. Any chord that changes the workbook, selection,
  history, active sheet or drawn text counts as an undocumented handled key. This costs about
  300 harness constructions per run, and needs the stability controls described above.

The verification run after implementation must record which of these was used. Until then the
"every handled key is documented" half of the scenario is **not covered**.

## Observations for the implementer (facts seen while running, not design advice)

- In the harness, egui's built-in keyboard zoom takes these keys:
  - Ctrl+Minus zooms out: `pixels_per_point` becomes 0.9 and more headers are drawn.
  - Ctrl+Plus and Ctrl+= zoom in: `pixels_per_point` becomes 1.1.
  - Ctrl+0 is egui's zoom reset. At default zoom it changes nothing visible, so whether it is
    consumed was not observed.
- The pre-existing test `documented::every_test_in_this_suite_is_named_in_the_document`
  **already fails** at `c69eb27`. 167 test names are missing from `docs/interface-testing.md`,
  for example `ctrl_b_toggles_bold` and the `reaches_*` reachability tests. None of the 11 new
  test names is in that list, because all are documented in a new "Everyday keyboard
  shortcuts" section. This existing failure is outside this change's scope and is reported
  here, not fixed.
