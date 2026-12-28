# Kiểm chứng cài đặt RT-CALC-04 (bằng chứng agent, tạm thời, chưa có người duyệt)

Ngày: 2026-12-29. Bản: 8a03ec3. Thư mục build riêng `target/wt-impl`, `CARGO_INCREMENTAL=0`, mọi tệp
nguồn được touch trước khi build (tránh dùng nhầm crate đã biên dịch của worktree khác).

| Kiểm tra | Kết quả |
|---|---|
| Scenario test độc lập `name_adjustment_scenarios` (SHA-256 bắt đầu `4ef457e4c64719fe`, không sửa) | 5/5 đạt (trước cài đặt: đỏ, xem `scenario-tests-pre-implementation.md`) |
| `cargo test -p vietcell-engine --no-fail-fast` | 59 nhóm đạt, 0 lỗi |
| `cargo clippy --workspace --all-targets -- -D warnings` | sạch |
| `cargo fmt --all --check` | sạch |
| `cargo test -p vietcell-ui` | 54 lỗi; so tên với main (53): ca thêm duy nhất là test đo thời gian `status_aggregates::selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds`, đạt khi chạy riêng (3 lần); ca này cũng đỏ thất thường trên nhánh khác khi máy tải nặng |
| Tái hiện RT-CALC-04 bằng CLI (bản build sạch) | `Qual` = `='Trang 1'!$A$1:$A$4` sau khi chèn hàng; `CotB` = `#REF!` sau khi xoá cột B; SUM(Qual) = 65 |

Chưa làm: QA độc lập trên bản build (task 3.3); PIC đọc test (task 1.1).
