# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **vùng ràng buộc dữ liệu không dời theo** khi chèn hàng
(RT-EDIT-20; ảnh hưởng TC_HOME_04, TC_DATA_05). Ràng buộc đặt ở A3:A5, chèn một hàng ở trên cùng, rồi
nhập `50` vào A3 (ô giờ đã không còn trong vùng dữ liệu cũ) thì vẫn bị từ chối "Giá trị không nằm trong
danh sách…", còn ô A6 thật sự thuộc vùng thì không còn được kiểm. Quy tắc định dạng có điều kiện và bảng
thì đã dời đúng.

Spec `engine/editing-operations`, requirement "Structural insert and delete shift and adjust", đã yêu
cầu chèn/xoá dời cả "validation ranges". Nguyên nhân: `cmd/row_tools.rs`
(`adjust_structural_ranges_for_row_insert/_delete`, `…_col_insert/_delete`) chỉ dời `tables` và
`cf_rules`, bỏ sót `validations`. Đây là lỗi cài đặt; delta thêm scenario cho vùng ràng buộc.

App: VietCell. Mã lỗi: RT-EDIT-20. PIC: HuyNV99. Nhánh: `fix-validation-ranges-on-row-column-edit`.

## What Changes

- Chèn/xoá hàng, cột dời (hoặc giãn, co) vùng áp dụng của mọi ràng buộc dữ liệu như vùng định dạng có
  điều kiện, và dời vùng nguồn của ràng buộc dạng danh sách lấy từ vùng ô.
- Ràng buộc có toàn bộ vùng áp dụng nằm trong phần bị xoá thì bị bỏ, như Excel.
- Một lần hoàn tác đưa vùng ràng buộc về như cũ (cùng bước với lệnh chèn/xoá).

Không **BREAKING**.

## Agent đã chọn, PIC cần xác nhận

- Bỏ ràng buộc khi toàn bộ vùng bị xoá (Excel làm vậy), thay vì giữ vùng cũ như định dạng có điều kiện
  hiện đang làm.
- Công thức của ràng buộc tuỳ chỉnh chưa được điều chỉnh trong change này.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `engine/editing-operations`: requirement "Structural insert and delete shift and adjust" thêm
  scenario cho vùng ràng buộc.

## Impact

- `crates/engine/src/cmd/row_tools.rs`.
