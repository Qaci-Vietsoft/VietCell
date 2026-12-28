# Kiểm chứng cài đặt fix-engine-clippy-errors (tạm thời)

**Trạng thái:** kết quả do agent triển khai tự chạy ngày 28/12/2026. Chưa phải QA độc lập,
chưa có người duyệt. Máy: Windows 11, toolchain theo `rust-toolchain.toml`.
Gốc: `upstream/main` 75168dc. G1: HuyNV99 (PIC) duyệt qua chat ngày 28/12/2026; người duyệt
không độc lập với PIC.

## 1.1 Lỗi clippy trước khi sửa

`cargo clippy --workspace --all-targets -- -D warnings` trên 75168dc:

| Crate | Vị trí | Lint |
|---|---|---|
| vietcell-engine | `cmd/sheet.rs:197` | `unnecessary_fold` |
| vietcell-engine | `printing/drawings.rs:155, 156, 187 (×2), 314 (×2), 580, 593` | `indexing_slicing` |
| vietcell-engine (lib test) | `cf_store.rs:419` | `items_after_test_module` |

Khi engine đã qua clippy, `vietcell-ui` lộ thêm 18 lỗi trước đây bị che (clippy dừng ở crate
đầu tiên lỗi). Đây là trường hợp proposal cho phép "lỗi thêm do cùng nguyên nhân", sửa theo
cùng nguyên tắc:

| Vị trí | Lint | Cách sửa |
|---|---|---|
| `ui/src/grid.rs:2108` (×3) | `indexing_slicing` | `get().copied()`; giá trị như cũ khi chỉ số hợp lệ |
| `ui/src/grid.rs:2128–2133` (×5) | `indexing_slicing` | mẫu `[first, .., last]` và `let [(a, ca), (b, cb)] = *pair` |
| `ui/src/grid.rs:2286` | `clone_on_copy` | `*borders` |
| `ui/src/grid.rs:2496, 2508 (×2), 2512` | `indexing_slicing` | `chars.get(i)`, `chars.get(start..i)` |
| `ui/src/grid.rs:3810, 3865` | `needless_borrow` | bỏ `&` |
| `ui/src/gridcraft/icons.rs:263, 264` | `indexing_slicing` | `iter().zip(iter().cycle().skip(1))` |
| `ui/src/shell.rs:3150` | `collapsible_if` | `if let … && …` (vẫn gọi `history.versionRestore` như cũ) |
| `ui/src/script.rs:100` | `items_after_test_module` | chuyển module test xuống cuối |

Ở `drawings.rs:580, 593`, `PALETTE[k % PALETTE.len()]` được thay bằng hàm sẵn có
`series_colour(k)` (cùng phép `k % len`, không panic) thay vì `iter().cycle()` như proposal gợi
ý; kết quả màu giống hệt. Không thêm `#[allow]`, không đổi cấu hình lint.

Sau khi sửa: `cargo clippy --workspace --all-targets -- -D warnings` thoát 0;
`cargo fmt --all -- --check` thoát 0.

## 2.1 PDF giống từng byte

Kịch bản CLI: bảng 4 dòng, biểu đồ cột, đường, tròn; hình tam giác, ngôi sao, oval; hai
sparkline (đường, cột); `file.exportPdf` (2 trang). Chạy bằng `vietcell-cli script --json`.

| Bản | SHA-256 |
|---|---|
| Trước khi sửa (75168dc, chạy 2 lần) | `6f874104fc174fde9da8b731c13b0d0073f132c9a76bc3d66ddf7b8a0a046361` |
| Sau khi sửa | `6f874104fc174fde9da8b731c13b0d0073f132c9a76bc3d66ddf7b8a0a046361` |

## 2.2 Đổi tên trang có biểu đồ, sparkline, PivotTable

Kịch bản: đổi tên trang thành `Nguon`, thêm biểu đồ cột, sparkline, PivotTable (đích cùng
trang), rồi `sheet.rename sheet=Nguon name=DuLieu`, `formulas.listNames`, lưu XLSX.
Bản sau sửa: `_vc_charts.sheet`, `_vc_sparklines.sheet`, `_vc_pivots.source_sheet` và
`dest_sheet` (hai khoá trong cùng một đối tượng) đều thành `DuLieu`, không còn `Nguon`. Toàn bộ
đầu ra JSON của bản trước và sau sửa giống hệt.

## 2.3 Test

`cargo test -p vietcell-engine -p vietcell-ui --no-fail-fast` sau khi sửa: mọi bộ test
`vietcell-engine` đạt. Chỉ `vietcell-ui --test it` đỏ 59 ca, đúng số ca của RT-CI-02 (có sẵn,
ngoài phạm vi).

So sánh tên từng ca: chạy `cargo test -p vietcell-ui --test it --no-fail-fast` trên mã gốc
(mã sản phẩm giống hệt 75168dc): 289 đạt, 59 đỏ. Danh sách 59 tên ca đỏ của bản gốc và bản sau
sửa **trùng khớp hoàn toàn** (`diff` rỗng). Không có test mới đỏ.

## 2.4 CI của PR #75

Commit 487ec2e, run `ci` 52292409433 và `VietSoft assurance` 52292409417 (28/12/2026).

| Nền tảng | Cổng đạt | Cổng đỏ |
|---|---|---|
| Ubuntu 24.04 | fmt, clippy, layers, assets, glyphs, lints, boundary | test, reachability, i18n-report |
| Windows 2025 | fmt, clippy, layers, assets, glyphs, lints, boundary | test (59 ca UI), reachability (2 vi phạm), i18n-report (340 vi phạm) |
| macOS | fmt, clippy, layers, assets, glyphs, lints, boundary | test (94 dòng `FAILED` trong log), reachability, i18n-report |

`preflight` và `wasm` đạt; `ci-gate` đỏ vì các cổng trên. Ba cổng đỏ là lỗi có sẵn trên main
(RT-CI-02, RT-CI-03, RT-CI-04), không do change này. Trên macOS số dòng test đỏ nhiều hơn
Windows/Ubuntu; cần xem ở change sửa RT-CI-02.

Job `coverage` đỏ vì lệnh `cargo llvm-cov ... --no-fail-fast --ignore-run-fail` bị từ chối
("--ignore-run-fail may not be used together with --no-fail-fast"). Đây là lỗi cấu hình
workflow có sẵn, không do change này; chưa ghi thành lỗi riêng.

## Merge

PR #75 được chuyển khỏi trạng thái nháp và merge vào main lúc 13:25 UTC ngày 28/12/2026
(merge commit fb252ca) theo quyết định trực tiếp của người dùng, khi `ci-gate` còn đỏ, chưa có QA
độc lập được người duyệt xem và chưa có phê duyệt PR của người khác. Các cổng AGENTS.md bị bỏ
qua; đây không phải nghiệm thu. Không archive change này cho đến khi có các bằng chứng còn
thiếu.
