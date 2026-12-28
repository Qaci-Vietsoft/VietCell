# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy chèn hàng hoặc cột khi hàng cuối (1.048.576) hoặc cột cuối
(XFD) của trang có dữ liệu thì dữ liệu đó **bị đẩy ra ngoài lưới và mất**, còn lệnh vẫn báo
"Đã chèn 1 hàng" (RT-EDIT-21; ảnh hưởng TC_HOME_05). Tái hiện: A1048576 = "cuối", XFD1 = "phải";
`row.insert at=5`, `column.insert at=B`; sau đó `edit.findAll cuối` không tìm thấy gì.

Spec `engine/editing-operations` ("Structural insert and delete shift and adjust") yêu cầu chèn
phải dịch nội dung chứ không phải xoá nó, và registry yêu cầu kết quả báo cảnh báo. Lệnh hiện tại
âm thầm xoá ô bị đẩy quá biên, nên đây là lỗi cài đặt. Hàm tính tổng phụ cũng chèn hàng theo cùng
đường này.

App: VietCell. Mã lỗi: RT-EDIT-21. PIC: HuyNV99. Nhánh: `fix-insert-pushing-data-off-grid`.

## What Changes

- Trước khi dịch, `row.insert` và `column.insert` kiểm tra các hàng/cột cuối sẽ bị đẩy ra ngoài
  lưới. Nếu ở đó có **nội dung** (giá trị, công thức, ghi chú, bình luận, liên kết) thì lệnh thất
  bại, không đổi gì, không tạo bước hoàn tác. Thông báo tiếng Việt nêu ô có nội dung đầu tiên, ví dụ:
  "Không thể chèn: ô A1048576 có dữ liệu sẽ bị đẩy ra ngoài trang tính. Hãy xoá hoặc di chuyển
  dữ liệu ở hàng cuối trước."
- Hàng/cột cuối chỉ có định dạng (không có nội dung) thì vẫn chèn được; định dạng bị đẩy ra
  ngoài thì bỏ, như hiện nay.
- Tổng phụ (`data.subtotal`) dùng cùng kiểm tra: nếu các hàng chèn thêm sẽ đẩy nội dung ra ngoài
  lưới thì lệnh thất bại với cùng thông báo.

Không **BREAKING** về tham số. Hành vi đổi: lệnh từng "thành công" bằng cách mất dữ liệu nay thất
bại, không mất gì.

## Không làm

- Đối tượng, biểu đồ, pivot, kịch bản, vùng ràng buộc không dịch khi chèn hàng (RT-ANA-01/02/03,
  RT-EDIT-20) và tên vùng (RT-CALC-04): change riêng (nhóm "neo vùng").
- Không đổi kích thước lưới.

## Agent đã chọn, PIC cần xác nhận

- Từ chối cả lệnh thay vì chèn rồi cảnh báo, theo cách Excel làm ("không thể đẩy ô có dữ liệu ra
  ngoài trang tính").
- Ô chỉ có định dạng ở biên không chặn lệnh.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `engine/editing-operations`: requirement "Structural insert and delete shift and adjust" thêm
  scenario cho trường hợp nội dung ở biên lưới; nội dung requirement giữ nguyên.

## Impact

- Mã: `crates/engine/src/cmd/row_col_ops.rs` (`row_insert`, `column_insert`),
  `crates/engine/src/cmd/filter_outline.rs` (tổng phụ), có thể thêm hàm kiểm tra dùng chung trong
  `crates/model` (ô có nội dung trong một dải hàng/cột).
- Chuỗi dịch mới trong `crates/i18n/locales/vi-VN.toml`.
