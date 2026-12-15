# Báo cáo kiểm thử (Pha RED — trước cài đặt): `add-formula-auditing-tools`

- **Bản build đã kiểm:** commit `2fa5fda2b2a71e358defe17d752a320a0b34d998`
- **Hệ điều hành:** Windows
- **Thời điểm chạy:** `2026-12-15T00:37:38+07:00`
- **Lệnh đã chạy:** `cargo test --offline -p vietcell-engine --test auditing_scenarios` (kèm `cargo clippy --offline`: 0 cảnh báo trong `auditing_scenarios.rs`)
- **Mã thoát:** `101` (`0 passed; 14 failed`)
- **Pha:** RED (viết test độc lập từ spec sau G1, trước cài đặt; toàn bộ test thất bại như kỳ vọng vì các lệnh `formulas.*` kiểm tra công thức chưa được cài đặt).

## Bảng truy vết từ spec tới kết quả (RED)

| Requirement | Scenario | Tên test | Kết quả | Bằng chứng |
|---|---|---|---|---|
| Trace precedents and dependents | Precedents of a formula | `scenario_precedents_of_a_formula` | Không đạt (RED) | `evidence/qa-red.txt` |
| Trace precedents and dependents | Dependents of a value | `scenario_dependents_of_a_value` | Không đạt (RED) | `evidence/qa-red.txt` |
| Trace precedents and dependents | Cell without links | `scenario_cell_without_links` | Không đạt (RED) | `evidence/qa-red.txt` |
| Trace precedents and dependents | Cross-sheet precedents | `scenario_cross_sheet_precedents` | Không đạt (RED) | `evidence/qa-red.txt` |
| Show Formulas mode | Toggle on under vi-VN / Toggle off restores values | `scenario_show_formulas_toggle_under_vi_vn` | Không đạt (RED) | `evidence/qa-red.txt` |
| Error checking | Divide by zero explanation | `scenario_error_checking_divide_by_zero_explanation` | Không đạt (RED) | `evidence/qa-red.txt` |
| Error checking | Sheet without errors | `scenario_error_checking_sheet_without_errors` | Không đạt (RED) | `evidence/qa-red.txt` |
| Evaluate formula step by step | Two-step evaluation | `scenario_evaluate_formula_two_step_evaluation` | Không đạt (RED) | `evidence/qa-red.txt` |
| Evaluate formula step by step | Cell without formula | `scenario_evaluate_formula_cell_without_formula` | Không đạt (RED) | `evidence/qa-red.txt` |
| Watch window | Watched value updates | `scenario_watch_window_watched_value_updates` | Không đạt (RED) | `evidence/qa-red.txt` |
| Watch window | Remove watch | `scenario_watch_window_remove_watch` | Không đạt (RED) | `evidence/qa-red.txt` |
| Watch window | Duplicate watch | `scenario_watch_window_duplicate_watch` | Không đạt (RED) | `evidence/qa-red.txt` |
| Grid draws trace arrows and formula view | Arrows not persisted | `scenario_arrows_not_persisted` | Không đạt (RED) | `evidence/qa-red.txt` |
| Auditing command registry | All `formulas.*` auditing commands registered | `scenario_all_auditing_commands_registered` | Không đạt (RED) | `evidence/qa-red.txt` |
| Grid draws trace arrows and formula view | Arrows drawn and cleared | *(UI / grid — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Grid draws trace arrows and formula view | Arrow for off-screen precedent | *(UI / grid — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Auditing dialogs and Watch Window in Vietnamese | Error Checking navigates to next error | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Auditing dialogs and Watch Window in Vietnamese | Evaluate Formula dialog steps | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Auditing dialogs and Watch Window in Vietnamese | Watch Window add from selection | *(UI / pane — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |
| Auditing dialogs and Watch Window in Vietnamese | Close dialog with Escape | *(UI / dialog — xem mục Cần người xem)* | Chưa kiểm được | Chưa có bản dựng UI |

## Trường hợp ngoài spec đã gộp / dự kiến kiểm ở pha GREEN

- Tham chiếu chéo trang tính tên tiếng Việt có dấu (`'Số liệu'!A1`), theo dõi ô trên trang tính `'Số liệu'`, không tạo bước undo khi truy vết / bật Show Formulas / thao tác Watch Window, không lưu mũi tên truy vết vào tệp XLSX.
- Kiểm tra đủ 10 lệnh `formulas.*` (`tracePrecedents`, `traceDependents`, `traceError`, `selectPrecedents`, `selectDependents`, `removeArrows`, `showFormulas`, `errorChecking`, `evaluateFormula`, `watchWindow`).

## Lỗi ghi nhận ở pha RED

- Toàn bộ 14 test trong `crates/engine/tests/auditing_scenarios.rs` thất bại tại bước kiểm tra đăng ký lệnh `formulas.*` vì tính năng chưa được triển khai (hành vi RED hợp lệ theo quy trình).

## Cần người xem / kiểm thử tầng UI ở pha GREEN

- Vẽ mũi tên truy vết trên lưới (độ tương phản, nhãn AccessKit tiếng Việt, mũi tên mép vùng nhìn khi tiền lệ nằm ngoài màn hình, không lỗi cuộn).
- Hiển thị công thức theo locale (`=SUM(A1;B1)`) trực tiếp trên ô lưới khi bật `formulas.showFormulas` (`Ctrl+\``).
- Hộp thoại `"Kiểm tra lỗi"`, `"Đánh giá công thức"` và ngăn `"Cửa sổ theo dõi"` bằng tiếng Việt, điều hướng bàn phím và `Escape`.
