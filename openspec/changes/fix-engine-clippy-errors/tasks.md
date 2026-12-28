# Tasks

## 1. Sửa lỗi lint

- [x] 1.1 Chạy `cargo clippy --workspace --all-targets -- -D warnings` trên Windows, ghi đủ danh
      sách lỗi hiện tại vào ghi chú PR.
- [x] 1.2 `crates/engine/src/cmd/sheet.rs`: thay `fold` trong `retarget_stored_objects::walk`
      bằng vòng lặp `changed |= walk(...)`, vẫn đi qua mọi phần tử (không dùng `.any()`).
- [x] 1.3 `crates/engine/src/printing/drawings.rs`: bỏ 8 chỗ đánh chỉ số có thể panic như mô tả
      trong proposal.
- [x] 1.4 Sửa các lỗi clippy còn lại cùng loại (nếu có), không thêm `#[allow]`.
      (18 lỗi ở `vietcell-ui` lộ ra sau khi engine qua clippy; liệt kê trong
      `evidence/kiem-chung-cai-dat.md`.)

## 2. Kiểm chứng

- [x] 2.1 Trước khi sửa: xuất PDF một sổ có biểu đồ cột, đường, tròn và hình đa giác bằng CLI,
      lưu SHA-256. Sau khi sửa: xuất lại, SHA-256 phải trùng.
- [x] 2.2 Đổi tên trang có biểu đồ, sparkline và PivotTable (lồng nhiều cấp trong JSON); mọi
      đối tượng vẫn theo trang mới.
- [x] 2.3 `cargo test -p vietcell-engine` đạt như trước khi sửa (không có test mới đỏ).
- [x] 2.4 `cargo xtask ci --no-skips`: cổng `clippy` xanh; ghi kết quả các cổng khác.
      (CI PR #75 trên 487ec2e: `clippy` xanh trên Ubuntu, Windows và macOS; `test`,
      `reachability`, `i18n-report` đỏ do lỗi có sẵn RT-CI-02/03/04. Xem
      `evidence/kiem-chung-cai-dat.md` mục 2.4.)
- [x] 2.5 Cập nhật `docs/process/defects.csv` (RT-CI-01), `changes.csv`, `daily.csv`.
