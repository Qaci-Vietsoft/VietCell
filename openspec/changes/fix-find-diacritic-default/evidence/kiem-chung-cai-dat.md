# Kiểm chứng cài đặt RT-EDIT-04 (bằng chứng agent, tạm thời, chưa có người duyệt)

Ngày: 2026-12-29. Bản: 39f08a4. Thư mục build riêng `target/wt-impl`, `CARGO_INCREMENTAL=0`, touch mọi
tệp nguồn trước khi build.

| Kiểm tra | Kết quả |
|---|---|
| Scenario test độc lập `find_diacritic_default_scenarios` (SHA-256 bắt đầu `55197cd8`, không sửa) | 9/9 đạt (trước cài đặt: 7 đỏ, 2 đạt) |
| `cargo test -p vietcell-engine --no-fail-fast` | 60 nhóm đạt, 0 lỗi |
| `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check` | sạch |
| `cargo test -p vietcell-ui` | 54 đỏ; so tên với main (53): ca thêm duy nhất là test đo thời gian `status_aggregates::selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds` (đỏ thất thường khi máy tải nặng) |

Test cũ mã hoá mặc định cũ (agent kiểm thử đã nêu) được cập nhật, không làm yếu:
- `crates/engine/tests/home.rs`: nêu rõ `ignoreAccents=true` cho phần kiểm tra bỏ dấu.
- `crates/ui/tests/it/editing_tools.rs`: Tìm tất cả `ha noi` chỉ khớp `HA NOI` (A2); Thay thế chỉ đổi ô
  không dấu, `Hà Nội` giữ nguyên.
- `crates/ui/tests/it/home.rs`: thanh tìm kiếm gõ `nguyễn` thay cho `nguyen`.

Hướng dẫn sử dụng: bỏ cảnh báo "Thay thế mặc định bỏ qua dấu" (§5.2 và §12).

Chưa làm: QA độc lập trên bản build (task 3.3); PIC đọc test (task 1.1).
