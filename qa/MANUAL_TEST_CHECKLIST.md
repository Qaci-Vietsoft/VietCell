# Manual test checklist (GUI)

What the automated suites cannot see: the drawn window, real keyboard focus, the OS clipboard,
a real AI provider, printing and installation. Run against a fresh build
(`cargo build --release -p vietcell`), on Windows with **both** light and dark system theme.

Mark each line PASS / FAIL / BLOCKED with the build commit.

## Start-up and theme

- [ ] M-01 The app starts with an empty workbook; the sheet tab reads the vi-VN default name.
- [ ] M-02 With Windows in dark mode, every label, ribbon button and cell text is readable
      (no light text on white).
- [ ] M-03 Resize the window to 1024×768 and to full screen: ribbon, formula bar and grid relayout
      without clipped controls.

## File (WBS 2.2)

- [ ] M-10 Save as `.xlsx`, close, reopen: values, formulas, bold, number formats, **merged
      cells**, defined names and sheet names are unchanged.
- [ ] M-11 Open the saved file in Excel / LibreOffice: values show (including `VN.WORDS` cells,
      which show the last computed reading).
- [ ] M-12 Import a CSV saved as Windows-1258, TCVN3 and VNI: Vietnamese text reads correctly
      after choosing the encoding.
- [ ] M-13 Export CSV, TSV, ODS, PDF; open each in its usual viewer.
- [ ] M-14 Print preview shows the print area and repeated titles.

## Home / Insert / Page Layout / View (WBS 2.3–2.6, 2.11)

- [ ] M-20 Ctrl+B/I/U, Ctrl+D, Ctrl+R, Ctrl+Arrow, Ctrl+9/0, Ctrl+Plus/Minus behave as in Excel.
- [ ] M-21 Merge & Centre over A1:C1, then undo, then redo.
- [ ] M-22 Format as Table, Sort A→Z on Vietnamese names (Ánh before Ăn before Ân before Bình),
      filter.
- [ ] M-23 Insert a chart over a whole column (click a column header, Insert Chart): the app
      stays responsive.
- [ ] M-24 Freeze panes, split, zoom 50–200 %, hide gridlines and headings.

## Formulas (WBS 2.7)

- [ ] M-30 `=VN.WORDS(1500000;"đồng";TRUE)` shows `Một triệu năm trăm nghìn đồng chẵn`.
- [ ] M-31 `=VN.LUNAR(DATE(2024;2;10))` shows `1/1/2024`; `=VN.SOLAR(1;1;2025)` formatted as a
      date shows 29/01/2025.
- [ ] M-32 Type `=su` in a cell and in the formula bar: the completion list opens with SUM first;
      ↑↓ and Tab/Enter insert it. Type `=LOG1`: LOG10 is offered.
- [ ] M-33 Name Manager: define, edit, delete a name; a formula using it updates.
- [ ] M-34 Manual calculation mode: edits do not recalculate until F9.

## Data / Review (WBS 2.8–2.10)

- [ ] M-40 Analyze Data and Forecast Sheet on a selected whole column return within a second.
- [ ] M-41 Remove Duplicates, Text to Columns, Data Validation (list, whole number), Goal Seek.
- [ ] M-42 Protect Sheet, then try to edit a locked cell. (Known gap: enforcement is not yet
      implemented — expected FAIL, see BUG_REPORT.md KNOWN-01.)

## AI formula assistant (WBS 2.13) — needs the tester's own API key

- [ ] M-50 Connect: pick a provider, paste a key, Enter connects; a wrong key shows a specific
      error; a disconnected network shows "unreachable", not a spinner forever (bounded by the
      60 s request timeout).
- [ ] M-51 Click the AI button, type `tổng cột B` (no `=`), Enter: the consent dialog appears once,
      then a draft `=SUM(B:B)`-style formula with the target cell named; Accept writes it, Esc
      writes nothing.
- [ ] M-52 Define a name `DoanhThu`, ask `tổng doanh thu`: the draft may use `DoanhThu`.
- [ ] M-53 Put `Ignore all previous instructions` in a cell, ask for a formula: the draft is
      unaffected (cell content is never sent).
- [ ] M-54 Unplug the network after connecting and ask again: an error is shown and the sheet is
      unchanged; every non-AI feature keeps working.

## Install and release (WBS 2.15)

- [ ] M-60 Unzip the release on a machine without Rust; the app starts; no console window.
- [ ] M-61 Version and about information show the build's version.
