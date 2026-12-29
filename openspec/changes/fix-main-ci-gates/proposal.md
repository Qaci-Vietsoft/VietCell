# Proposal

## Why

`ci-gate` trên `main` (60c2231) đỏ, nên workflow `Release` từ chối phát hành bản `v0.1.0` mà PIC yêu
cầu (đủ zip Windows, macOS, Linux theo quy tắc tên của DevOps). Các cổng đỏ:

- **preflight:** `SPEC.md` chưa được tạo lại (đã sửa ở PR #100 `update-release-asset-names`).
- **test (RT-CI-02):** 53 test giao diện `vietcell-ui --test it` đỏ sau khi ribbon đổi sang kiểu
  Excel (nhiều lệnh chuyển vào menu thả xuống; một số nút bị bỏ mất dù bindings vẫn khai báo
  thuộc ribbon), cộng 1 test CLI đỏ vì RT-EDIT-04 đổi tìm/thay thế sang phân biệt dấu mặc định.
- **reachability (RT-CI-03):** `automation.script` và `history.versionRestore` có đường gọi trên
  giao diện nhưng không có binding và test `reaches_*`.
- **i18n-report (RT-CI-04):** 10 chuỗi "thiếu" bản vi-VN, 330 chuỗi giao diện viết cứng ngoài `t!`,
  các mục catalogue thừa.
- **lints:** màu viết cứng trong `grid.rs`, `icons.rs`, `assist/connect.rs`; `commands.rs` không cho
  phép `active_id` (chỉ đọc).

App: VietCell. Mã lỗi: RT-CI-02, RT-CI-03, RT-CI-04. PIC: HuyNV99. Nhánh: `fix-main-ci-gates`.

## What Changes

- Thêm lại trên ribbon các nút mà bindings khai báo nhưng giao diện mới bỏ mất: **Tính lại sổ tính**
  (`formula.recalculate`), **Chế độ tính toán** (`formula.calculationMode`) ở nhóm Tính toán; **Gỡ liên
  kết** (`insert.removeHyperlink`), **Xóa ghi chú** (`insert.removeNote`) ở nhóm Liên kết và ghi chú.
- Gắn binding và test cho `history.versionRestore` (nút khôi phục trong Lịch sử phiên bản, nay ghi
  "Khôi phục phiên bản") và `automation.script` (Kịch bản lệnh).
- Tên truy cập: combobox trên ribbon (Tên phông chữ, Cỡ chữ, Định dạng số, Chế độ tính toán…) mang tên
  theo mục đích và giá trị đang chọn là `value`; hai ô chọn trên mỗi dòng của hộp thoại Sắp xếp mang
  tên dòng ("Sắp xếp theo"/"Rồi theo"); ô chọn cột trong hộp thoại lệnh mang tên trường; bảng màu
  có tên ("Không màu", mã `#RRGGBB` cho từng ô màu); ô soạn Kịch bản lệnh có tên.
- Chuyển 330 chuỗi giao diện sang `t!` với bản vi-VN giữ nguyên chữ hiển thị (trừ các mục ghi trong
  design), bỏ mục catalogue thừa, sửa 10 khoá lệch do escape.
- Lấy màu từ `theme` thay vì viết cứng.
- Viết lại test giao diện theo ribbon mới (mở menu trước khi chọn mục, cuộn tới nút khi tab rộng hơn
  cửa sổ, bấm "Áp dụng" khi lệnh nay mở hộp thoại); cập nhật ảnh chụp `shell-empty`,
  `cell-with-value`; ghi đủ tên test vào `docs/interface-testing.md`.

Không **BREAKING**: không đổi lệnh, tham số hay định dạng tệp.

## Capabilities

### New Capabilities

Không.

### Modified Capabilities

- `ui/accessibility`: combobox, bảng màu và ô chọn trong hộp thoại có tên truy cập.
- `ui/application-shell`: lệnh nào bindings khai báo thuộc ribbon thì có nút trên ribbon.

## Impact

- `crates/ui/src` (ribbon, widgets, shell, sheet_tabs, grid, theme, script, assist), `crates/ui/tests/it`,
  `crates/i18n/locales/vi-VN.toml`, `apps/vietcell-cli/tests/editing_tools.rs`, `docs/interface-testing.md`.
- Mở khoá workflow `Release` cho `v0.1.0`.
