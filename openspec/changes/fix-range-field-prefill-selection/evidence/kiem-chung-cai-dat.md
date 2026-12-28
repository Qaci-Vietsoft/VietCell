# Kiểm chứng cài đặt (agent cài đặt, chưa phải QA độc lập)

Ngày 28/12/2026. Nhánh `fix-range-field-prefill-selection`. Agent cài đặt không sửa scenario test
độc lập (`crates/ui/tests/it/prefill_selection_scenarios.rs`, commit 67236a3; SHA-256
`4bb8eb542906f00c13ea14f9ecaeb8d47f568e07263378f214d5954b96e48624` trước và sau cài đặt).

## Cài đặt

`crates/ui/src/sheet_tabs.rs`: khi trường nhận focus ban đầu của hộp thoại (`focus_pending`) có
giá trị, bôi đen toàn bộ giá trị ngay trong khung hình đó, cùng điều kiện với đường
`gained_focus()` đã có (Tab, bấm chuột từ ngoài vào).

## 2.2 Sáu test cũ

Chỉ thêm `Ctrl+A` sau khi bấm vào trường và trước khi gõ, không đổi điều test kiểm tra:
`bigfeatures::reaches_analysis_describe`, `reaches_whatif_data_table`, `reaches_whatif_goal_seek`,
`data_outline::reaches_data_consolidate`, `files::reaches_collab_lock_range`,
`objects::reaches_sparkline_clear`. Các test này do agent cài đặt viết, không phải scenario test
độc lập (xem `rt-ci-02-nguyen-nhan.md`).

## 3.1 Test

- Scenario test độc lập: 5/5 đạt (trên `main`: 2 đỏ, đúng lỗi RT-X-10).
- Sáu test ở 2.2: 6/6 đạt.
- `cargo test -p vietcell-ui --no-fail-fast`: `it` có 300 đạt, 53 đỏ; trên `main` có 59 đỏ. So tên
  từng ca: 53 ca đỏ đều nằm trong 59 ca đỏ có sẵn của `main` (RT-CI-02), không có ca đỏ mới;
  6 ca được sửa đúng là sáu test ở 2.2. `documented::every_test_in_this_suite_is_named_in_the_document`
  vẫn đỏ như trên `main` (nợ có sẵn; tên test mới cũng chưa có trong `docs/interface-testing.md`).
- `cargo fmt --all --check` đạt; `cargo clippy --workspace --all-targets -- -D warnings` thoát 0.

## Chưa làm

- 3.2 Chạy thử bằng tay trên cửa sổ ứng dụng thật: chưa làm. Scenario 1 lái `Shell` thật qua
  `egui_kittest` đúng các bước này (chọn A1, Khoá vùng, gõ `B2:C3`, Áp dụng) và đạt, nhưng đó
  không thay cho chạy thử trên bản build.
- 3.3 QA độc lập trên bản build.
