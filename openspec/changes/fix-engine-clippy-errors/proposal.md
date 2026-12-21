# Proposal

## Why

`ci-gate` trên `main` đỏ ở cổng `clippy` (run 50730995225, cả Windows và Ubuntu). Lint
`-D warnings` dừng `vietcell-engine` với 9 lỗi, nên cổng `test`, `coverage` phía sau cũng không
cho kết quả đáng tin. Đây là lỗi RT-CI-01 trong đợt kiểm thử lại ngày 21/12/2026
(`qa/retest-2026-12-21/README.md`). Khi `clippy` còn đỏ, không change nào merge được đúng quy trình.

App: VietCell. Mã lỗi: RT-CI-01. PIC: HuyNV99. Nhánh: `fix-engine-clippy-errors`.

## What Changes

Sửa đúng 9 vị trí clippy báo, giữ nguyên hành vi:

- `crates/engine/src/cmd/sheet.rs:197` (`unnecessary_fold`): `walk` phải đi qua **mọi** phần tử
  để đổi tên trang trong toàn bộ JSON. Gợi ý `.any()` của clippy sẽ dừng ở phần tử đầu tiên
  khớp và bỏ sót phần còn lại, nên **không** dùng `.any()`. Thay bằng vòng lặp ghi `changed |=`.
- `crates/engine/src/printing/drawings.rs` dòng 155, 156, 187, 314, 580, 593 (`indexing_slicing`):
  thay chỉ số `points[i]`, `points[(i + 1) % n]`, `pair[0]`, `pair[1]`, `PALETTE[k % n]` bằng
  cách duyệt không thể panic: ghép `iter()` với `iter().cycle().skip(1)`, mẫu `if let [a, b]`
  cho `windows(2)`, và `iter().cycle()` cho bảng màu. Kết quả vẽ PDF giữ nguyên từng byte.
- Nếu chạy lại `cargo clippy --workspace --all-targets -- -D warnings` thấy thêm lỗi do cùng
  nguyên nhân (ví dụ `items_after_test_module` ở `cf_store.rs` trên Ubuntu), sửa theo cùng
  nguyên tắc và liệt kê trong `tasks.md`.

Không **BREAKING**. Không đổi spec, không thêm, sửa hay tắt test, không thêm `#[allow]`.

## Không làm

- Không sửa 59 test giao diện đỏ (RT-CI-02), reachability (RT-CI-03), i18n (RT-CI-04). Mỗi mục
  là change riêng.
- Không đổi cấu hình lint trong `Cargo.toml`, `clippy.toml` hay `xtask`.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

(none) — sửa lỗi lint không đổi hành vi, khai `skip_specs: true`.

## Impact

- Mã: `crates/engine/src/cmd/sheet.rs`, `crates/engine/src/printing/drawings.rs`, có thể thêm
  `crates/engine/src/cf_store.rs`.
- Kiểm chứng: `cargo xtask ci --no-skips` cổng `clippy` xanh; các test sẵn có về đổi tên trang
  và xuất PDF vẫn đạt; PDF xuất lặp lại giống từng byte so với trước khi sửa.
